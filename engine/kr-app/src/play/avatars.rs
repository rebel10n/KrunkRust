// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/avatars.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod world_fx;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1642 | chunks=42
#[allow(dead_code)]
struct Locals685C00 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    cosx: u32,
    i: i64,
    sinx: u32,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i64,
    v103: i128,
    v104: i128,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: u64,
    v111: i64,
    v112: i32,
    v113: i8,
    v114: i64,
    v115: i64,
    v116: bool,
    v117: i64,
    v118: f64,
    v119: i128,
    v12: f64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: u64,
    v125: u64,
    v126: i64,
    v127: i32,
    v128: i8,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i8,
    v132: i64,
    v133: f64,
    v134: i128,
    v135: u64,
    v136: u64,
    v137: i128,
    v138: i64,
    v139: f64,
    v14: u64,
    v140: i128,
    v141: i128,
    v142: i64,
    v143: f64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: u64,
    v15: u64,
    v150: i64,
    v151: i32,
    v152: i8,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i128,
    v157: f64,
    v158: i64,
    v159: i128,
    v16: f64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: u64,
    v165: u64,
    v166: i64,
    v167: i32,
    v168: i8,
    v169: i32,
    v17: u64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i128,
    v174: i128,
    v175: u8,
    v176: u8,
    v177: i8,
    v178: f64,
    v179: i8,
    v18: u64,
    v180: i64,
    v181: f64,
    v182: i32,
    v183: i64,
    v184: i64,
    v185: i128,
    v186: f64,
    v187: i128,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i128,
    v191: i128,
    v192: i128,
    v193: i128,
    v194: i32,
    v195: f64,
    v196: i64,
    v197: f64,
    v198: f64,
    v199: f64,
    v20: i64,
    v200: i128,
    v201: f64,
    v202: f64,
    v203: i32,
    v204: f64,
    v205: f64,
    v206: f64,
    v207: f64,
    v208: i64,
    v209: bool,
    v21: i64,
    v210: i64,
    v211: f64,
    v212: f64,
    v213: u64,
    v214: f64,
    v215: f64,
    v216: i32,
    v217: f64,
    v218: f64,
    v219: i64,
    v22: u64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: u64,
    v224: u64,
    v225: i64,
    v226: i32,
    v227: i8,
    v228: i64,
    v229: i64,
    v23: f32,
    v230: i64,
    v231: i128,
    v232: f64,
    v233: f64,
    v234: i8,
    v235: i8,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: u64,
    v24: i64,
    v240: u64,
    v241: f32,
    v242: i64,
    v243: i128,
    v244: i64,
    v245: i128,
    v246: i128,
    v247: i128,
    v248: f32,
    v249: f32,
    v25: i128,
    v250: f32,
    v251: i128,
    v252: f32,
    v253: f32,
    v254: f32,
    v255: f64,
    v256: f64,
    v257: u64,
    v258: i32,
    v259: u64,
    v26: i128,
    v260: i64,
    v261: u64,
    v262: f64,
    v263: i32,
    v264: u64,
    v265: i64,
    v266: u64,
    v267: u64,
    v268: i64,
    v269: i64,
    v27: i128,
    v270: i64,
    v271: u64,
    v272: i64,
    v273: f64,
    v274: f32,
    v275: f64,
    v276: f64,
    v277: f64,
    v278: i128,
    v279: i64,
    v28: i128,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: u64,
    v285: u64,
    v286: i64,
    v287: i32,
    v288: i8,
    v289: i64,
    v29: i128,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i8,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: u32,
    v30: i128,
    v300: i128,
    v301: i128,
    v302: i64,
    v303: i64,
    v304: f64,
    v305: u64,
    v306: i64,
    v307: i64,
    v308: u64,
    v309: i32,
    v31: i128,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i32,
    v317: i64,
    v318: f64,
    v319: i8,
    v32: i128,
    v320: f64,
    v321: i128,
    v322: i128,
    v323: f64,
    v324: f64,
    v325: i128,
    v326: f64,
    v327: f64,
    v328: f64,
    v329: f64,
    v33: i128,
    v330: f64,
    v331: f64,
    v332: f64,
    v333: f64,
    v334: f64,
    v335: f64,
    v336: i64,
    v337: u64,
    v338: i64,
    v339: i64,
    v34: i128,
    v340: i64,
    v341: i64,
    v342: u32,
    v343: u32,
    v344: f64,
    v345: f64,
    v346: f64,
    v347: f32,
    v348: i64,
    v349: i64,
    v35: i128,
    v350: i64,
    v351: i64,
    v352: f64,
    v353: f64,
    v354: f64,
    v355: f64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i8,
    v36: i128,
    v360: u64,
    v361: u64,
    v362: u64,
    v363: u64,
    v364: u64,
    v365: u64,
    v366: i64,
    v367: i64,
    v368: u64,
    v369: u64,
    v37: i64,
    v370: u32,
    v371: u64,
    v372: u64,
    v373: i64,
    v374: i64,
    v375: u32,
    v376: f64,
    v377: i64,
    v378: f32,
    v379: i8,
    v38: f64,
    v380: bool,
    v381: f64,
    v382: i64,
    v383: bool,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: f64,
    v390: u64,
    v391: u64,
    v392: i64,
    v393: i32,
    v394: i8,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: f64,
    v40: f64,
    v400: i8,
    v401: i64,
    v402: u64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: f64,
    v407: i128,
    v408: i64,
    v409: i64,
    v41: f64,
    v410: u64,
    v411: u64,
    v412: i128,
    v413: i128,
    v414: i128,
    v415: f64,
    v416: i128,
    v417: f64,
    v418: f64,
    v419: i128,
    v42: i64,
    v420: f64,
    v421: f64,
    v422: i64,
    v423: f64,
    v424: i128,
    v425: i8,
    v426: i8,
    v427: i64,
    v428: i128,
    v429: i128,
    v43: i64,
    v430: f32,
    v431: i8,
    v432: i64,
    v433: i128,
    v434: i128,
    v435: f64,
    v436: i128,
    v437: i128,
    v438: i128,
    v439: i128,
    v44: u64,
    v440: i128,
    v441: f64,
    v442: i128,
    v443: i128,
    v444: i128,
    v445: i128,
    v446: i128,
    v447: i128,
    v448: i128,
    v449: i128,
    v45: i64,
    v450: i64,
    v451: i64,
    v452: u32,
    v453: f64,
    v454: f64,
    v455: f32,
    v456: i64,
    v457: i64,
    v458: u64,
    v459: i64,
    v46: u64,
    v460: i64,
    v461: u32,
    v462: f32,
    v463: i64,
    v464: u64,
    v465: i64,
    v466: f64,
    v467: f64,
    v468: f64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: f32,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: u64,
    v478: i64,
    v479: u64,
    v48: i64,
    v480: u64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: u32,
    v486: i64,
    v487: f64,
    v488: f64,
    v489: f64,
    v49: i8,
    v490: i128,
    v491: f64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: u64,
    v498: u64,
    v499: i64,
    v50: i64,
    v500: i32,
    v501: i8,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i8,
    v506: f64,
    v507: i128,
    v508: i128,
    v509: f64,
    v51: i64,
    v510: f64,
    v511: f64,
    v512: f64,
    v513: f64,
    v514: f64,
    v515: i64,
    v516: u64,
    v517: u64,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: u64,
    v522: i64,
    v523: i128,
    v524: f64,
    v525: f64,
    v526: f64,
    v527: u32,
    v528: u32,
    v529: f64,
    v53: i8,
    v530: f64,
    v531: f64,
    v532: f64,
    v533: f64,
    v534: f64,
    v535: f64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: f64,
    v540: i64,
    v541: u64,
    v542: u64,
    v543: i64,
    v544: i32,
    v545: i8,
    v546: i64,
    v547: i64,
    v548: i32,
    v549: i64,
    v55: i64,
    v550: i8,
    v551: i128,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: u64,
    v557: u64,
    v558: i64,
    v559: i32,
    v56: i8,
    v560: i8,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i8,
    v567: f64,
    v568: i128,
    v569: f64,
    v57: i64,
    v570: f64,
    v571: f64,
    v572: f32,
    v573: f32,
    v574: f32,
    v575: i64,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: i64,
    v58: u64,
    v580: f64,
    v581: f64,
    v582: f64,
    v583: i64,
    v584: i128,
    v585: i64,
    v586: i128,
    v587: u64,
    v588: i32,
    v589: u64,
    v59: i64,
    v590: f32,
    v591: u64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i64,
    v596: u32,
    v597: u32,
    v598: u32,
    v599: f32,
    v6: i32,
    v60: i64,
    v600: f32,
    v601: i64,
    v602: i8,
    v603: i64,
    v604: f64,
    v605: f64,
    v606: f64,
    v607: f64,
    v608: f64,
    v609: f64,
    v61: u64,
    v610: f64,
    v611: f64,
    v612: f64,
    v614: f64,
    v615: u8,
    v616: i128,
    v617: f32,
    v618: u64,
    v619: f64,
    v62: i64,
    v620: f64,
    v621: f64,
    v622: u32,
    v623: u32,
    v624: i64,
    v625: i32,
    v626: f64,
    v627: f64,
    v628: f64,
    v629: f64,
    v63: u64,
    v630: i64,
    v631: f64,
    v632: f64,
    v633: f64,
    v634: f64,
    v635: i64,
    v636: f64,
    v637: i64,
    v638: i8,
    v639: f64,
    v64: i64,
    v640: f32,
    v641: f64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: i64,
    v646: f64,
    v647: f64,
    v648: f64,
    v649: f64,
    v65: i64,
    v66: u64,
    v662: i64,
    v663: f64,
    v664: f64,
    v665: i64,
    v666: i128,
    v667: i128,
    v668: i64,
    v67: i64,
    v670: i64,
    v671: i64,
    v672: f64,
    v673: f64,
    v674: f64,
    v675: f64,
    v676: f64,
    v677: f64,
    v678: f64,
    v679: bool,
    v68: u64,
    v680: i8,
    v681: f64,
    v682: bool,
    v683: i8,
    v684: u64,
    v685: i8,
    v686: f64,
    v687: f64,
    v688: i64,
    v689: f64,
    v69: i64,
    v690: f64,
    v691: i64,
    v692: i64,
    v693: f64,
    v694: i64,
    v695: f64,
    v696: f64,
    v697: f64,
    v698: i64,
    v699: i64,
    v7: u64,
    v70: i64,
    v700: u64,
    v701: f64,
    v702: u64,
    v703: f64,
    v704: f64,
    v705: i64,
    v706: i64,
    v707: f64,
    v708: f64,
    v709: f64,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: i64,
    v714: f64,
    v715: f64,
    v716: i64,
    v717: f64,
    v718: f64,
    v719: i128,
    v72: i64,
    v720: f64,
    v721: i64,
    v722: f64,
    v723: f64,
    v724: bool,
    v725: u8,
    v726: f64,
    v727: f64,
    v728: f64,
    v729: i8,
    v73: i64,
    v730: f64,
    v731: f64,
    v732: i128,
    v733: i128,
    v734: i64,
    v735: f64,
    v736: f64,
    v737: f64,
    v739: f64,
    v74: i64,
    v740: bool,
    v741: f64,
    v742: f64,
    v743: f64,
    v744: f64,
    v745: f64,
    v746: i64,
    v747: f64,
    v748: f64,
    v749: f64,
    v75: f32,
    v750: f64,
    v751: f64,
    v752: f64,
    v753: f64,
    v754: i64,
    v755: f64,
    v756: i64,
    v757: i64,
    v758: i8,
    v759: f64,
    v76: i128,
    v760: i64,
    v761: i64,
    v763: i64,
    v764: f64,
    v765: f64,
    v766: f64,
    v767: i128,
    v768: f64,
    v769: f64,
    v77: f32,
    v770: u32,
    v771: i128,
    v772: i128,
    v773: f64,
    v774: f64,
    v775: u64,
    v776: f64,
    v777: f64,
    v778: f64,
    v779: f64,
    v78: i8,
    v780: f64,
    v781: f64,
    v782: f64,
    v783: f64,
    v784: u32,
    v785: u32,
    v786: u32,
    v787: u32,
    v788: u32,
    v789: u32,
    v79: i64,
    v792: u32,
    v793: u32,
    v794: u32,
    v795: u32,
    v796: u32,
    v797: u32,
    v798: i128,
    v799: i128,
    v8: i64,
    v80: i64,
    v800: i128,
    v801: i128,
    v802: i128,
    v803: f64,
    v804: f64,
    v805: f64,
    v806: f64,
    v807: i128,
    v808: i128,
    v809: i128,
    v81: i64,
    v810: i128,
    v811: i128,
    v812: i128,
    v813: i128,
    v814: f64,
    v815: f64,
    v816: f64,
    v817: f64,
    v818: f64,
    v819: f64,
    v82: i64,
    v820: f64,
    v821: i128,
    v822: i128,
    v823: i128,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: f64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: u64,
    v94: i32,
    v95: i32,
    v96: f64,
    v97: u64,
    v98: u64,
    v99: u64,
    x: i32,
    xa: f64,
    xb: i64,
    xc: i64,
    xd: i64,
    xe: i64,
    xf: f64,
    xg: i64,
    xh: i64,
    xi: i128,
    xj: f32,
}

// split-helper 1/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part0(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincosf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v6 = ((l.a2.wrapping_add(440_i64)) as i32);
            l.v7 = ((l.a2.wrapping_add(444_i64)) as u64);
            l.v8 = (l.a3.wrapping_add(400_i64));
            l.v637 = l.a3;
            l.v9 = ((l.a3.wrapping_add(484_i64)) as f64);
            l.v690 = (l.a4 as f64);
            return Some(if ((l.v8 < 0_i64) || ({ let _ = ({ l.v10 = (l.a4.wrapping_add(344_i64)); (l.v10 as i64) }); (l.v8 >= (l.v10.wrapping_add(32_i64))) })) { 1 } else { 5 });
        }
        1 => {
            l.v11 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(10);
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            return Some(9);
        }
        5 => {
            l.v11 = ((l.v10.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v8))));
            return Some(if (0_i64 == 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(10);
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            return Some(9);
        }
        9 => {
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            l.v641 = ((l.v9 as i64) as f64);
            let _ = sub_225270(&[0_i64, 1_i64, l.v760, 0_i64, 0_i64]);
            l.v9 = ((l.v641 as i64) as f64);
            return Some(10);
        }
        10 => {
            l.v12 = ((l.v11.wrapping_add(53_i64)) as f64);
            l.v13 = 9223372036854775807_i64;
            return Some(if ((l.v12 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 11 } else { 12 });
        }
        11 => {
            l.v13 = (l.v12 as i64);
            return Some(12);
        }
        12 => {
            return Some(if (l.v13 == 6_i64) { 13 } else { 29 });
        }
        13 => {
            l.v639 = ((l.v9 as i64) as f64);
            l.v16 = (sub_1fa2670(&[(l.v11.wrapping_add(51_i64)), ((180.0_f64).to_bits() as i64)]) as f64);
            return Some(if (((l.v6 as i64) & 1_i64) != 0_i64) { 14 } else { 28 });
        }
        14 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.a1.wrapping_add(11376_i64)) != 0_i64) { 15 } else { 16 });
        }
        15 => {
            l.v17 = ((l.a1.wrapping_add(11380_i64)) as u64);
            return Some(16);
        }
        16 => {
            l.v18 = ((l.a1.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(1143);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v19 = (l.a1.wrapping_add(11256_i64));
            l.v20 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v19.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(1299);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v21 = (l.v20.wrapping_add(l.v19));
            l.v22 = ((l.v21.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v22 as i64) <= (l.v7 as i64)) { 23 } else { 24 });
        }
        23 => {
            let _ = sub_172658(&[(l.v7 as i64), (l.v22 as i64), 0_i64]);
            return Some(24);
        }
        24 => {
            l.v23 = (((l.v639 as i64).wrapping_mul((l.v11.wrapping_add(56_i64)))) as f32);
            l.v640 = ((l.v23 as i64) as f32);
            l.v24 = ((l.v21.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v7 as i64)))));
            return Some(if ((l.v16 as i64) == ((0.0_f64).to_bits() as i64)) { 25 } else { 26 });
        }
        25 => {
            let _ = (((l.v24.wrapping_add(25_i64)).wrapping_add(4_i64)), 3_i64);
            l.v617 = (((l.v24.wrapping_add(21_i64)).wrapping_add(1_i64)) as f32);
            l.v600 = (((l.v24.wrapping_add(21_i64)).wrapping_add(2_i64)) as f32);
            let _ = sincosf(&[((l.v617 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v795 as i64), (l.v794 as i64)]);
            l.xi = ((l.v794 as i64) as i128);
            let _ = sincosf(&[((l.v600 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v793 as i64), (l.v792 as i64)]);
            l.v667 = ((l.v793 as i64) as i128);
            let _ = sincosf(&[(((0.5_f64).to_bits() as i64).wrapping_mul(((l.v24.wrapping_add(21_i64)).wrapping_add(3_i64)))), (l.v797 as i64), (l.v796 as i64)]);
            l.v30 = (_mm_unpacklo_ps(&[(l.v795 as i64), (l.v792 as i64)]) as i128);
            l.v31 = ((l.xi as i64) as i128);
            l.v32 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v792 as i64), _mm_unpacklo_ps(&[(l.xi as i64), (l.v667 as i64)]), 64_i64]), _mm_shuffle_ps(&[(l.v30 as i64), (l.v30 as i64), 16_i64])]) as i128);
            let _ = (((l.v31 as i64).wrapping_add(0_i64)), (((l.xi as i64).wrapping_add(0_i64)).wrapping_mul(((l.v667 as i64).wrapping_add(0_i64)))));
            l.v33 = (_mm_unpacklo_ps(&[(l.v797 as i64), (l.v796 as i64)]) as i128);
            l.v34 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v33 as i64), (l.v33 as i64), 84_i64]), _mm_shuffle_ps(&[(l.v31 as i64), (l.v32 as i64), 176_i64])]) as i128);
            l.v35 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v33 as i64), (l.v33 as i64), 1_i64]), (l.v32 as i64)]) as i128);
            l.v36 = (_mm_shuffle_ps(&[_mm_sub_ps(&[(l.v35 as i64), (l.v34 as i64)]), _mm_add_ps(&[(l.v35 as i64), (l.v34 as i64)]), 216_i64]) as i128);
            let _ = ((l.v24.wrapping_add(11_i64)), _mm_shuffle_ps(&[(l.v36 as i64), (l.v36 as i64), 216_i64]));
            let _ = (((l.v24.wrapping_add(25_i64)).wrapping_add(12_i64)), 1_i64);
            l.v37 = l.v24;
            let _ = ((l.v38 as i64), (((l.v617 as i64) as u32) as i64));
            let _ = ((l.v39 as i64), (((l.v600 as i64) as u32) as i64));
            let _ = ((l.v40 as i64), (((l.v640 as i64) as u32) as i64));
            return Some(27);
        }
        26 => {
            let _ = (((l.v24.wrapping_add(25_i64)).wrapping_add(4_i64)), 1_i64);
            l.v599 = (((l.v24.wrapping_add(21_i64)).wrapping_add(3_i64)) as f32);
            let _ = sincosf(&[(((0.5_f64).to_bits() as i64).wrapping_mul((l.v599 as i64))), (l.sinx as i64), (l.cosx as i64)]);
            l.v616 = (((l.v24.wrapping_add(21_i64)).wrapping_add(4_i64)) as i128);
            l.v25 = (_mm_mul_ps(&[0_i64, (l.v616 as i64)]) as i128);
            l.xj = ((_mm_shuffle_ps(&[(l.v25 as i64), (l.v25 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            let _ = sincosf(&[((l.v25 as i64).wrapping_add(0_i64)), (l.v789 as i64), (l.v788 as i64)]);
            l.v666 = ((l.v789 as i64) as i128);
            let _ = sincosf(&[(l.xj as i64), (l.v787 as i64), (l.v786 as i64)]);
            l.v26 = (_mm_mul_ps(&[_mm_shuffle_ps(&[_mm_unpacklo_ps(&[(l.v787 as i64), (l.v666 as i64)]), _mm_movelh_ps(&[(l.v788 as i64), (l.v787 as i64)]), 129_i64]), _mm_shuffle_ps(&[_mm_unpacklo_ps(&[(l.v786 as i64), (l.v788 as i64)]), _mm_movelh_ps(&[(l.v666 as i64), (l.v786 as i64)]), 36_i64])]) as i128);
            l.v27 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.cosx as i64), (l.sinx as i64), 0_i64]), (l.v26 as i64)]) as i128);
            l.v28 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.sinx as i64), (l.cosx as i64), 0_i64]), _mm_shuffle_ps(&[(l.v26 as i64), (l.v26 as i64), 177_i64])]) as i128);
            l.v29 = (_mm_shuffle_ps(&[_mm_add_ps(&[(l.v27 as i64), (l.v28 as i64)]), _mm_sub_ps(&[(l.v27 as i64), (l.v28 as i64)]), 156_i64]) as i128);
            let _ = ((l.v24.wrapping_add(11_i64)), _mm_shuffle_ps(&[(l.v29 as i64), (l.v29 as i64), 120_i64]));
            let _ = (((l.v24.wrapping_add(25_i64)).wrapping_add(12_i64)), 1_i64);
            let _ = ((l.v39 as i64), (_mm_shuffle_ps(&[(l.v616 as i64), (l.v616 as i64), 85_i64]).wrapping_add(0_i64)));
            l.v37 = l.v24;
            let _ = ((l.v38 as i64), (((l.v640 as i64) as u32) as i64));
            let _ = ((l.v40 as i64), (((l.v599 as i64) as u32) as i64));
            return Some(27);
        }
        27 => {
            let _ = sub_bb7a10(&[l.v37, (l.v38 as i64), (l.v39 as i64), (l.v40 as i64)]);
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v41 = ((l.v690 as i64) as f64);
            l.v42 = ((l.v690 as i64).wrapping_add(336_i64));
            l.v43 = l.v637;
            l.v44 = ((l.v637.wrapping_add(493_i64)) as u64);
            l.v702 = ((l.v44 as i64) as u64);
            return Some(if (((l.v44 as i64) < (l.v637.wrapping_add(90_i64))) && ((((l.v637.wrapping_add(89_i64)).wrapping_add((4_i64.wrapping_mul((l.v44 as i64))))) != 0_i64) && ((l.v44 as i64) < (l.v637.wrapping_add(87_i64))))) { 30 } else { 46 });
        }
        30 => {
            l.v45 = ((l.v637.wrapping_add(86_i64)).wrapping_add((8_i64.wrapping_mul((l.v44 as i64)))));
            return Some(if (l.v45 == (l.v637.wrapping_add(494_i64))) { 31 } else { 45 });
        }
        31 => {
            l.v46 = (0_i64 as u64);
            return Some(if (l.v45 > 0_i64) { 32 } else { 33 });
        }
        32 => {
            l.v46 = (((l.v637.wrapping_add(86_i64)).wrapping_add((8_i64.wrapping_mul((l.v44 as i64))))) as u64);
            return Some(33);
        }
        33 => {
            return Some(if (0_i64 != 0_i64) { 34 } else { 35 });
        }
        34 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            let _ = sub_225270(&[0_i64, 1_i64, l.v760, 0_i64, 0_i64]);
            l.v44 = ((l.v702 as i64) as u64);
            return Some(35);
        }
        35 => {
            l.v47 = 0_i64;
            return Some(if ((l.v46 as i64) < 0_i64) { 36 } else { 37 });
        }
        36 => {
            l.v47 = (0_i64.wrapping_add((2696_i64.wrapping_mul((l.v46 as i64)))));
            return Some(37);
        }
        37 => {
            l.v601 = l.v47;
            l.v41 = ((l.v690 as i64) as f64);
            return Some(if ((l.v46 as i64) < 0_i64) { 38 } else { 44 });
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v49 = ((l.a4.wrapping_add(8_i64)) as i8);
            return Some(if (l.v8 < 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part1(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(77);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(63);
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
            l.v48 = (l.v637.wrapping_add(494_i64));
            return Some(if ((l.v48 >= 0_i64) && (l.v48 < (l.v42.wrapping_add(32_i64)))) { 47 } else { 52 });
        }
        47 => {
            l.v601 = ((l.v42.wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul(l.v48))));
            return Some(if (0_i64 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(39);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(54);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (0_i64 != 0_i64) { 53 } else { 59 });
        }
        53 => {
            l.v601 = 0_i64;
            return Some(54);
        }
        54 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            let _ = sub_225270(&[0_i64, 1_i64, l.v760, 0_i64, 0_i64]);
            l.v41 = ((l.v690 as i64) as f64);
            l.v44 = ((l.v702 as i64) as u64);
            l.v49 = ((l.a4.wrapping_add(8_i64)) as i8);
            return Some(if (l.v8 < 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(77);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(63);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v601 = 0_i64;
            l.v49 = ((l.a4.wrapping_add(8_i64)) as i8);
            return Some(if (l.v8 < 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(77);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v50 = ((l.v41 as i64).wrapping_add(344_i64));
            return Some(if (l.v8 < (l.v50.wrapping_add(32_i64))) { 64 } else { 76 });
        }
        64 => {
            l.v51 = ((l.v50.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v8))));
            return Some(if (0_i64 != 0_i64) { 65 } else { 69 });
        }
        65 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            let _ = sub_225270(&[0_i64, 1_i64, l.v760, 0_i64, 0_i64]);
            l.v44 = ((l.v702 as i64) as u64);
            l.v52 = l.v601;
            return Some(if (((l.v49 as i64) & 1_i64) == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(87);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(73);
        }
        69 => {
            l.v52 = l.v601;
            return Some(if (((l.v49 as i64) & 1_i64) == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(87);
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
            l.v53 = ((l.a2.wrapping_add(522_i64)) as i8);
            l.v689 = ((l.v637.wrapping_add(454_i64)) as f64);
            l.v54 = ((((3.0_f64).to_bits() as i64).wrapping_mul((l.v689 as i64))) as f64);
            l.v20 = 0_i64;
            l.v55 = l.a1;
            return Some(92);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v52 = l.v601;
            l.v51 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 78 } else { 83 });
        }
        78 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            let _ = sub_225270(&[0_i64, 1_i64, l.v760, 0_i64, 0_i64]);
            l.v44 = ((l.v702 as i64) as u64);
            return Some(if (((l.v49 as i64) & 1_i64) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(87);
        }
        _ => None,
    }
}

// split-helper 3/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part2(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(74);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(if (((l.v49 as i64) & 1_i64) != 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(74);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (((l.v51.wrapping_add(39_i64)) != ((0.0_f64).to_bits() as i64)) || (((l.v51.wrapping_add(40_i64)) != ((0.0_f64).to_bits() as i64)) || ((l.v51.wrapping_add(41_i64)) != ((0.0_f64).to_bits() as i64)))) { 88 } else { 90 });
        }
        88 => {
            return Some(74);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v20 = (l.a4.wrapping_add(9_i64));
            l.v53 = ((l.a2.wrapping_add(522_i64)) as i8);
            l.v689 = ((l.v637.wrapping_add(454_i64)) as f64);
            l.v54 = ((((3.0_f64).to_bits() as i64).wrapping_mul((l.v689 as i64))) as f64);
            l.a3 = (((((l.a3 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v729 = (1_i64 as i8);
            l.v685 = (1_i64 as i8);
            l.v680 = (1_i64 as i8);
            l.v55 = l.a1;
            return Some(if ((l.v20 & (l.v53 as i64)) == 0_i64) { 91 } else { 202 });
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v14 = ((l.v55.wrapping_add(6482_i64)) as u64);
            l.v56 = (((((_mm_cmpeq_sd(&[(l.v689 as i64), 0_i64]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
            l.v57 = (l.a2.wrapping_add(136_i64));
            l.v58 = ((l.a2.wrapping_add(144_i64)) as u64);
            l.v15 = ((l.a2.wrapping_add(168_i64)) as u64);
            l.a3 = (l.a2.wrapping_add(160_i64));
            return Some(if (((l.v14 as i64) | (if ((l.v58 as i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 93 } else { 105 });
        }
        93 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(95);
        }
        95 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(1143);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v59 = (l.v55.wrapping_add(11256_i64));
            l.v60 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v59.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(1299);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v61 = (l.v57 as u64);
            l.v62 = (l.v60.wrapping_add(l.v59));
            l.v63 = ((l.v62.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v63 as i64) <= (l.v61 as i64)) { 102 } else { 104 });
        }
        102 => {
            return Some(201);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = (((l.v62.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v61 as i64))).wrapping_add(405_i64)))), (l.v56 as i64));
            return Some(105);
        }
        105 => {
            return Some(if (((l.v14 as i64) | (if ((l.v15 as i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 106 } else { 118 });
        }
        106 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 107 } else { 108 });
        }
        107 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(108);
        }
        108 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 109 } else { 111 });
        }
        109 => {
            return Some(1143);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v64 = (l.v55.wrapping_add(11256_i64));
            l.v65 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v64.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(1299);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v66 = (l.a3 as u64);
            l.v67 = (l.v65.wrapping_add(l.v64));
            l.v68 = ((l.v67.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v68 as i64) <= (l.v66 as i64)) { 115 } else { 117 });
        }
        115 => {
            return Some(199);
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = (((l.v67.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v66 as i64))).wrapping_add(405_i64)))), ((l.v56 as i64) & (!(l.a3.wrapping_add(12_i64)))));
            return Some(118);
        }
        118 => {
            return Some(if (((l.v14 as i64) | (if ((l.v58 as i64) < 2_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 119 } else { 131 });
        }
        119 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part3(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(121);
        }
        121 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 122 } else { 124 });
        }
        122 => {
            return Some(1143);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v69 = (l.v55.wrapping_add(11256_i64));
            l.v70 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v69.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(1299);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v61 = ((l.v57.wrapping_add(3_i64)) as u64);
            l.v71 = (l.v70.wrapping_add(l.v69));
            l.v63 = ((l.v71.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v63 as i64) <= (l.v61 as i64)) { 128 } else { 130 });
        }
        128 => {
            return Some(201);
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = (((l.v71.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v61 as i64))).wrapping_add(405_i64)))), (l.v56 as i64));
            return Some(131);
        }
        131 => {
            return Some(if (((l.v14 as i64) | (if ((l.v15 as i64) < 2_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 132 } else { 144 });
        }
        132 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 133 } else { 134 });
        }
        133 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(134);
        }
        134 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 135 } else { 137 });
        }
        135 => {
            return Some(1143);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v72 = (l.v55.wrapping_add(11256_i64));
            l.v73 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v72.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(1299);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v66 = ((l.a3.wrapping_add(4_i64)) as u64);
            l.v74 = (l.v73.wrapping_add(l.v72));
            l.v68 = ((l.v74.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v68 as i64) <= (l.v66 as i64)) { 141 } else { 143 });
        }
        141 => {
            return Some(199);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = (((l.v74.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v66 as i64))).wrapping_add(405_i64)))), ((l.v56 as i64) & (!(l.a3.wrapping_add(28_i64)))));
            return Some(144);
        }
        144 => {
            l.v75 = ((l.v54 as i64) as f32);
            let _ = (((l.v76 as i64).wrapping_add(0_i64)), (l.v689 as i64));
            l.v77 = (((((3.0_f64).to_bits() as i64).wrapping_sub((l.v75 as i64))).wrapping_add(((1.6999998_f64).to_bits() as i64))) as f32);
            l.v78 = (((((_mm_cmpneq_sd(&[0_i64, (l.v76 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
            l.v43 = l.v637;
            return Some(if (((l.v14 as i64) | (if ((l.v58 as i64) < 3_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 145 } else { 157 });
        }
        145 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 146 } else { 147 });
        }
        146 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(147);
        }
        147 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 148 } else { 150 });
        }
        148 => {
            return Some(1143);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v79 = (l.v55.wrapping_add(11256_i64));
            l.v80 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v79.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(1299);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v61 = ((l.v57.wrapping_add(6_i64)) as u64);
            l.v81 = (l.v80.wrapping_add(l.v79));
            l.v63 = ((l.v81.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v63 as i64) <= (l.v61 as i64)) { 154 } else { 156 });
        }
        154 => {
            return Some(201);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v82 = (l.v81.wrapping_add(32_i64));
            l.v83 = (432_i64.wrapping_mul((l.v61 as i64)));
            let _ = ((l.v82.wrapping_add((l.v83.wrapping_add(405_i64)))), (l.v78 as i64));
            let _ = ((l.v82.wrapping_add((l.v83.wrapping_add(332_i64)))), (l.v77 as i64));
            let _ = ((l.v82.wrapping_add((l.v83.wrapping_add(412_i64)))), 1_i64);
            return Some(157);
        }
        157 => {
            return Some(if (((l.v14 as i64) | (if ((l.v15 as i64) < 3_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 158 } else { 170 });
        }
        158 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 159 } else { 160 });
        }
        159 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part4(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        160 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 161 } else { 163 });
        }
        161 => {
            return Some(1143);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v84 = (l.v55.wrapping_add(11256_i64));
            l.v85 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v84.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(1299);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v66 = ((l.a3.wrapping_add(8_i64)) as u64);
            l.v86 = (l.v85.wrapping_add(l.v84));
            l.v68 = ((l.v86.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v68 as i64) <= (l.v66 as i64)) { 167 } else { 169 });
        }
        167 => {
            return Some(199);
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = (((l.v86.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v66 as i64))).wrapping_add(405_i64)))), ((if ((l.v689 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & ((l.a3.wrapping_add(44_i64)) ^ 1_i64)));
            l.v43 = l.v637;
            return Some(170);
        }
        170 => {
            return Some(if (((l.v14 as i64) | (if ((l.v58 as i64) < 4_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(183);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 174 } else { 175 });
        }
        174 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(175);
        }
        175 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 176 } else { 178 });
        }
        176 => {
            return Some(1143);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v87 = (l.v55.wrapping_add(11256_i64));
            l.v88 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v87.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(1299);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v61 = ((l.v57.wrapping_add(9_i64)) as u64);
            l.v89 = (l.v88.wrapping_add(l.v87));
            l.v63 = ((l.v89.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v63 as i64) > (l.v61 as i64)) { 182 } else { 200 });
        }
        182 => {
            l.v90 = (l.v89.wrapping_add(32_i64));
            l.v91 = (432_i64.wrapping_mul((l.v61 as i64)));
            let _ = ((l.v90.wrapping_add((l.v91.wrapping_add(405_i64)))), (l.v78 as i64));
            let _ = ((l.v90.wrapping_add((l.v91.wrapping_add(332_i64)))), (l.v77 as i64));
            let _ = ((l.v90.wrapping_add((l.v91.wrapping_add(412_i64)))), 1_i64);
            return Some(183);
        }
        183 => {
            return Some(if (((l.v14 as i64) | (if ((l.v15 as i64) < 4_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 184 } else { 187 });
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v729 = (0_i64 as i8);
            l.v685 = ((l.v53 as i64) as i8);
            l.v680 = (l.v20 as i8);
            l.v44 = ((l.v702 as i64) as u64);
            return Some(203);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 188 } else { 189 });
        }
        188 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(189);
        }
        189 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 190 } else { 192 });
        }
        190 => {
            return Some(1143);
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v14 = ((l.v55.wrapping_add(11256_i64)) as u64);
            l.v92 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if (((l.v14 as i64).wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(1299);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v66 = ((l.a3.wrapping_add(12_i64)) as u64);
            l.v93 = ((l.v92.wrapping_add((l.v14 as i64))) as u64);
            l.v68 = (((l.v93 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v68 as i64) > (l.v66 as i64)) { 196 } else { 198 });
        }
        196 => {
            l.a3 = (l.a3.wrapping_add(60_i64));
            l.a3 = (((((l.a3 as i64) >> 8) << 8) | ((((if ((l.v689 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (l.a3 ^ 1_i64)) as u8) as i64)));
            let _ = ((((l.v93 as i64).wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v66 as i64))).wrapping_add(405_i64)))), l.a3);
            return Some(185);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            let _ = sub_172658(&[(l.v66 as i64), (l.v68 as i64), 0_i64]);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part5(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1011f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            let _ = sub_172658(&[(l.v61 as i64), (l.v63 as i64), 0_i64]);
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v94 = (0_i64 as i32);
            return Some(if ((l.v44 as i64) < (l.v43.wrapping_add(87_i64))) { 204 } else { 205 });
        }
        204 => {
            l.v94 = (((((l.v43.wrapping_add(86_i64)).wrapping_add((8_i64.wrapping_mul((l.v44 as i64))))) | (((l.v43.wrapping_add(86_i64)).wrapping_add((8_i64.wrapping_mul((l.v44 as i64))))).wrapping_shr((31_i64 as u32)))).wrapping_add(1_i64)) as i32);
            return Some(205);
        }
        205 => {
            l.v95 = (0_i64 as i32);
            return Some(if ((l.v55.wrapping_add(6336_i64)) == 1_i64) { 206 } else { 207 });
        }
        206 => {
            l.v95 = ((l.v94 as i64) as i32);
            return Some(207);
        }
        207 => {
            l.v722 = ((l.v54 as i64) as f64);
            l.x = ((l.v95 as i64) as i32);
            l.v618 = ((l.v95 as i64) as u64);
            return Some(if ((l.v55.wrapping_add(4008_i64)) <= (l.v95 as i64)) { 208 } else { 212 });
        }
        208 => {
            return Some(if ((l.v95 as i64) != 0_i64) { 209 } else { 210 });
        }
        209 => {
            l.v96 = (0_i64 as f64);
            return Some(211);
        }
        210 => {
            l.v96 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(211);
        }
        211 => {
            return Some(213);
        }
        212 => {
            l.v96 = (((l.v55.wrapping_add(4000_i64)).wrapping_add((4_i64.wrapping_mul((l.v95 as i64))))) as f64);
            return Some(213);
        }
        213 => {
            l.v765 = ((l.v96 as i64) as f64);
            l.v665 = sub_1011f50(&[(l.v43.wrapping_add(401_i64)), (l.v44 as i64), l.a3]);
            l.v97 = (((l.v43.wrapping_add(281_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v97 as i64) == 4_i64) { 214 } else { 220 });
        }
        214 => {
            l.v101 = ((l.v43.wrapping_add(282_i64)) as i128);
            return Some(215);
        }
        215 => {
            l.v732 = ((l.v101 as i64) as i128);
            l.v98 = ((l.v618 as i64) as u64);
            l.v102 = (l.v665.wrapping_add(224_i64));
            return Some(if ((l.v52.wrapping_add(768_i64)) == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(300);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(231);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if ((l.v97 as i64) == 3_i64) { 221 } else { 223 });
        }
        221 => {
            l.v101 = ((l.v43.wrapping_add(564_i64)) as i128);
            let _ = (((l.v101 as i64).wrapping_add(0_i64)), (l.v101 as i64));
            return Some(215);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if ((l.v97 as i64) == 2_i64) { 224 } else { 295 });
        }
        224 => {
            l.v99 = ((l.v43.wrapping_add(283_i64)) as u64);
            return Some(if ((l.v43.wrapping_add(2256_i64)) != 0_i64) { 225 } else { 227 });
        }
        225 => {
            l.v100 = (0_i64 as i128);
            let _ = (((l.v100 as i64).wrapping_add(0_i64)), (l.v99 as i64));
            return Some(296);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v103 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v99 as i64), 0_i64]), 0_i64]) as i128);
            l.v104 = (_mm_unpackhi_pd(&[(l.v103 as i64), (l.v103 as i64)]) as i128);
            let _ = (((l.v104 as i64).wrapping_add(0_i64)), (((l.v104 as i64).wrapping_add(0_i64)).wrapping_add(((l.v103 as i64).wrapping_add(0_i64)))));
            l.v732 = ((l.v104 as i64) as i128);
            l.v102 = (l.v665.wrapping_add(224_i64));
            return Some(if ((l.v52.wrapping_add(768_i64)) == 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(300);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(if (l.v102 != 0_i64) { 232 } else { 270 });
        }
        232 => {
            l.i = (l.v665.wrapping_add(232_i64));
            return Some(233);
        }
        233 => {
            return Some(if true { 234 } else { 269 });
        }
        234 => {
            l.v120 = (l.v102.wrapping_add(360_i64));
            l.v643 = l.v102;
            l.v603 = (l.v102.wrapping_add(626_i64));
            l.v121 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v603))));
            l.v122 = -1_i64;
            return Some(236);
        }
        235 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(233);
        }
        236 => {
            return Some(if (l.v121 == 0_i64) { 237 } else { 239 });
        }
        237 => {
            l.v122 = l.v603;
            return Some(265);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v123 = (l.v120.wrapping_add(24_i64));
            l.v124 = ((l.v120.wrapping_add(16_i64)) as u64);
            l.v125 = (((l.v124 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v124 as i64) >= 8_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part6(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v124 = (8_i64 as u64);
            return Some(241);
        }
        241 => {
            l.v126 = ((l.v125 as i64).wrapping_neg());
            l.v127 = (memcmp(&[0_i64, (l.v120.wrapping_add(8_i64)), (l.v124 as i64)]) as i32);
            return Some(if ((l.v127 as i64) != 0_i64) { 242 } else { 243 });
        }
        242 => {
            l.v126 = (l.v127 as i64);
            return Some(243);
        }
        243 => {
            l.v128 = (((if (l.v126 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v126 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v122 = (l.v122 as i64).wrapping_add(1_i64) as i64;
            l.v121 = (l.v121 as i64).wrapping_sub(24_i64);
            l.v120 = l.v123;
            return Some(if ((l.v128 as i64) == 1_i64) { 236 } else { 244 });
        }
        244 => {
            return Some(if ((l.v128 as i64) == 0_i64) { 245 } else { 264 });
        }
        245 => {
            l.v129 = (32_i64.wrapping_mul(l.v122));
            l.v130 = (l.v129.wrapping_add(l.v643));
            l.v55 = l.a1;
            l.v52 = l.v601;
            return Some(match (l.v643.wrapping_add(l.v129)) {
                0_i64 => 247, /* unrecovered variant at 0x685c00 */
                1_i64 => 249, /* unrecovered variant at 0x685c00 */
                2_i64 => 251, /* unrecovered variant at 0x685c00 */
                3_i64 => 259, /* unrecovered variant at 0x685c00 */
                _ => 261, /* unrecovered default arm at 0x685c00 */
            });
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v131 = (0_i64 as i8);
            l.v98 = ((l.v618 as i64) as u64);
            return Some(272);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v131 = ((l.v130.wrapping_add(1_i64)) as i8);
            l.v98 = ((l.v618 as i64) as u64);
            return Some(272);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v132 = (l.v130.wrapping_add(8_i64));
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if (l.v132 != 0_i64) { 252 } else { 256 });
        }
        252 => {
            return Some(if (l.v132 == 1_i64) { 253 } else { 254 });
        }
        253 => {
            l.v133 = ((l.v130.wrapping_add(16_i64)) as f64);
            return Some(255);
        }
        254 => {
            l.v133 = ((l.v130.wrapping_add(16_i64)) as f64);
            return Some(255);
        }
        255 => {
            return Some(257);
        }
        256 => {
            l.v134 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v130.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v133 = (((_mm_unpackhi_pd(&[(l.v134 as i64), (l.v134 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v134 as i64).wrapping_add(0_i64)))) as f64);
            return Some(257);
        }
        257 => {
            l.v131 = ((if ((l.v133 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(272);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v131 = ((if ((l.v130.wrapping_add(24_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v98 = ((l.v618 as i64) as u64);
            return Some(272);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v716 = 0_i64;
            l.v602 = (1_i64 as i8);
            l.v116 = (0_i64 != 0_i64);
            l.v55 = l.a1;
            l.v52 = l.v601;
            return Some(293);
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
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if (l.i == 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(269);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v102 = (l.v643.wrapping_add(((8_i64.wrapping_mul(l.v122)).wrapping_add(632_i64))));
            return Some(233);
        }
        269 => {
            l.v131 = (0_i64 as i8);
            l.v55 = l.a1;
            l.v52 = l.v601;
            return Some(271);
        }
        270 => {
            l.v131 = (0_i64 as i8);
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v716 = 0_i64;
            l.v602 = (1_i64 as i8);
            return Some(if ((((l.v732 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) || ((l.v131 as i64) != 0_i64)) { 273 } else { 275 });
        }
        273 => {
            return Some(303);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v135 = (0_i64 as u64);
            return Some(if (((l.v732 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 276 } else { 277 });
        }
        276 => {
            l.v135 = (((l.v732 as i64).wrapping_add(0_i64)) as u64);
            return Some(277);
        }
        277 => {
            l.v136 = (-1_i64 as u64);
            return Some(if (((l.v732 as i64).wrapping_add(0_i64)) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 278 } else { 279 });
        }
        278 => {
            l.v136 = ((l.v135 as i64) as u64);
            return Some(279);
        }
        279 => {
            return Some(if (0_i64 != 0_i64) { 280 } else { 284 });
        }
        _ => None,
    }
}

// split-helper 8/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part7(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            let _ = sub_225270(&[0_i64, 1_i64, l.v760, 0_i64, 0_i64]);
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if ((l.v136 as i64) >= 0_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(302);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(288);
        }
        284 => {
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if ((l.v136 as i64) >= 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(302);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v137 = ((l.v52.wrapping_add(109_i64)) as i128);
            return Some(if (((l.v137 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 289 } else { 290 });
        }
        289 => {
            l.v137 = (0_i64 as i128);
            return Some(290);
        }
        290 => {
            l.v138 = (272_i64.wrapping_mul((l.v136 as i64)));
            return Some(if ((l.v52.wrapping_add(864_i64)) == 0_i64) { 291 } else { 292 });
        }
        291 => {
            l.v137 = (0_i64 as i128);
            return Some(292);
        }
        292 => {
            l.v716 = (0_i64.wrapping_add(l.v138));
            let _ = (((l.v137 as i64).wrapping_add(0_i64)), (((l.v137 as i64).wrapping_add(0_i64)).wrapping_add((0_i64.wrapping_add((l.v138.wrapping_add(240_i64)))))));
            l.v732 = ((l.v137 as i64) as i128);
            l.v116 = ((if (((l.v137 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v602 = (0_i64 as i8);
            return Some(293);
        }
        293 => {
            l.v98 = ((l.v618 as i64) as u64);
            return Some(351);
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v100 = (-4616189618054758400_i64 as i128);
            return Some(296);
        }
        296 => {
            l.v732 = ((l.v100 as i64) as i128);
            l.v102 = (l.v665.wrapping_add(224_i64));
            return Some(if ((l.v52.wrapping_add(768_i64)) != 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(231);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v602 = (1_i64 as i8);
            return Some(if (l.v102 == 0_i64) { 301 } else { 305 });
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v716 = 0_i64;
            return Some(303);
        }
        303 => {
            l.v116 = (0_i64 != 0_i64);
            return Some(351);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v711 = (l.v665.wrapping_add(232_i64));
            l.v716 = 0_i64;
            l.v642 = l.v102;
            return Some(306);
        }
        306 => {
            return Some(if true { 307 } else { 350 });
        }
        307 => {
            l.v105 = (l.v102.wrapping_add(360_i64));
            l.v668 = l.v102;
            l.v705 = (l.v102.wrapping_add(626_i64));
            l.v106 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v705))));
            l.v107 = -1_i64;
            return Some(308);
        }
        308 => {
            return Some(if (l.v106 == 0_i64) { 309 } else { 311 });
        }
        309 => {
            l.v107 = l.v705;
            return Some(346);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v108 = (l.v105.wrapping_add(24_i64));
            l.v109 = ((l.v105.wrapping_add(16_i64)) as u64);
            l.v110 = (((l.v109 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v109 as i64) >= 12_i64) { 312 } else { 313 });
        }
        312 => {
            l.v109 = (12_i64 as u64);
            return Some(313);
        }
        313 => {
            l.v111 = ((l.v110 as i64).wrapping_neg());
            l.v112 = (memcmp(&[0_i64, (l.v105.wrapping_add(8_i64)), (l.v109 as i64)]) as i32);
            return Some(if ((l.v112 as i64) != 0_i64) { 314 } else { 315 });
        }
        314 => {
            l.v111 = (l.v112 as i64);
            return Some(315);
        }
        315 => {
            l.v113 = (((if (l.v111 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v111 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v107 = (l.v107 as i64).wrapping_add(1_i64) as i64;
            l.v106 = (l.v106 as i64).wrapping_sub(24_i64);
            l.v105 = l.v108;
            return Some(if ((l.v113 as i64) == 1_i64) { 308 } else { 316 });
        }
        316 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 317 } else { 345 });
        }
        317 => {
            l.v114 = (32_i64.wrapping_mul(l.v107));
            l.v55 = l.a1;
            l.v52 = l.v601;
            l.v98 = ((l.v618 as i64) as u64);
            l.v102 = l.v642;
            l.v115 = (l.v114.wrapping_add(l.v668));
            return Some(match (l.v668.wrapping_add(l.v114)) {
                0_i64 => 319, /* unrecovered variant at 0x685c00 */
                1_i64 => 321, /* unrecovered variant at 0x685c00 */
                2_i64 => 326, /* unrecovered variant at 0x685c00 */
                3_i64 => 337, /* unrecovered variant at 0x685c00 */
                _ => 342, /* unrecovered default arm at 0x685c00 */
            });
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v716 = 0_i64;
            l.v116 = (0_i64 != 0_i64);
            return Some(293);
        }
        _ => None,
    }
}

// split-helper 9/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part8(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if ((l.v115.wrapping_add(1_i64)) == 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(302);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(231);
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v117 = (l.v115.wrapping_add(8_i64));
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if (l.v117 != 0_i64) { 327 } else { 331 });
        }
        327 => {
            return Some(if (l.v117 == 1_i64) { 328 } else { 329 });
        }
        328 => {
            l.v118 = ((l.v115.wrapping_add(16_i64)) as f64);
            return Some(330);
        }
        329 => {
            l.v118 = ((l.v115.wrapping_add(16_i64)) as f64);
            return Some(330);
        }
        330 => {
            return Some(332);
        }
        331 => {
            l.v119 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v115.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v118 = (((_mm_unpackhi_pd(&[(l.v119 as i64), (l.v119 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v119 as i64).wrapping_add(0_i64)))) as f64);
            return Some(332);
        }
        332 => {
            return Some(if ((l.v118 as i64) != ((0.0_f64).to_bits() as i64)) { 333 } else { 335 });
        }
        333 => {
            return Some(231);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(302);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if ((l.v115.wrapping_add(24_i64)) == 0_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(302);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(231);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(231);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v98 = ((l.v618 as i64) as u64);
            return Some(if (l.v711 == 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(350);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v711 = (l.v711 as i64).wrapping_sub(1_i64) as i64;
            l.v102 = (l.v668.wrapping_add(((8_i64.wrapping_mul(l.v107)).wrapping_add(632_i64))));
            return Some(306);
        }
        350 => {
            l.v116 = (0_i64 != 0_i64);
            l.v55 = l.a1;
            l.v52 = l.v601;
            return Some(351);
        }
        351 => {
            return Some(if (!((l.v116 as i64) != 0_i64)) { 352 } else { 353 });
        }
        352 => {
            l.v732 = (0_i64 as i128);
            return Some(353);
        }
        353 => {
            return Some(if ((l.v55.wrapping_add(3960_i64)) > (l.v98 as i64)) { 354 } else { 356 });
        }
        354 => {
            l.v139 = (((l.v55.wrapping_add(3952_i64)).wrapping_add((4_i64.wrapping_mul((l.v98 as i64))))) as f64);
            return Some(358);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(if ((l.x as i64) != 0_i64) { 357 } else { 361 });
        }
        357 => {
            l.v139 = (0_i64 as f64);
            return Some(358);
        }
        358 => {
            return Some(if (((if ((l.v139 as i64) != ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (l.v685 as i64)) != 0_i64) { 359 } else { 360 });
        }
        359 => {
            l.v140 = (_mm_cmpneq_sd(&[0_i64, (l.v732 as i64)]) as i128);
            l.v141 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v140 as i64), 0_i64]), _mm_and_pd(&[(l.v732 as i64), (l.v140 as i64)])]) as i128);
            let _ = (((l.v141 as i64).wrapping_add(0_i64)), (((l.v141 as i64).wrapping_add(0_i64)).wrapping_mul((l.v139 as i64))));
            l.v732 = ((l.v141 as i64) as i128);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part9(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            l.v142 = (l.v665.wrapping_add(224_i64));
            l.v143 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v142 == 0_i64) { 362 } else { 364 });
        }
        362 => {
            return Some(394);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.v712 = (l.v665.wrapping_add(232_i64));
            l.v644 = (l.v665.wrapping_add(224_i64));
            return Some(365);
        }
        365 => {
            return Some(if (2_i64 != 0_i64) { 366 } else { 384 });
        }
        366 => {
            l.v144 = (l.v142.wrapping_add(360_i64));
            l.v670 = l.v142;
            l.v706 = (l.v142.wrapping_add(626_i64));
            l.v145 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v706))));
            l.v146 = -1_i64;
            return Some(367);
        }
        367 => {
            return Some(if (l.v145 == 0_i64) { 368 } else { 370 });
        }
        368 => {
            l.v146 = l.v706;
            return Some(377);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v147 = (l.v144.wrapping_add(24_i64));
            l.v148 = ((l.v144.wrapping_add(16_i64)) as u64);
            l.v149 = (((l.v148 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v148 as i64) >= 4_i64) { 371 } else { 372 });
        }
        371 => {
            l.v148 = (4_i64 as u64);
            return Some(372);
        }
        372 => {
            l.v150 = ((l.v149 as i64).wrapping_neg());
            l.v151 = (memcmp(&[0_i64, (l.v144.wrapping_add(8_i64)), (l.v148 as i64)]) as i32);
            return Some(if ((l.v151 as i64) != 0_i64) { 373 } else { 374 });
        }
        373 => {
            l.v150 = (l.v151 as i64);
            return Some(374);
        }
        374 => {
            l.v152 = (((if (l.v150 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v150 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v146 = (l.v146 as i64).wrapping_add(1_i64) as i64;
            l.v145 = (l.v145 as i64).wrapping_sub(24_i64);
            l.v144 = l.v147;
            return Some(if ((l.v152 as i64) == 1_i64) { 367 } else { 375 });
        }
        375 => {
            return Some(if ((l.v152 as i64) != 0_i64) { 376 } else { 382 });
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(if (l.v712 != 0_i64) { 378 } else { 380 });
        }
        378 => {
            l.v712 = (l.v712 as i64).wrapping_sub(1_i64) as i64;
            l.v142 = (l.v670.wrapping_add(((8_i64.wrapping_mul(l.v146)).wrapping_add(632_i64))));
            return Some(365);
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v143 = (((0.0_f64).to_bits() as i64) as f64);
            l.v55 = l.a1;
            l.v52 = l.v601;
            return Some(392);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(384);
        }
        383 => {
            return Some(365);
        }
        384 => {
            l.v153 = (32_i64.wrapping_mul(l.v146));
            l.v143 = (((0.0_f64).to_bits() as i64) as f64);
            l.v55 = l.a1;
            l.v52 = l.v601;
            l.v142 = l.v644;
            return Some(if ((l.v670.wrapping_add(l.v153)) == 2_i64) { 385 } else { 393 });
        }
        385 => {
            l.v154 = (l.v153.wrapping_add(l.v670));
            l.v155 = (l.v153.wrapping_add((l.v670.wrapping_add(8_i64))));
            return Some(if (l.v155 == 2_i64) { 386 } else { 387 });
        }
        386 => {
            l.v143 = ((l.v154.wrapping_add(16_i64)) as f64);
            return Some(391);
        }
        387 => {
            return Some(if (l.v155 == 1_i64) { 388 } else { 389 });
        }
        388 => {
            l.v143 = ((l.v154.wrapping_add(16_i64)) as f64);
            return Some(390);
        }
        389 => {
            l.v156 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v154.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v143 = (((_mm_unpackhi_pd(&[(l.v156 as i64), (l.v156 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v156 as i64).wrapping_add(0_i64)))) as f64);
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v142 = l.v644;
            return Some(393);
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.v157 = ((l.v52.wrapping_add(191_i64)) as f64);
            return Some(if ((l.v157 as i64) == ((0.0_f64).to_bits() as i64)) { 395 } else { 396 });
        }
        395 => {
            l.v157 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(396);
        }
        396 => {
            l.v158 = l.v637;
            return Some(if ((l.v52.wrapping_add(1520_i64)) == 0_i64) { 397 } else { 398 });
        }
        397 => {
            l.v157 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(398);
        }
        398 => {
            let _ = (((l.v159 as i64).wrapping_add(1_i64)), ((l.v732 as i64).wrapping_add(1_i64)));
            let _ = (((l.v159 as i64).wrapping_add(0_i64)), (((l.v732 as i64).wrapping_add(0_i64)).wrapping_add(((l.v143 as i64).wrapping_add((l.v157 as i64))))));
            l.v733 = ((l.v159 as i64) as i128);
            return Some(if (((l.v602 as i64) | (if (l.v142 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 399 } else { 402 });
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part10(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v169 = ((l.x as i64) as i32);
            return Some(437);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v671 = (l.v665.wrapping_add(232_i64));
            return Some(403);
        }
        403 => {
            return Some(if (2_i64 != 0_i64) { 404 } else { 427 });
        }
        404 => {
            l.v160 = (l.v142.wrapping_add(360_i64));
            l.v645 = l.v142;
            l.v713 = (l.v142.wrapping_add(626_i64));
            l.v161 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v713))));
            l.v162 = -1_i64;
            return Some(405);
        }
        405 => {
            return Some(if (2_i64 != 0_i64) { 406 } else { 418 });
        }
        406 => {
            return Some(if (l.v161 == 0_i64) { 407 } else { 409 });
        }
        407 => {
            l.v162 = l.v713;
            return Some(420);
        }
        408 => {
            return Some(409);
        }
        409 => {
            l.v163 = (l.v160.wrapping_add(24_i64));
            l.v164 = ((l.v160.wrapping_add(16_i64)) as u64);
            l.v165 = (((l.v164 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v164 as i64) >= 10_i64) { 410 } else { 411 });
        }
        410 => {
            l.v164 = (10_i64 as u64);
            return Some(411);
        }
        411 => {
            l.v166 = ((l.v165 as i64).wrapping_neg());
            l.v167 = (memcmp(&[0_i64, (l.v160.wrapping_add(8_i64)), (l.v164 as i64)]) as i32);
            return Some(if ((l.v167 as i64) != 0_i64) { 412 } else { 413 });
        }
        412 => {
            l.v166 = (l.v167 as i64);
            return Some(413);
        }
        413 => {
            l.v168 = (((if (l.v166 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v166 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v162 = (l.v162 as i64).wrapping_add(1_i64) as i64;
            l.v161 = (l.v161 as i64).wrapping_sub(24_i64);
            l.v160 = l.v163;
            return Some(if ((l.v168 as i64) == 1_i64) { 414 } else { 416 });
        }
        414 => {
            return Some(405);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(418);
        }
        417 => {
            return Some(405);
        }
        418 => {
            return Some(if ((l.v168 as i64) != 0_i64) { 419 } else { 425 });
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v169 = ((l.x as i64) as i32);
            return Some(if (l.v671 != 0_i64) { 421 } else { 423 });
        }
        421 => {
            l.v671 = (l.v671 as i64).wrapping_sub(1_i64) as i64;
            l.v142 = (l.v645.wrapping_add(((8_i64.wrapping_mul(l.v162)).wrapping_add(632_i64))));
            return Some(403);
        }
        422 => {
            return Some(423);
        }
        423 => {
            l.v55 = l.a1;
            l.v158 = l.v637;
            l.v52 = l.v601;
            return Some(437);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(427);
        }
        426 => {
            return Some(403);
        }
        427 => {
            l.v170 = (32_i64.wrapping_mul(l.v162));
            return Some(if ((l.v645.wrapping_add(l.v170)) != 2_i64) { 428 } else { 430 });
        }
        428 => {
            l.v55 = l.a1;
            l.v158 = l.v637;
            l.v52 = l.v601;
            return Some(400);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v171 = (l.v170.wrapping_add(l.v645));
            l.v172 = (l.v170.wrapping_add((l.v645.wrapping_add(8_i64))));
            l.v55 = l.a1;
            l.v52 = l.v601;
            return Some(if (l.v172 == 2_i64) { 431 } else { 433 });
        }
        431 => {
            let _ = (((l.v174 as i64).wrapping_add(1_i64)), ((l.v733 as i64).wrapping_add(1_i64)));
            let _ = (((l.v174 as i64).wrapping_add(0_i64)), (((l.v733 as i64).wrapping_add(0_i64)).wrapping_add((l.v171.wrapping_add(16_i64)))));
            l.v733 = ((l.v174 as i64) as i128);
            l.v158 = l.v637;
            return Some(400);
        }
        432 => {
            return Some(433);
        }
        433 => {
            l.v158 = l.v637;
            return Some(if (l.v172 == 1_i64) { 434 } else { 436 });
        }
        434 => {
            let _ = (((l.v173 as i64).wrapping_add(1_i64)), ((l.v733 as i64).wrapping_add(1_i64)));
            let _ = (((l.v173 as i64).wrapping_add(0_i64)), (((l.v733 as i64).wrapping_add(0_i64)).wrapping_add((l.v171.wrapping_add(16_i64)))));
            l.v733 = ((l.v173 as i64) as i128);
            return Some(400);
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v169 = ((l.x as i64) as i32);
            l.v185 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v171.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v186 = (((_mm_unpackhi_pd(&[(l.v185 as i64), (l.v185 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v185 as i64).wrapping_add(0_i64)))) as f64);
            let _ = (((l.v185 as i64).wrapping_add(1_i64)), ((l.v733 as i64).wrapping_add(1_i64)));
            let _ = (((l.v185 as i64).wrapping_add(0_i64)), (((l.v733 as i64).wrapping_add(0_i64)).wrapping_add((l.v186 as i64))));
            l.v733 = ((l.v185 as i64) as i128);
            return Some(437);
        }
        437 => {
            return Some(if ((l.v55.wrapping_add(4080_i64)) <= (l.v618 as i64)) { 438 } else { 439 });
        }
        438 => {
            l.v175 = ((if ((l.v169 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(440);
        }
        439 => {
            l.v175 = (((l.v55.wrapping_add(4072_i64)).wrapping_add((l.v618 as i64))) as u8);
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part11(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a3a9a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v176 = ((l.v158.wrapping_add(4546_i64)) as u8);
            l.v773 = ((l.v158.wrapping_add(498_i64)) as f64);
            l.v769 = ((l.v773 as i64) as f64);
            l.v615 = ((l.v176 as i64) as u8);
            return Some(if (((l.v176 as i64) & (l.v175 as i64)) == 0_i64) { 441 } else { 442 });
        }
        441 => {
            l.v769 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(442);
        }
        442 => {
            l.v177 = ((l.v52.wrapping_add(2655_i64)) as i8);
            let _ = sub_a3a9a0(&[l.v763, l.v52, 0_i64, 9_i64, ((1.0_f64).to_bits() as i64)]);
            l.v179 = ((((l.v763.wrapping_add(0_i64)) as u8) as i64) as i8);
            return Some(if ((((l.v763.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 443 } else { 479 });
        }
        443 => {
            let _ = qmemcpy(&[l.v760, l.v763, 0_i64]);
            l.v180 = l.v760;
            l.v181 = (((0.0_f64).to_bits() as i64) as f64);
            l.v182 = ((((l.v763.wrapping_add(0_i64)) as u8) as i64) as i32);
            return Some(if ((((l.v763.wrapping_add(0_i64)) as u8) as i64) != 4_i64) { 444 } else { 465 });
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(match (l.v182 as i64) {
                0_i64 => 447, /* unrecovered variant at 0x685c00 */
                1_i64 => 449, /* unrecovered variant at 0x685c00 */
                2_i64 => 451, /* unrecovered variant at 0x685c00 */
                3_i64 => 459, /* unrecovered variant at 0x685c00 */
                4_i64 => 461, /* unrecovered variant at 0x685c00 */
                5_i64 => 462, /* unrecovered variant at 0x685c00 */
                _ => 464, /* unrecovered default arm at 0x685c00 */
            });
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(478);
        }
        448 => {
            return Some(449);
        }
        449 => {
            l.v181 = ((l.v180.wrapping_add(1_i64)) as f64);
            return Some(478);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v184 = (l.v180.wrapping_add(1_i64));
            return Some(if (l.v184 != 0_i64) { 452 } else { 456 });
        }
        452 => {
            return Some(if (l.v184 == 1_i64) { 453 } else { 454 });
        }
        453 => {
            l.v181 = ((l.v180.wrapping_add(2_i64)) as f64);
            return Some(455);
        }
        454 => {
            l.v181 = ((l.v180.wrapping_add(2_i64)) as f64);
            return Some(455);
        }
        455 => {
            return Some(457);
        }
        456 => {
            l.v187 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v180.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v181 = (((_mm_unpackhi_pd(&[(l.v187 as i64), (l.v187 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v187 as i64).wrapping_add(0_i64)))) as f64);
            return Some(457);
        }
        457 => {
            return Some(478);
        }
        458 => {
            return Some(459);
        }
        459 => {
            let _ = sub_a05bb0(&[(l.v180.wrapping_add(2_i64)), (l.v180.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]);
            return Some(478);
        }
        460 => {
            return Some(461);
        }
        461 => {
            let _ = BUG(&[]);
            return Some(462);
        }
        462 => {
            return Some(476);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(if true { 467 } else { 474 });
        }
        467 => {
            l.v183 = (l.v180.wrapping_add(3_i64));
            return Some(if (l.v183 != 1_i64) { 468 } else { 470 });
        }
        468 => {
            return Some(474);
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.v180 = (l.v180.wrapping_add(2_i64));
            l.v182 = (l.v180 as i32);
            return Some(if ((l.v182 as i64) != 4_i64) { 471 } else { 473 });
        }
        471 => {
            return Some(445);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(466);
        }
        474 => {
            return Some(if (l.v183 != 0_i64) { 475 } else { 477 });
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v181 = (0_i64 as f64);
            return Some(477);
        }
        477 => {
            return Some(478);
        }
        478 => {
            l.v646 = ((l.v181 as i64) as f64);
            let _ = sub_5946b0(&[l.v763]);
            l.v178 = ((l.v646 as i64) as f64);
            return Some(479);
        }
        479 => {
            l.v750 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = (l.v188, ((1.0_f64).to_bits() as i64));
            let _ = (l.v189, ((1.0_f64).to_bits() as i64));
            return Some(if ((l.v178 as i64) != ((0.0_f64).to_bits() as i64)) { 480 } else { 481 });
        }
        _ => None,
    }
}

// split-helper 13/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part12(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = (l.v189, (l.v178 as i64));
            return Some(481);
        }
        481 => {
            return Some(if ((l.v179 as i64) != -1_i64) { 482 } else { 483 });
        }
        482 => {
            l.v188 = l.v189;
            return Some(483);
        }
        483 => {
            l.v672 = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.v769 as i64))) as f64);
            l.v745 = (l.v188 as f64);
            return Some(if ((l.v685 as i64) != 0_i64) { 484 } else { 485 });
        }
        484 => {
            l.v750 = (((((1.0_f64).to_bits() as i64).wrapping_sub((((1.0_f64).to_bits() as i64).wrapping_sub((l.v769 as i64))))).wrapping_mul(((1.2_f64).to_bits() as i64))) as f64);
            return Some(485);
        }
        485 => {
            return Some(if ((l.v602 as i64) == 0_i64) { 486 } else { 509 });
        }
        486 => {
            l.v193 = ((l.v52.wrapping_add(123_i64)) as i128);
            return Some(if (((l.v193 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 487 } else { 491 });
        }
        487 => {
            l.v193 = (0_i64 as i128);
            l.v194 = ((l.v716.wrapping_add(16_i64)) as i32);
            return Some(if ((l.v52.wrapping_add(976_i64)) != 0_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(493);
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(499);
        }
        491 => {
            l.v194 = ((l.v716.wrapping_add(16_i64)) as i32);
            return Some(if ((l.v52.wrapping_add(976_i64)) != 0_i64) { 492 } else { 498 });
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(if ((l.v194 as i64) != 1_i64) { 494 } else { 496 });
        }
        494 => {
            return Some(501);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(504);
        }
        497 => {
            return Some(498);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v193 = (0_i64 as i128);
            return Some(if ((l.v194 as i64) != 1_i64) { 500 } else { 503 });
        }
        500 => {
            return Some(501);
        }
        501 => {
            l.v190 = ((l.v193 as i64) as i128);
            return Some(514);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v190 = ((l.v716.wrapping_add(24_i64)) as i128);
            return Some(if (((l.v190 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 505 } else { 507 });
        }
        505 => {
            return Some(514);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(501);
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v190 = (0_i64 as i128);
            return Some(if ((l.v52.wrapping_add(244_i64)) == 1_i64) { 510 } else { 513 });
        }
        510 => {
            l.v191 = ((l.v52.wrapping_add(123_i64)) as i128);
            return Some(if (((l.v191 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 511 } else { 512 });
        }
        511 => {
            l.v192 = (_mm_cmpunord_sd(&[(l.v191 as i64), (l.v191 as i64)]) as i128);
            l.v190 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v192 as i64), (l.v191 as i64)]), _mm_and_pd(&[0_i64, (l.v192 as i64)])]) as i128);
            return Some(512);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(514);
        }
        514 => {
            l.v717 = (((0.0_f64).to_bits() as i64) as f64);
            l.v748 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v177 as i64) == 0_i64) { 515 } else { 516 });
        }
        515 => {
            l.v748 = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.v769 as i64))) as f64);
            return Some(516);
        }
        516 => {
            l.v195 = ((l.v52.wrapping_add(103_i64)) as f64);
            l.v196 = l.v637;
            return Some(if ((l.v195 as i64) == ((0.0_f64).to_bits() as i64)) { 517 } else { 518 });
        }
        517 => {
            l.v195 = (((0.3_f64).to_bits() as i64) as f64);
            return Some(518);
        }
        518 => {
            return Some(if ((l.v52.wrapping_add(816_i64)) == 0_i64) { 519 } else { 520 });
        }
        519 => {
            l.v195 = (((0.3_f64).to_bits() as i64) as f64);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part13(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            l.v197 = ((l.v52.wrapping_add(173_i64)) as f64);
            return Some(if ((l.v197 as i64) == ((0.0_f64).to_bits() as i64)) { 521 } else { 551 });
        }
        521 => {
            l.v197 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v52.wrapping_add(1376_i64)) != 0_i64) { 522 } else { 524 });
        }
        522 => {
            return Some(555);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v197 = (((1.0_f64).to_bits() as i64) as f64);
            l.v753 = ((l.v52.wrapping_add(121_i64)) as f64);
            return Some(if ((l.v753 as i64) != ((0.0_f64).to_bits() as i64)) { 526 } else { 528 });
        }
        526 => {
            return Some(559);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            l.v753 = (((1.0_f64).to_bits() as i64) as f64);
            l.v817 = ((l.v195 as i64) as f64);
            return Some(if ((l.v52.wrapping_add(960_i64)) != 0_i64) { 530 } else { 532 });
        }
        530 => {
            return Some(563);
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(533);
        }
        533 => {
            l.v753 = (((1.0_f64).to_bits() as i64) as f64);
            l.v714 = ((l.v52.wrapping_add(151_i64)) as f64);
            return Some(if ((l.v714 as i64) != ((0.0_f64).to_bits() as i64)) { 534 } else { 536 });
        }
        534 => {
            return Some(567);
        }
        535 => {
            return Some(536);
        }
        536 => {
            return Some(537);
        }
        537 => {
            l.v714 = (((1.0_f64).to_bits() as i64) as f64);
            l.v774 = ((l.v52.wrapping_add(69_i64)) as f64);
            return Some(if ((l.v52.wrapping_add(1200_i64)) != 0_i64) { 538 } else { 540 });
        }
        538 => {
            return Some(571);
        }
        539 => {
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            l.v714 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v774 as i64) != ((0.0_f64).to_bits() as i64)) { 542 } else { 544 });
        }
        542 => {
            return Some(575);
        }
        543 => {
            return Some(544);
        }
        544 => {
            return Some(545);
        }
        545 => {
            l.v774 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v52.wrapping_add(544_i64)) != 0_i64) { 546 } else { 548 });
        }
        546 => {
            return Some(579);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(549);
        }
        549 => {
            l.v774 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(579);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(if ((l.v52.wrapping_add(1376_i64)) == 0_i64) { 552 } else { 554 });
        }
        552 => {
            return Some(525);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            l.v753 = ((l.v52.wrapping_add(121_i64)) as f64);
            return Some(if ((l.v753 as i64) == ((0.0_f64).to_bits() as i64)) { 556 } else { 558 });
        }
        556 => {
            return Some(529);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v817 = ((l.v195 as i64) as f64);
            return Some(if ((l.v52.wrapping_add(960_i64)) == 0_i64) { 560 } else { 562 });
        }
        _ => None,
    }
}

// split-helper 15/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part14(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let cos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sin = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(533);
        }
        561 => {
            return Some(562);
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v714 = ((l.v52.wrapping_add(151_i64)) as f64);
            return Some(if ((l.v714 as i64) == ((0.0_f64).to_bits() as i64)) { 564 } else { 566 });
        }
        564 => {
            return Some(537);
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(567);
        }
        567 => {
            l.v774 = ((l.v52.wrapping_add(69_i64)) as f64);
            return Some(if ((l.v52.wrapping_add(1200_i64)) == 0_i64) { 568 } else { 570 });
        }
        568 => {
            return Some(541);
        }
        569 => {
            return Some(570);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(if ((l.v774 as i64) == ((0.0_f64).to_bits() as i64)) { 572 } else { 574 });
        }
        572 => {
            return Some(545);
        }
        573 => {
            return Some(574);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(if ((l.v52.wrapping_add(544_i64)) == 0_i64) { 576 } else { 578 });
        }
        576 => {
            return Some(549);
        }
        577 => {
            return Some(578);
        }
        578 => {
            return Some(579);
        }
        579 => {
            l.v782 = (((l.v689 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v198 = ((l.v52.wrapping_add(125_i64)) as f64);
            return Some(if ((l.v198 as i64) == ((0.0_f64).to_bits() as i64)) { 580 } else { 581 });
        }
        580 => {
            l.v198 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(581);
        }
        581 => {
            l.v816 = ((l.v197 as i64) as f64);
            l.v821 = ((l.v190 as i64) as i128);
            return Some(if ((l.v52.wrapping_add(992_i64)) == 0_i64) { 582 } else { 583 });
        }
        582 => {
            l.v198 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(583);
        }
        583 => {
            l.v764 = ((l.v198 as i64) as f64);
            l.v781 = (((1.0_f64).to_bits() as i64) as f64);
            l.v766 = ((l.v637.wrapping_add(535_i64)) as f64);
            l.v805 = ((l.v637.wrapping_add(540_i64)) as f64);
            l.v715 = (((l.v714 as i64).wrapping_mul((l.v637.wrapping_add(538_i64)))) as f64);
            l.v199 = ((l.v637.wrapping_add(541_i64)) as f64);
            l.v804 = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.v782 as i64))) as f64);
            l.v815 = (((l.v199 as i64).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub((l.v782 as i64))))) as f64);
            l.v802 = ((l.v637.wrapping_add(497_i64)) as i128);
            l.v604 = ((l.v637.wrapping_add(529_i64)) as f64);
            l.v647 = (sin(&[(l.v604 as i64)]) as f64);
            l.v818 = (cos(&[((l.v604 as i64).wrapping_add((l.v604 as i64)))]) as f64);
            l.v605 = ((l.v637.wrapping_add(530_i64)) as f64);
            l.v751 = (sin(&[(l.v605 as i64)]) as f64);
            l.v707 = (cos(&[((l.v605 as i64).wrapping_add((l.v605 as i64)))]) as f64);
            l.v200 = ((l.v672 as i64) as i128);
            return Some(if (((l.v680 as i64) & 1_i64) == 0_i64) { 584 } else { 585 });
        }
        584 => {
            l.v200 = (0_i64 as i128);
            return Some(585);
        }
        585 => {
            l.v201 = ((l.v52.wrapping_add(159_i64)) as f64);
            l.v202 = ((l.v690 as i64) as f64);
            l.v203 = ((l.x as i64) as i32);
            return Some(if ((l.v201 as i64) == ((0.0_f64).to_bits() as i64)) { 586 } else { 587 });
        }
        586 => {
            l.v201 = (((0.5_f64).to_bits() as i64) as f64);
            return Some(587);
        }
        587 => {
            l.v806 = ((l.v201 as i64) as f64);
            l.v808 = ((l.v200 as i64) as i128);
            l.v204 = ((l.v751 as i64) as f64);
            return Some(if ((l.v52.wrapping_add(1264_i64)) == 0_i64) { 588 } else { 589 });
        }
        588 => {
            l.v806 = (((0.5_f64).to_bits() as i64) as f64);
            return Some(589);
        }
        589 => {
            l.v205 = ((l.v52.wrapping_add(302_i64)) as f64);
            return Some(if ((l.v205 as i64) != ((0.0_f64).to_bits() as i64)) { 590 } else { 591 });
        }
        590 => {
            l.v717 = (({ let _d = (l.v205 as i64); if _d == 0 { 0_i64 } else { ((l.v802 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as f64);
            return Some(591);
        }
        591 => {
            return Some(if ((l.v55.wrapping_add(3936_i64)) <= (l.v618 as i64)) { 592 } else { 595 });
        }
        592 => {
            l.v206 = ((l.v647 as i64) as f64);
            return Some(if ((l.x as i64) != 0_i64) { 593 } else { 594 });
        }
        593 => {
            l.v717 = (0_i64 as f64);
            return Some(594);
        }
        594 => {
            return Some(596);
        }
        595 => {
            l.v203 = ((l.x as i64) as i32);
            l.v717 = (((l.v717 as i64).wrapping_mul(((l.v55.wrapping_add(3928_i64)).wrapping_add((4_i64.wrapping_mul((l.v618 as i64))))))) as f64);
            l.v206 = ((l.v647 as i64) as f64);
            return Some(596);
        }
        596 => {
            l.v207 = (((0.0_f64).to_bits() as i64) as f64);
            l.v735 = ((l.v637.wrapping_add(495_i64)) as f64);
            return Some(if ((l.v735 as i64) <= ((0.0_f64).to_bits() as i64)) { 597 } else { 614 });
        }
        597 => {
            l.v209 = ((if ((l.v685 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v685 as i64) != 0_i64) { 598 } else { 600 });
        }
        598 => {
            return Some(728);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part15(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            l.v207 = (((l.v207 as i64).wrapping_mul(((0.3_f64).to_bits() as i64))) as f64);
            l.v210 = l.a2;
            l.v211 = (((l.v206 as i64).wrapping_mul(((0.075_f64).to_bits() as i64))) as f64);
            l.v648 = ((l.v211 as i64) as f64);
            return Some(if (!((l.v209 as i64) != 0_i64)) { 602 } else { 604 });
        }
        602 => {
            return Some(732);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(605);
        }
        605 => {
            l.v212 = ((((-2.0_f64).to_bits() as i64).wrapping_mul((l.v211 as i64))) as f64);
            l.v213 = ((l.v618 as i64) as u64);
            l.v214 = (((l.v204 as i64).wrapping_mul(((-0.075_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v729 as i64) != 0_i64) { 606 } else { 608 });
        }
        606 => {
            return Some(738);
        }
        607 => {
            return Some(608);
        }
        608 => {
            return Some(609);
        }
        609 => {
            l.v215 = (fabs(&[(((6.0_f64).to_bits() as i64).wrapping_mul((l.v648 as i64)))]) as f64);
            l.v216 = ((l.v210.wrapping_add(504_i64)) as i32);
            l.v217 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v216 as i64) == 0_i64) { 610 } else { 612 });
        }
        610 => {
            return Some(742);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(740);
        }
        613 => {
            return Some(614);
        }
        614 => {
            l.v606 = ((l.v52.wrapping_add(29_i64)) as f64);
            l.v771 = (0_i64 as i128);
            return Some(if ((l.v606 as i64) == ((0.0_f64).to_bits() as i64)) { 615 } else { 627 });
        }
        615 => {
            l.v606 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v52.wrapping_add(224_i64)) != 0_i64) { 616 } else { 618 });
        }
        616 => {
            return Some(631);
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v606 = (((1.0_f64).to_bits() as i64) as f64);
            l.v208 = ((l.v690 as i64).wrapping_add(56_i64));
            return Some(if (l.v208 != 0_i64) { 620 } else { 622 });
        }
        620 => {
            return Some(635);
        }
        621 => {
            return Some(622);
        }
        622 => {
            return Some(623);
        }
        623 => {
            return Some(if (((l.v771 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 624 } else { 626 });
        }
        624 => {
            return Some(625);
        }
        625 => {
            l.v771 = (0_i64 as i128);
            return Some(626);
        }
        626 => {
            return Some(671);
        }
        627 => {
            return Some(if ((l.v52.wrapping_add(224_i64)) == 0_i64) { 628 } else { 630 });
        }
        628 => {
            return Some(619);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(631);
        }
        631 => {
            l.v208 = ((l.v690 as i64).wrapping_add(56_i64));
            return Some(if (l.v208 == 0_i64) { 632 } else { 634 });
        }
        632 => {
            return Some(623);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(635);
        }
        635 => {
            l.v757 = ((l.v690 as i64).wrapping_add(64_i64));
            return Some(636);
        }
        636 => {
            return Some(if (2_i64 != 0_i64) { 637 } else { 667 });
        }
        637 => {
            l.v219 = (l.v208.wrapping_add(360_i64));
            l.v698 = l.v208;
            let _ = ((l.v780 as i64), (l.v208.wrapping_add(626_i64)));
            l.v220 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v780 as i64) as u32) as i64)))));
            l.v221 = -1_i64;
            return Some(638);
        }
        638 => {
            return Some(if (l.v220 == 0_i64) { 639 } else { 641 });
        }
        639 => {
            l.v221 = (l.v780 as i64);
            return Some(662);
        }
        _ => None,
    }
}

// split-helper 17/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part16(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            l.v222 = (l.v219.wrapping_add(24_i64));
            l.v223 = ((l.v219.wrapping_add(16_i64)) as u64);
            l.v224 = (((l.v223 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v223 as i64) >= 5_i64) { 642 } else { 643 });
        }
        642 => {
            l.v223 = (5_i64 as u64);
            return Some(643);
        }
        643 => {
            l.v225 = ((l.v224 as i64).wrapping_neg());
            l.v226 = (memcmp(&[0_i64, (l.v219.wrapping_add(8_i64)), (l.v223 as i64)]) as i32);
            return Some(if ((l.v226 as i64) != 0_i64) { 644 } else { 645 });
        }
        644 => {
            l.v225 = (l.v226 as i64);
            return Some(645);
        }
        645 => {
            l.v227 = (((if (l.v225 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v225 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v221 = (l.v221 as i64).wrapping_add(1_i64) as i64;
            l.v220 = (l.v220 as i64).wrapping_sub(24_i64);
            l.v219 = l.v222;
            return Some(if ((l.v227 as i64) == 1_i64) { 638 } else { 646 });
        }
        646 => {
            return Some(if ((l.v227 as i64) == 0_i64) { 647 } else { 661 });
        }
        647 => {
            l.v228 = (32_i64.wrapping_mul(l.v221));
            l.v55 = l.a1;
            l.v196 = l.v637;
            l.v52 = l.v601;
            l.v202 = ((l.v690 as i64) as f64);
            return Some(if ((l.v698.wrapping_add(l.v228)) != 2_i64) { 648 } else { 650 });
        }
        648 => {
            return Some(623);
        }
        649 => {
            return Some(650);
        }
        650 => {
            l.v229 = (l.v228.wrapping_add(l.v698));
            l.v230 = (l.v228.wrapping_add((l.v698.wrapping_add(8_i64))));
            return Some(if (l.v230 == 2_i64) { 651 } else { 652 });
        }
        651 => {
            l.v231 = ((l.v229.wrapping_add(16_i64)) as i128);
            return Some(656);
        }
        652 => {
            return Some(if (l.v230 != 1_i64) { 653 } else { 655 });
        }
        653 => {
            l.v300 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v229.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v301 = (_mm_unpackhi_pd(&[(l.v300 as i64), (l.v300 as i64)]) as i128);
            let _ = (((l.v301 as i64).wrapping_add(0_i64)), (((l.v301 as i64).wrapping_add(0_i64)).wrapping_add(((l.v300 as i64).wrapping_add(0_i64)))));
            l.v771 = ((l.v301 as i64) as i128);
            return Some(623);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v231 = (0_i64 as i128);
            let _ = (((l.v231 as i64).wrapping_add(0_i64)), (l.v229.wrapping_add(16_i64)));
            return Some(656);
        }
        656 => {
            l.v771 = ((l.v231 as i64) as i128);
            return Some(if (((l.v231 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 657 } else { 659 });
        }
        657 => {
            return Some(625);
        }
        658 => {
            return Some(659);
        }
        659 => {
            return Some(672);
        }
        660 => {
            return Some(661);
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v196 = l.v637;
            l.v202 = ((l.v690 as i64) as f64);
            return Some(if (l.v757 != 0_i64) { 663 } else { 665 });
        }
        663 => {
            l.v757 = (l.v757 as i64).wrapping_sub(1_i64) as i64;
            l.v208 = (l.v698.wrapping_add(((8_i64.wrapping_mul(l.v221)).wrapping_add(632_i64))));
            return Some(636);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(667);
        }
        666 => {
            return Some(636);
        }
        667 => {
            l.v55 = l.a1;
            l.v52 = l.v601;
            return Some(if (((l.v771 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 668 } else { 670 });
        }
        668 => {
            return Some(625);
        }
        669 => {
            return Some(670);
        }
        670 => {
            return Some(671);
        }
        671 => {
            return Some(672);
        }
        672 => {
            l.v302 = ((l.v202 as i64).wrapping_add(352_i64));
            l.v303 = (l.v302.wrapping_add(32_i64));
            l.v304 = (0_i64 as f64);
            return Some(if (l.v303 != 0_i64) { 673 } else { 688 });
        }
        673 => {
            l.v699 = (l.v196.wrapping_add(107_i64));
            l.v305 = ((l.v196.wrapping_add(108_i64)) as u64);
            l.v306 = (l.v302.wrapping_add(24_i64));
            l.v307 = (136_i64.wrapping_mul(l.v303));
            l.v308 = (0_i64 as u64);
            return Some(674);
        }
        674 => {
            return Some(if true { 675 } else { 684 });
        }
        675 => {
            return Some(if ((l.v306.wrapping_add(56_i64)) == 6_i64) { 676 } else { 680 });
        }
        676 => {
            l.v309 = (bcmp(&[(l.v306.wrapping_add(48_i64)), 0_i64, 6_i64]) as i32);
            l.v304 = (0_i64 as f64);
            return Some(if ((l.v309 as i64) == 0_i64) { 677 } else { 679 });
        }
        677 => {
            return Some(684);
        }
        678 => {
            return Some(679);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part17(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a40160 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v306 = (l.v306 as i64).wrapping_add(136_i64);
            l.v308 = (l.v308 as i64).wrapping_add(1_i64) as u64;
            l.v307 = (l.v307 as i64).wrapping_sub(136_i64);
            return Some(if (l.v307 == 0_i64) { 681 } else { 683 });
        }
        681 => {
            return Some(687);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(674);
        }
        684 => {
            l.v310 = (l.v306.wrapping_add(96_i64));
            l.v311 = (l.v699.wrapping_add((8_i64.wrapping_mul((l.v308 as i64)))));
            return Some(if ((l.v308 as i64) >= (l.v305 as i64)) { 685 } else { 686 });
        }
        685 => {
            l.v311 = l.v310;
            return Some(686);
        }
        686 => {
            l.v304 = (l.v311 as f64);
            return Some(687);
        }
        687 => {
            l.v55 = l.a1;
            l.v196 = l.v637;
            l.v52 = l.v601;
            return Some(688);
        }
        688 => {
            l.v608 = (((l.v606 as i64).wrapping_mul(((l.v771 as i64).wrapping_add(0_i64)))) as f64);
            return Some(if ((l.v304 as i64) == ((0.0_f64).to_bits() as i64)) { 689 } else { 690 });
        }
        689 => {
            l.v304 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(690);
        }
        690 => {
            l.v609 = (((l.v608 as i64).wrapping_mul((l.v304 as i64))) as f64);
            l.v312 = (l.v196.wrapping_add(104_i64));
            l.v313 = (l.v196.wrapping_add(105_i64));
            l.v314 = (l.v313 & 1152921504606846968_i64);
            l.v315 = 0_i64;
            return Some(691);
        }
        691 => {
            return Some(if (l.v314 != l.v315) { 692 } else { 699 });
        }
        692 => {
            return Some(if (((l.v312.wrapping_add((8_i64.wrapping_mul(l.v315)))) != 2_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v315)).wrapping_add(8_i64)))) != 2_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v315)).wrapping_add(16_i64)))) != 2_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v315)).wrapping_add(24_i64)))) != 2_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v315)).wrapping_add(32_i64)))) != 2_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v315)).wrapping_add(40_i64)))) != 2_i64) && ((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v315)).wrapping_add(48_i64)))) != 2_i64))))))) { 693 } else { 697 });
        }
        693 => {
            l.v209 = ((if ((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v315)).wrapping_add(56_i64)))) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v315 = (l.v315 as i64).wrapping_add(8_i64);
            return Some(if (!((l.v209 as i64) != 0_i64)) { 694 } else { 696 });
        }
        694 => {
            return Some(691);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(701);
        }
        698 => {
            return Some(691);
        }
        699 => {
            l.v316 = (((8_i64.wrapping_mul(l.v313)) & 56_i64) as i32);
            return Some(if (((l.v316 as i64) != 0_i64) && (((l.v312.wrapping_add((8_i64.wrapping_mul(l.v314)))) == 2_i64) || (((l.v316 as i64) != 8_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v314)).wrapping_add(8_i64)))) == 2_i64) || (((l.v316 as i64) != 16_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v314)).wrapping_add(16_i64)))) == 2_i64) || (((l.v316 as i64) != 24_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v314)).wrapping_add(24_i64)))) == 2_i64) || (((l.v316 as i64) != 32_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v314)).wrapping_add(32_i64)))) == 2_i64) || (((l.v316 as i64) != 40_i64) && (((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v314)).wrapping_add(40_i64)))) == 2_i64) || (((l.v316 as i64) != 48_i64) && (((l.v316 as i64) != 56_i64) || ((l.v312.wrapping_add(((8_i64.wrapping_mul(l.v314)).wrapping_add(48_i64)))) == 2_i64))))))))))))))) { 700 } else { 702 });
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.v609 = (((l.v609 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            return Some(702);
        }
        702 => {
            l.v317 = ((l.v690 as i64).wrapping_add(360_i64));
            return Some(if ((l.v196.wrapping_add(4597_i64)) != 0_i64) { 703 } else { 707 });
        }
        703 => {
            return Some(if ((l.v317.wrapping_add(624_i64)) != 0_i64) { 704 } else { 705 });
        }
        704 => {
            l.v318 = (((l.v609 as i64).wrapping_mul((l.v317.wrapping_add(640_i64)))) as f64);
            return Some(706);
        }
        705 => {
            l.v318 = (0_i64 as f64);
            return Some(706);
        }
        706 => {
            l.v609 = ((l.v318 as i64) as f64);
            return Some(707);
        }
        707 => {
            let _ = sub_a40160(&[l.v760, l.v317, 0_i64, 9_i64]);
            l.v319 = ((l.v760.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v760.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 708 } else { 719 });
        }
        708 => {
            return Some(if ((((l.v760.wrapping_add(0_i64)) as u8) as i64) == 2_i64) { 709 } else { 716 });
        }
        709 => {
            return Some(if ((l.v760.wrapping_add(1_i64)) != 0_i64) { 710 } else { 714 });
        }
        710 => {
            return Some(if ((l.v760.wrapping_add(1_i64)) == 1_i64) { 711 } else { 712 });
        }
        711 => {
            l.v320 = ((((l.v760.wrapping_add(2_i64)) as i32) as i64) as f64);
            return Some(713);
        }
        712 => {
            l.v320 = ((l.v760.wrapping_add(2_i64)) as f64);
            return Some(713);
        }
        713 => {
            l.v690 = ((l.v320 as i64) as f64);
            return Some(715);
        }
        714 => {
            l.v321 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v760.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v690 = (((_mm_unpackhi_pd(&[(l.v321 as i64), (l.v321 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v321 as i64).wrapping_add(0_i64)))) as f64);
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            let _ = sub_f40b00(&[l.v760]);
            return Some(if ((l.v319 as i64) == 2_i64) { 717 } else { 718 });
        }
        717 => {
            l.v609 = (((l.v609 as i64).wrapping_mul((l.v690 as i64))) as f64);
            return Some(718);
        }
        718 => {
            return Some(719);
        }
        719 => {
            l.v204 = ((l.v751 as i64) as f64);
            l.v203 = ((l.x as i64) as i32);
            let _ = (((l.v322 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(({ let _d = (l.v609 as i64); if _d == 0 { 0_i64 } else { (l.v735 as i64).wrapping_div(_d) } }))));
            l.v323 = ((_mm_cmplt_sd(&[0_i64, (l.v322 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v324 as i64), (((l.v323 as i64) & (((0.5_f64).to_bits() as i64).wrapping_sub((((l.v322 as i64).wrapping_add(0_i64)).wrapping_add(((-0.5_f64).to_bits() as i64)))))) | ((!(l.v323 as i64)) & ((l.v322 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v55.wrapping_add(3912_i64)) <= (l.v618 as i64)) { 720 } else { 723 });
        }
        _ => None,
    }
}

// split-helper 19/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part18(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(if ((l.x as i64) != 0_i64) { 721 } else { 722 });
        }
        721 => {
            l.v324 = (0_i64 as f64);
            return Some(722);
        }
        722 => {
            return Some(724);
        }
        723 => {
            l.v203 = ((l.x as i64) as i32);
            l.v324 = (((l.v324 as i64).wrapping_mul(((l.v55.wrapping_add(3904_i64)).wrapping_add((4_i64.wrapping_mul((l.v618 as i64))))))) as f64);
            return Some(724);
        }
        724 => {
            l.v206 = ((l.v647 as i64) as f64);
            l.v207 = (((l.v324 as i64).wrapping_mul((l.v52.wrapping_add(323_i64)))) as f64);
            l.v209 = ((if ((l.v685 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v685 as i64) == 0_i64) { 725 } else { 727 });
        }
        725 => {
            return Some(601);
        }
        726 => {
            return Some(727);
        }
        727 => {
            return Some(728);
        }
        728 => {
            l.v210 = l.a2;
            l.v211 = (((l.v206 as i64).wrapping_mul(((0.075_f64).to_bits() as i64))) as f64);
            l.v648 = ((l.v211 as i64) as f64);
            return Some(if ((l.v209 as i64) != 0_i64) { 729 } else { 731 });
        }
        729 => {
            return Some(605);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(732);
        }
        732 => {
            l.v212 = (((0.0_f64).to_bits() as i64) as f64);
            l.v213 = ((l.v618 as i64) as u64);
            return Some(if (((l.v680 as i64) & 1_i64) == 0_i64) { 733 } else { 734 });
        }
        733 => {
            l.v212 = ((((-0.5_f64).to_bits() as i64).wrapping_mul((l.v648 as i64))) as f64);
            return Some(734);
        }
        734 => {
            l.v214 = (((l.v204 as i64).wrapping_mul(((-0.075_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v729 as i64) == 0_i64) { 735 } else { 737 });
        }
        735 => {
            return Some(609);
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v215 = ((fabs(&[(((0.5_f64).to_bits() as i64).wrapping_mul((l.v214 as i64)))]).wrapping_mul((l.v750 as i64))) as f64);
            l.v216 = ((l.v210.wrapping_add(504_i64)) as i32);
            l.v217 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v216 as i64) != 0_i64) { 739 } else { 741 });
        }
        739 => {
            return Some(740);
        }
        740 => {
            l.v215 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(741);
        }
        741 => {
            return Some(742);
        }
        742 => {
            return Some(if ((l.v216 as i64) == 2_i64) { 743 } else { 777 });
        }
        743 => {
            return Some(if ((l.v55.wrapping_add(4032_i64)) > (l.v213 as i64)) { 744 } else { 746 });
        }
        744 => {
            return Some(781);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(if ((l.v203 as i64) != 0_i64) { 748 } else { 752 });
        }
        748 => {
            l.v697 = (0_i64 as f64);
            return Some(if ((l.v55.wrapping_add(3984_i64)) <= (l.v213 as i64)) { 749 } else { 751 });
        }
        749 => {
            return Some(785);
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(771);
        }
        752 => {
            l.v697 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v55.wrapping_add(3984_i64)) <= (l.v213 as i64)) { 753 } else { 770 });
        }
        753 => {
            return Some(754);
        }
        754 => {
            l.v218 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v55.wrapping_add(3840_i64)) > (l.v213 as i64)) { 755 } else { 757 });
        }
        755 => {
            return Some(792);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(758);
        }
        758 => {
            return Some(if ((l.v203 as i64) != 0_i64) { 759 } else { 763 });
        }
        759 => {
            l.v736 = (0_i64 as f64);
            return Some(if ((l.v55.wrapping_add(3864_i64)) <= (l.v213 as i64)) { 760 } else { 762 });
        }
        _ => None,
    }
}

// split-helper 20/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part19(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(796);
        }
        761 => {
            return Some(762);
        }
        762 => {
            return Some(767);
        }
        763 => {
            l.v736 = (((1.0_f64).to_bits() as i64) as f64);
            l.v607 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v55.wrapping_add(3864_i64)) <= (l.v213 as i64)) { 764 } else { 766 });
        }
        764 => {
            return Some(801);
        }
        765 => {
            return Some(766);
        }
        766 => {
            return Some(767);
        }
        767 => {
            return Some(768);
        }
        768 => {
            l.v203 = ((l.x as i64) as i32);
            l.v232 = (((l.v55.wrapping_add(3856_i64)).wrapping_add((4_i64.wrapping_mul((l.v213 as i64))))) as f64);
            return Some(800);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            l.v218 = (((l.v55.wrapping_add(3976_i64)).wrapping_add((4_i64.wrapping_mul((l.v213 as i64))))) as f64);
            l.v203 = ((l.x as i64) as i32);
            return Some(if ((l.v55.wrapping_add(3840_i64)) > (l.v213 as i64)) { 773 } else { 775 });
        }
        773 => {
            return Some(792);
        }
        774 => {
            return Some(775);
        }
        775 => {
            return Some(758);
        }
        776 => {
            return Some(777);
        }
        777 => {
            l.v217 = ((l.v212 as i64) as f64);
            return Some(if ((l.v55.wrapping_add(4032_i64)) <= (l.v213 as i64)) { 778 } else { 780 });
        }
        778 => {
            return Some(747);
        }
        779 => {
            return Some(780);
        }
        780 => {
            return Some(781);
        }
        781 => {
            l.v203 = ((l.x as i64) as i32);
            l.v697 = ((((l.v55.wrapping_add(4024_i64)).wrapping_add((4_i64.wrapping_mul((l.v213 as i64))))).wrapping_mul(((0.35_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v55.wrapping_add(3984_i64)) > (l.v213 as i64)) { 782 } else { 784 });
        }
        782 => {
            return Some(772);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(785);
        }
        785 => {
            return Some(if ((l.v203 as i64) == 0_i64) { 786 } else { 788 });
        }
        786 => {
            return Some(754);
        }
        787 => {
            return Some(788);
        }
        788 => {
            l.v218 = (0_i64 as f64);
            return Some(if ((l.v55.wrapping_add(3840_i64)) <= (l.v213 as i64)) { 789 } else { 791 });
        }
        789 => {
            return Some(758);
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(792);
        }
        792 => {
            l.v203 = ((l.x as i64) as i32);
            l.v736 = (((l.v55.wrapping_add(3832_i64)).wrapping_add((4_i64.wrapping_mul((l.v213 as i64))))) as f64);
            return Some(if ((l.v55.wrapping_add(3864_i64)) > (l.v213 as i64)) { 793 } else { 795 });
        }
        793 => {
            return Some(768);
        }
        794 => {
            return Some(795);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(if ((l.v203 as i64) != 0_i64) { 797 } else { 798 });
        }
        797 => {
            l.v232 = (0_i64 as f64);
            return Some(799);
        }
        798 => {
            l.v232 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(799);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part20(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_c62960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v607 = ((l.v232 as i64) as f64);
            return Some(801);
        }
        801 => {
            return Some(if ((l.v55.wrapping_add(3888_i64)) <= (l.v213 as i64)) { 802 } else { 806 });
        }
        802 => {
            return Some(if ((l.v203 as i64) != 0_i64) { 803 } else { 804 });
        }
        803 => {
            l.v233 = (0_i64 as f64);
            return Some(805);
        }
        804 => {
            l.v233 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(805);
        }
        805 => {
            return Some(807);
        }
        806 => {
            l.v233 = (((l.v55.wrapping_add(3880_i64)).wrapping_add((4_i64.wrapping_mul((l.v213 as i64))))) as f64);
            return Some(807);
        }
        807 => {
            l.v234 = ((l.v55.wrapping_add(6482_i64)) as i8);
            l.v235 = ((l.v55.wrapping_add(6503_i64)) as i8);
            l.v209 = ((if (l.a5 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v619 = ((l.v207 as i64) as f64);
            l.v752 = ((l.v214 as i64) as f64);
            let _ = (((l.v771 as i64).wrapping_add(0_i64)), (l.v233 as i64));
            l.v780 = ((l.v218 as i64) as f64);
            l.v758 = ((l.v235 as i64) as i8);
            return Some(if (!((l.v209 as i64) != 0_i64)) { 808 } else { 868 });
        }
        808 => {
            l.xa = ((l.v217 as i64) as f64);
            l.v252 = ((l.v637.wrapping_add(434_i64)) as f32);
            l.v253 = (((l.v215 as i64).wrapping_add((l.v637.wrapping_add(435_i64)))) as f32);
            l.v254 = ((l.v637.wrapping_add(436_i64)) as f32);
            let _ = sub_c62960(&[l.v55, (l.v210.wrapping_add(480_i64)), (l.v252 as i64), (l.v253 as i64), (l.v254 as i64)]);
            return Some(if ((l.v210.wrapping_add(525_i64)) != 0_i64) { 809 } else { 833 });
        }
        809 => {
            l.v237 = l.v637;
            l.v255 = ((l.v722 as i64) as f64);
            return Some(if ((l.v637.wrapping_add(4552_i64)) != 0_i64) { 810 } else { 811 });
        }
        810 => {
            l.v256 = ((l.v637.wrapping_add(443_i64)) as f64);
            return Some(815);
        }
        811 => {
            return Some(if (l.v637 != 0_i64) { 812 } else { 813 });
        }
        812 => {
            l.v256 = ((l.v637.wrapping_add(1_i64)) as f64);
            return Some(814);
        }
        813 => {
            l.v256 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(814);
        }
        814 => {
            return Some(815);
        }
        815 => {
            l.v257 = ((l.v210.wrapping_add(480_i64)) as u64);
            l.v258 = ((l.v210.wrapping_add(484_i64)) as i32);
            l.v259 = ((l.v210.wrapping_add(488_i64)) as u64);
            l.v260 = (l.v55.wrapping_add(11256_i64));
            l.v261 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v261 as i64) <= (l.v259 as i64)) { 816 } else { 820 });
        }
        816 => {
            return Some(if ((l.v261 as i64) == 0_i64) { 817 } else { 819 });
        }
        817 => {
            return Some(894);
        }
        818 => {
            return Some(819);
        }
        819 => {
            return Some(826);
        }
        820 => {
            return Some(if ((l.v260.wrapping_add((296_i64.wrapping_mul((l.v259 as i64))))) != -1_i64) { 821 } else { 825 });
        }
        821 => {
            l.v14 = ((l.v260.wrapping_add((296_i64.wrapping_mul((l.v259 as i64))))) as u64);
            return Some(if (((l.v14 as i64).wrapping_add(288_i64)) == (l.v259 as i64)) { 822 } else { 824 });
        }
        822 => {
            return Some(844);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(825);
        }
        825 => {
            return Some(826);
        }
        826 => {
            l.v14 = (0_i64 as u64);
            l.v295 = 0_i64;
            return Some(827);
        }
        827 => {
            return Some(if (((l.v260.wrapping_add(l.v295)) == -1_i64) || ((l.v260.wrapping_add((l.v295.wrapping_add(288_i64)))) != (l.v259 as i64))) { 828 } else { 832 });
        }
        828 => {
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as u64;
            l.v295 = (l.v295 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v261 as i64))) == l.v295) { 829 } else { 831 });
        }
        829 => {
            return Some(894);
        }
        830 => {
            return Some(831);
        }
        831 => {
            return Some(827);
        }
        832 => {
            return Some(866);
        }
        833 => {
            l.v209 = ((if ((l.v216 as i64) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v237 = l.v637;
            l.v255 = ((l.v722 as i64) as f64);
            return Some(if ((l.v209 as i64) != 0_i64) { 834 } else { 836 });
        }
        834 => {
            return Some(894);
        }
        835 => {
            return Some(836);
        }
        836 => {
            l.v257 = ((l.v210.wrapping_add(480_i64)) as u64);
            l.v258 = ((l.v210.wrapping_add(484_i64)) as i32);
            l.v256 = (((l.xa as i64).wrapping_add((l.v637.wrapping_add(443_i64)))) as f64);
            l.v259 = ((l.v210.wrapping_add(488_i64)) as u64);
            l.v260 = (l.v55.wrapping_add(11256_i64));
            l.v261 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v261 as i64) <= (l.v259 as i64)) { 837 } else { 841 });
        }
        837 => {
            return Some(if ((l.v261 as i64) == 0_i64) { 838 } else { 840 });
        }
        838 => {
            return Some(894);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part21(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincosf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(859);
        }
        841 => {
            return Some(if ((l.v260.wrapping_add((296_i64.wrapping_mul((l.v259 as i64))))) != -1_i64) { 842 } else { 858 });
        }
        842 => {
            l.v14 = ((l.v260.wrapping_add((296_i64.wrapping_mul((l.v259 as i64))))) as u64);
            return Some(if (((l.v14 as i64).wrapping_add(288_i64)) == (l.v259 as i64)) { 843 } else { 857 });
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(if ((l.v259 as i64) < (l.v261 as i64)) { 845 } else { 855 });
        }
        845 => {
            l.v296 = (296_i64.wrapping_mul((l.v259 as i64)));
            return Some(if ((l.v260.wrapping_add(l.v296)) != -1_i64) { 846 } else { 854 });
        }
        846 => {
            l.v297 = (l.v296.wrapping_add(l.v260));
            return Some(if (((l.v297.wrapping_add(8_i64)) > (l.v257 as i64)) && (((l.v297.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v257 as i64))))) == (l.v258 as i64))) { 847 } else { 853 });
        }
        847 => {
            l.v271 = ((l.v297.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v271 as i64) <= (l.v257 as i64)) { 848 } else { 850 });
        }
        848 => {
            return Some(1027);
        }
        849 => {
            return Some(850);
        }
        850 => {
            l.v298 = (l.v297.wrapping_add(4_i64));
            return Some(if ((l.v298.wrapping_add(((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(416_i64)))) == 1_i64) { 851 } else { 852 });
        }
        851 => {
            let _ = ((l.v299 as i64), (l.v256 as i64));
            let _ = sub_bb7a10(&[((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(l.v298)), ((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add((l.v298.wrapping_add(340_i64)))), (l.v299 as i64), ((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add((l.v298.wrapping_add(348_i64))))]);
            l.v255 = ((l.v722 as i64) as f64);
            return Some(852);
        }
        852 => {
            return Some(853);
        }
        853 => {
            return Some(854);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(894);
        }
        856 => {
            return Some(857);
        }
        857 => {
            return Some(858);
        }
        858 => {
            return Some(859);
        }
        859 => {
            l.v14 = (0_i64 as u64);
            l.v294 = 0_i64;
            return Some(860);
        }
        860 => {
            return Some(if (((l.v260.wrapping_add(l.v294)) == -1_i64) || ((l.v260.wrapping_add((l.v294.wrapping_add(288_i64)))) != (l.v259 as i64))) { 861 } else { 865 });
        }
        861 => {
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as u64;
            l.v294 = (l.v294 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v261 as i64))) == l.v294) { 862 } else { 864 });
        }
        862 => {
            return Some(894);
        }
        863 => {
            return Some(864);
        }
        864 => {
            return Some(860);
        }
        865 => {
            return Some(866);
        }
        866 => {
            l.v259 = ((l.v14 as i64) as u64);
            return Some(844);
        }
        867 => {
            return Some(868);
        }
        868 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 869 } else { 870 });
        }
        869 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(870);
        }
        870 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 871 } else { 873 });
        }
        871 => {
            return Some(1143);
        }
        872 => {
            return Some(873);
        }
        873 => {
            l.v236 = (l.v55.wrapping_add(11256_i64));
            l.v20 = (296_i64.wrapping_mul((l.v17 as i64)));
            l.v237 = l.v637;
            return Some(if ((l.v236.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 874 } else { 876 });
        }
        874 => {
            return Some(1299);
        }
        875 => {
            return Some(876);
        }
        876 => {
            l.v238 = (l.v20.wrapping_add(l.v236));
            l.v239 = ((l.v210.wrapping_add(480_i64)) as u64);
            l.v240 = ((l.v238.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v240 as i64) <= (l.v239 as i64)) { 877 } else { 878 });
        }
        877 => {
            let _ = sub_172658(&[(l.v239 as i64), (l.v240 as i64), 0_i64]);
            return Some(878);
        }
        878 => {
            l.v241 = ((l.a5.wrapping_add(16_i64)) as f32);
            l.v242 = ((l.v238.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v239 as i64)))));
            let _ = ((l.v242.wrapping_add(336_i64)), (l.a5.wrapping_add(12_i64)));
            let _ = ((l.v242.wrapping_add(328_i64)), (l.a5.wrapping_add(4_i64)));
            let _ = ((l.v242.wrapping_add(412_i64)), 1_i64);
            let _ = ((l.v242.wrapping_add(340_i64)), 0_i64);
            l.v243 = (0_i64 as i128);
            let _ = (((l.v243 as i64).wrapping_add(0_i64)), (l.v241 as i64));
            let _ = _mm_storel_ps(&[(l.v242.wrapping_add(344_i64)), (l.v243 as i64)]);
            l.v244 = (l.v242.wrapping_add(404_i64));
            let _ = sincosf(&[((l.v241 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))), (l.v785 as i64), (l.v784 as i64)]);
            l.v245 = ((l.v785 as i64) as i128);
            l.v246 = ((l.v784 as i64) as i128);
            l.v247 = ((l.v784 as i64) as i128);
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), ((l.v784 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))));
            l.v248 = (((l.v785 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))) as f32);
            l.v249 = ((((l.v784 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_mul(((0.0_f64).to_bits() as i64))) as f32);
            l.v250 = ((((0.0_f64).to_bits() as i64).wrapping_mul(((l.v785 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))) as f32);
            return Some(match l.v244 {
                0_i64 => 880, /* unrecovered variant at 0x685c00 */
                1_i64 => 882, /* unrecovered variant at 0x685c00 */
                2_i64 => 884, /* unrecovered variant at 0x685c00 */
                3_i64 => 886, /* unrecovered variant at 0x685c00 */
                4_i64 => 888, /* unrecovered variant at 0x685c00 */
                5_i64 => 890, /* unrecovered variant at 0x685c00 */
                _ => 893, /* unrecovered default arm at 0x685c00 */
            });
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part22(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_add((l.v248 as i64))));
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), ((l.v785 as i64).wrapping_sub((l.v249 as i64))));
            let _ = (((l.v246 as i64).wrapping_add(0_i64)), ((l.v784 as i64).wrapping_sub((l.v250 as i64))));
            l.v251 = ((l.v247 as i64) as i128);
            return Some(893);
        }
        881 => {
            return Some(882);
        }
        882 => {
            l.v251 = ((l.v247 as i64) as i128);
            let _ = (((l.v251 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_add((l.v248 as i64))));
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), ((l.v785 as i64).wrapping_sub((l.v249 as i64))));
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_sub((l.v248 as i64))));
            return Some(891);
        }
        883 => {
            return Some(884);
        }
        884 => {
            l.v251 = ((l.v247 as i64) as i128);
            let _ = (((l.v251 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_sub((l.v248 as i64))));
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), ((l.v785 as i64).wrapping_add((l.v249 as i64))));
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_add((l.v248 as i64))));
            let _ = (((l.v246 as i64).wrapping_add(0_i64)), ((l.v784 as i64).wrapping_sub((l.v250 as i64))));
            return Some(893);
        }
        885 => {
            return Some(886);
        }
        886 => {
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_sub((l.v248 as i64))));
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), ((l.v785 as i64).wrapping_add((l.v249 as i64))));
            let _ = (((l.v246 as i64).wrapping_add(0_i64)), ((l.v784 as i64).wrapping_add((l.v250 as i64))));
            l.v251 = ((l.v247 as i64) as i128);
            return Some(893);
        }
        887 => {
            return Some(888);
        }
        888 => {
            l.v251 = ((l.v247 as i64) as i128);
            let _ = (((l.v251 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_add((l.v248 as i64))));
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), ((l.v785 as i64).wrapping_add((l.v249 as i64))));
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_sub((l.v248 as i64))));
            let _ = (((l.v246 as i64).wrapping_add(0_i64)), ((l.v784 as i64).wrapping_sub((l.v250 as i64))));
            return Some(893);
        }
        889 => {
            return Some(890);
        }
        890 => {
            l.v251 = ((l.v247 as i64) as i128);
            let _ = (((l.v251 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_sub((l.v248 as i64))));
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), ((l.v785 as i64).wrapping_sub((l.v249 as i64))));
            let _ = (((l.v247 as i64).wrapping_add(0_i64)), (((l.v247 as i64).wrapping_add(0_i64)).wrapping_add((l.v248 as i64))));
            return Some(891);
        }
        891 => {
            let _ = (((l.v246 as i64).wrapping_add(0_i64)), ((l.v784 as i64).wrapping_add((l.v250 as i64))));
            return Some(893);
        }
        892 => {
            return Some(893);
        }
        893 => {
            l.v255 = ((l.v722 as i64) as f64);
            let _ = ((l.v242.wrapping_add(176_i64)), _mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v251 as i64), (l.v245 as i64)]), _mm_unpacklo_ps(&[(l.v247 as i64), (l.v246 as i64)])]));
            return Some(894);
        }
        894 => {
            return Some(if ((((l.v210.wrapping_add(312_i64)) & 1_i64) == 0_i64) || (((l.v210.wrapping_add(328_i64)) & 1_i64) == 0_i64)) { 895 } else { 897 });
        }
        895 => {
            return None;
        }
        896 => {
            return Some(897);
        }
        897 => {
            return Some(if ((l.v729 as i64) != 0_i64) { 898 } else { 900 });
        }
        898 => {
            let _ = (((l.v767 as i64).wrapping_add(0_i64)), (l.v237.wrapping_add(444_i64)));
            l.v803 = (((l.v767 as i64).wrapping_add(0_i64)) as f64);
            return Some(934);
        }
        899 => {
            return Some(900);
        }
        900 => {
            l.v262 = ((l.v237.wrapping_add(444_i64)) as f64);
            let _ = (((l.v767 as i64).wrapping_add(0_i64)), (((0.5_f64).to_bits() as i64).wrapping_mul((l.v262 as i64))));
            l.v257 = ((l.v210.wrapping_add(316_i64)) as u64);
            l.v263 = ((l.v210.wrapping_add(320_i64)) as i32);
            l.v264 = ((l.v210.wrapping_add(324_i64)) as u64);
            l.v265 = (l.v55.wrapping_add(11256_i64));
            l.v266 = ((l.v55.wrapping_add(11264_i64)) as u64);
            l.v803 = ((l.v262 as i64) as f64);
            return Some(if ((l.v266 as i64) > (l.v264 as i64)) { 901 } else { 929 });
        }
        901 => {
            return Some(if (((l.v265.wrapping_add((296_i64.wrapping_mul((l.v264 as i64))))) != -1_i64) && ((l.v265.wrapping_add(((296_i64.wrapping_mul((l.v264 as i64))).wrapping_add(288_i64)))) == (l.v264 as i64))) { 902 } else { 917 });
        }
        902 => {
            return Some(if ((l.v264 as i64) >= (l.v266 as i64)) { 903 } else { 905 });
        }
        903 => {
            return Some(933);
        }
        904 => {
            return Some(905);
        }
        905 => {
            return Some(906);
        }
        906 => {
            l.v269 = (296_i64.wrapping_mul((l.v264 as i64)));
            return Some(if ((l.v265.wrapping_add(l.v269)) != -1_i64) { 907 } else { 915 });
        }
        907 => {
            l.v270 = (l.v269.wrapping_add(l.v265));
            return Some(if (((l.v270.wrapping_add(8_i64)) > (l.v257 as i64)) && (((l.v270.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v257 as i64))))) == (l.v263 as i64))) { 908 } else { 914 });
        }
        908 => {
            l.v271 = ((l.v270.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v271 as i64) <= (l.v257 as i64)) { 909 } else { 911 });
        }
        909 => {
            return Some(1027);
        }
        910 => {
            return Some(911);
        }
        911 => {
            l.v272 = (l.v270.wrapping_add(4_i64));
            return Some(if ((l.v272.wrapping_add(((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(416_i64)))) == 1_i64) { 912 } else { 913 });
        }
        912 => {
            l.v273 = (((((0.0_f64).to_bits() as i64).wrapping_mul((l.v689 as i64))).wrapping_add(((l.v767 as i64).wrapping_add(0_i64)))) as f64);
            let _ = ((l.v273 as i64), (l.v273 as i64));
            let _ = sub_bb7a10(&[((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(l.v272)), (l.v273 as i64), ((0.0_f64).to_bits() as i64), ((0.0_f64).to_bits() as i64)]);
            l.v255 = ((l.v722 as i64) as f64);
            return Some(913);
        }
        913 => {
            return Some(914);
        }
        914 => {
            return Some(915);
        }
        915 => {
            return Some(933);
        }
        916 => {
            return Some(917);
        }
        917 => {
            return Some(918);
        }
        918 => {
            l.v267 = (0_i64 as u64);
            l.v268 = 0_i64;
            return Some(919);
        }
        919 => {
            return Some(if (((l.v265.wrapping_add(l.v268)) == -1_i64) || ((l.v265.wrapping_add((l.v268.wrapping_add(288_i64)))) != (l.v264 as i64))) { 920 } else { 924 });
        }
        _ => None,
    }
}

// split-helper 24/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part23(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c62960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v267 = (l.v267 as i64).wrapping_add(1_i64) as u64;
            l.v268 = (l.v268 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v266 as i64))) == l.v268) { 921 } else { 923 });
        }
        921 => {
            return Some(933);
        }
        922 => {
            return Some(923);
        }
        923 => {
            return Some(919);
        }
        924 => {
            l.v264 = ((l.v267 as i64) as u64);
            return Some(if ((l.v267 as i64) >= (l.v266 as i64)) { 925 } else { 927 });
        }
        925 => {
            return Some(933);
        }
        926 => {
            return Some(927);
        }
        927 => {
            return Some(906);
        }
        928 => {
            return Some(929);
        }
        929 => {
            return Some(if ((l.v266 as i64) != 0_i64) { 930 } else { 932 });
        }
        930 => {
            return Some(918);
        }
        931 => {
            return Some(932);
        }
        932 => {
            return Some(933);
        }
        933 => {
            l.v274 = ((((4.2_f64).to_bits() as i64).wrapping_sub((l.v255 as i64))) as f32);
            let _ = sub_c62960(&[l.v55, (l.v210.wrapping_add(316_i64)), ((0.0_f64).to_bits() as i64), (l.v274 as i64), ((0.0_f64).to_bits() as i64)]);
            return Some(934);
        }
        934 => {
            l.v766 = (((l.v766 as i64).wrapping_mul((((0.9_f64).to_bits() as i64).wrapping_mul(((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v753 as i64).wrapping_mul((l.v748 as i64))))).wrapping_mul(((l.v765 as i64).wrapping_mul((l.v750 as i64))))))))) as f64);
            l.v275 = ((l.v619 as i64) as f64);
            return Some(if (((l.v680 as i64) & 1_i64) != 0_i64) { 935 } else { 936 });
        }
        935 => {
            l.v276 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(937);
        }
        936 => {
            l.v276 = (((0.4_f64).to_bits() as i64) as f64);
            return Some(937);
        }
        937 => {
            l.v277 = (((((0.1_f64).to_bits() as i64).wrapping_mul((l.v715 as i64))).wrapping_add((((-0.2_f64).to_bits() as i64).wrapping_mul((l.v766 as i64))))) as f64);
            let _ = (((l.v807 as i64).wrapping_add(0_i64)), (((-2.8_f64).to_bits() as i64).wrapping_mul(((l.v276 as i64).wrapping_mul((l.v619 as i64))))));
            let _ = (((l.v278 as i64).wrapping_add(0_i64)), (l.v237.wrapping_add(504_i64)));
            l.v681 = (((l.v278 as i64).wrapping_add(0_i64)) as f64);
            l.v279 = (l.v665.wrapping_add(224_i64));
            l.v723 = ((l.v276 as i64) as f64);
            return Some(if (l.v279 == 0_i64) { 938 } else { 940 });
        }
        938 => {
            l.v293 = (0_i64 as i8);
            l.v292 = l.v601;
            return Some(973);
        }
        939 => {
            return Some(940);
        }
        940 => {
            l.v739 = (((((0.1_f64).to_bits() as i64).wrapping_mul((l.v715 as i64))).wrapping_add((((-0.2_f64).to_bits() as i64).wrapping_mul((l.v766 as i64))))) as f64);
            let _ = (((l.v772 as i64).wrapping_add(0_i64)), (l.v234 as i64));
            l.v691 = (l.v665.wrapping_add(232_i64));
            return Some(941);
        }
        941 => {
            return Some(if (2_i64 != 0_i64) { 942 } else { 952 });
        }
        942 => {
            l.v280 = (l.v279.wrapping_add(360_i64));
            l.xb = l.v279;
            l.v754 = (l.v279.wrapping_add(626_i64));
            l.v281 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v754))));
            l.v282 = -1_i64;
            return Some(943);
        }
        943 => {
            return Some(if (l.v281 == 0_i64) { 944 } else { 950 });
        }
        944 => {
            l.v282 = l.v754;
            return Some(945);
        }
        945 => {
            l.v277 = ((l.v739 as i64) as f64);
            l.v237 = l.v637;
            l.v275 = ((l.v619 as i64) as f64);
            return Some(if (l.v691 != 0_i64) { 946 } else { 948 });
        }
        946 => {
            l.v691 = (l.v691 as i64).wrapping_sub(1_i64) as i64;
            l.v279 = (l.xb.wrapping_add(((8_i64.wrapping_mul(l.v282)).wrapping_add(632_i64))));
            return Some(941);
        }
        947 => {
            return Some(948);
        }
        948 => {
            l.v293 = (0_i64 as i8);
            l.v55 = l.a1;
            l.v292 = l.v601;
            l.v210 = l.a2;
            return Some(964);
        }
        949 => {
            return Some(950);
        }
        950 => {
            return Some(952);
        }
        951 => {
            return Some(941);
        }
        952 => {
            l.v283 = (l.v280.wrapping_add(24_i64));
            l.v284 = ((l.v280.wrapping_add(16_i64)) as u64);
            l.v285 = (((l.v284 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v284 as i64) >= 4_i64) { 953 } else { 954 });
        }
        953 => {
            l.v284 = (4_i64 as u64);
            return Some(954);
        }
        954 => {
            l.v286 = ((l.v285 as i64).wrapping_neg());
            l.v287 = (memcmp(&[0_i64, (l.v280.wrapping_add(8_i64)), (l.v284 as i64)]) as i32);
            return Some(if ((l.v287 as i64) != 0_i64) { 955 } else { 956 });
        }
        955 => {
            l.v286 = (l.v287 as i64);
            return Some(956);
        }
        956 => {
            l.v288 = (((if (l.v286 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v286 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v282 = (l.v282 as i64).wrapping_add(1_i64) as i64;
            l.v281 = (l.v281 as i64).wrapping_sub(24_i64);
            l.v280 = l.v283;
            return Some(if ((l.v288 as i64) == 1_i64) { 957 } else { 959 });
        }
        957 => {
            return Some(943);
        }
        958 => {
            return Some(959);
        }
        959 => {
            return Some(if ((l.v288 as i64) != 0_i64) { 960 } else { 962 });
        }
        _ => None,
    }
}

// split-helper 25/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part24(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(945);
        }
        961 => {
            return Some(962);
        }
        962 => {
            l.v289 = (32_i64.wrapping_mul(l.v282));
            l.v277 = ((l.v739 as i64) as f64);
            return Some(if ((l.xb.wrapping_add(l.v289)) != 2_i64) { 963 } else { 966 });
        }
        963 => {
            l.v293 = (0_i64 as i8);
            l.v55 = l.a1;
            l.v237 = l.v637;
            l.v292 = l.v601;
            l.v210 = l.a2;
            l.v275 = ((l.v619 as i64) as f64);
            return Some(964);
        }
        964 => {
            l.v234 = (((l.v772 as i64).wrapping_add(0_i64)) as i8);
            return Some(973);
        }
        965 => {
            return Some(966);
        }
        966 => {
            l.v290 = (l.v289.wrapping_add(l.xb));
            l.v291 = (l.v289.wrapping_add((l.xb.wrapping_add(8_i64))));
            l.v55 = l.a1;
            l.v237 = l.v637;
            l.v292 = l.v601;
            l.v210 = l.a2;
            l.v275 = ((l.v619 as i64) as f64);
            return Some(if (l.v291 == 2_i64) { 967 } else { 969 });
        }
        967 => {
            let _ = (((l.v278 as i64).wrapping_add(0_i64)), (l.v290.wrapping_add(16_i64)));
            l.v293 = (1_i64 as i8);
            return Some(964);
        }
        968 => {
            return Some(969);
        }
        969 => {
            l.v234 = (((l.v772 as i64).wrapping_add(0_i64)) as i8);
            return Some(if (l.v291 == 1_i64) { 970 } else { 971 });
        }
        970 => {
            let _ = (((l.v278 as i64).wrapping_add(0_i64)), (l.v290.wrapping_add(16_i64)));
            return Some(972);
        }
        971 => {
            l.v325 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v290.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            let _ = (((l.v278 as i64).wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.v325 as i64), (l.v325 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v325 as i64).wrapping_add(0_i64)))));
            return Some(972);
        }
        972 => {
            l.v293 = (1_i64 as i8);
            return Some(973);
        }
        973 => {
            l.v326 = (((l.v277 as i64).wrapping_add(((l.v807 as i64).wrapping_add(0_i64)))) as f64);
            l.v718 = (((l.v717 as i64).wrapping_mul(((-0.7853981633974483_f64).to_bits() as i64))) as f64);
            l.v327 = ((((0.3_f64).to_bits() as i64).wrapping_mul((l.v681 as i64))) as f64);
            l.v328 = ((l.v292.wrapping_add(111_i64)) as f64);
            return Some(if ((l.v328 as i64) == ((0.0_f64).to_bits() as i64)) { 974 } else { 984 });
        }
        974 => {
            l.v328 = (((0.0_f64).to_bits() as i64) as f64);
            l.v329 = (((l.v326 as i64).wrapping_add(((l.v767 as i64).wrapping_add(0_i64)))) as f64);
            l.v330 = (((l.v327 as i64).wrapping_add((l.v718 as i64))) as f64);
            return Some(if ((l.v292.wrapping_add(880_i64)) != 0_i64) { 975 } else { 977 });
        }
        975 => {
            return Some(988);
        }
        976 => {
            return Some(977);
        }
        977 => {
            return Some(978);
        }
        978 => {
            l.v328 = (((0.0_f64).to_bits() as i64) as f64);
            l.v331 = (((l.v329 as i64).wrapping_add((l.v330 as i64))) as f64);
            return Some(if ((l.v293 as i64) == 0_i64) { 979 } else { 981 });
        }
        979 => {
            return Some(992);
        }
        980 => {
            return Some(981);
        }
        981 => {
            return Some(982);
        }
        982 => {
            l.v332 = ((_mm_cmpneq_sd(&[0_i64, (l.v278 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v328 as i64), (((l.v332 as i64) & ((l.v278 as i64).wrapping_add(0_i64))) | ((!(l.v332 as i64)) & (l.v328 as i64))));
            return Some(992);
        }
        983 => {
            return Some(984);
        }
        984 => {
            l.v329 = (((l.v326 as i64).wrapping_add(((l.v767 as i64).wrapping_add(0_i64)))) as f64);
            l.v330 = (((l.v327 as i64).wrapping_add((l.v718 as i64))) as f64);
            return Some(if ((l.v292.wrapping_add(880_i64)) == 0_i64) { 985 } else { 987 });
        }
        985 => {
            return Some(978);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(988);
        }
        988 => {
            l.v331 = (((l.v329 as i64).wrapping_add((l.v330 as i64))) as f64);
            return Some(if ((l.v293 as i64) != 0_i64) { 989 } else { 991 });
        }
        989 => {
            return Some(982);
        }
        990 => {
            return Some(991);
        }
        991 => {
            return Some(992);
        }
        992 => {
            l.v333 = (((l.v331 as i64).wrapping_add((l.v328 as i64))) as f64);
            l.v334 = (((l.v723 as i64).wrapping_neg()) as f64);
            l.v819 = ((l.v333 as i64) as f64);
            l.v335 = (((l.v275 as i64).wrapping_mul(((l.v723 as i64).wrapping_neg()))) as f64);
            l.v257 = ((l.v210.wrapping_add(332_i64)) as u64);
            l.v336 = (l.v210.wrapping_add(336_i64));
            l.v337 = ((l.v210.wrapping_add(340_i64)) as u64);
            l.v338 = (l.v55.wrapping_add(11256_i64));
            l.v271 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v271 as i64) <= (l.v337 as i64)) { 993 } else { 1008 });
        }
        993 => {
            return Some(if ((l.v271 as i64) == 0_i64) { 994 } else { 996 });
        }
        994 => {
            return Some(1031);
        }
        995 => {
            return Some(996);
        }
        996 => {
            return Some(997);
        }
        997 => {
            l.v14 = (0_i64 as u64);
            l.v339 = 0_i64;
            return Some(998);
        }
        998 => {
            return Some(if (((l.v338.wrapping_add(l.v339)) == -1_i64) || ((l.v338.wrapping_add((l.v339.wrapping_add(288_i64)))) != (l.v337 as i64))) { 999 } else { 1003 });
        }
        999 => {
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as u64;
            l.v339 = (l.v339 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v271 as i64))) == l.v339) { 1000 } else { 1002 });
        }
        _ => None,
    }
}

// split-helper 26/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part25(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1841da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18cc27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1031);
        }
        1001 => {
            return Some(1002);
        }
        1002 => {
            return Some(998);
        }
        1003 => {
            l.v337 = ((l.v14 as i64) as u64);
            return Some(if ((l.v14 as i64) < (l.v271 as i64)) { 1004 } else { 1006 });
        }
        1004 => {
            return Some(1018);
        }
        1005 => {
            return Some(1006);
        }
        1006 => {
            return Some(1031);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            return Some(if ((l.v338.wrapping_add((296_i64.wrapping_mul((l.v337 as i64))))) == -1_i64) { 1009 } else { 1011 });
        }
        1009 => {
            return Some(997);
        }
        1010 => {
            return Some(1011);
        }
        1011 => {
            l.v14 = ((l.v338.wrapping_add((296_i64.wrapping_mul((l.v337 as i64))))) as u64);
            return Some(if (((l.v14 as i64).wrapping_add(288_i64)) != (l.v337 as i64)) { 1012 } else { 1014 });
        }
        1012 => {
            return Some(997);
        }
        1013 => {
            return Some(1014);
        }
        1014 => {
            return Some(if ((l.v337 as i64) >= (l.v271 as i64)) { 1015 } else { 1017 });
        }
        1015 => {
            return Some(1031);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            l.v337 = ((l.v337 as i64).wrapping_mul(296_i64) as u64);
            return Some(if ((l.v338.wrapping_add((l.v337 as i64))) != -1_i64) { 1019 } else { 1030 });
        }
        1019 => {
            l.v340 = ((l.v337 as i64).wrapping_add(l.v338));
            return Some(if ((l.v340.wrapping_add(8_i64)) > (l.v257 as i64)) { 1020 } else { 1029 });
        }
        1020 => {
            l.v337 = ((l.v340.wrapping_add(7_i64)) as u64);
            return Some(if (((l.v337 as i64).wrapping_add((4_i64.wrapping_mul((l.v257 as i64))))) == l.v336) { 1021 } else { 1028 });
        }
        1021 => {
            l.v271 = ((l.v340.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v271 as i64) > (l.v257 as i64)) { 1022 } else { 1026 });
        }
        1022 => {
            l.v341 = (l.v340.wrapping_add(4_i64));
            l.v336 = (432_i64.wrapping_mul((l.v257 as i64)));
            return Some(if ((l.v341.wrapping_add(((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(416_i64)))) == 1_i64) { 1023 } else { 1024 });
        }
        1023 => {
            let _ = ((l.v342 as i64), (l.v335 as i64));
            let _ = ((l.v343 as i64), (l.v333 as i64));
            l.v344 = ((((l.v344 as u32) as i64) | (((((l.v697 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            let _ = ((l.v344 as i64), (l.v697 as i64));
            l.v620 = ((l.v335 as i64) as f64);
            let _ = sub_bb7a10(&[(l.v336.wrapping_add(l.v341)), (l.v343 as i64), (l.v342 as i64), (l.v344 as i64)]);
            l.v335 = ((l.v620 as i64) as f64);
            return Some(1024);
        }
        1024 => {
            return Some(1031);
        }
        1025 => {
            return Some(1026);
        }
        1026 => {
            return Some(1027);
        }
        1027 => {
            let _ = sub_172658(&[(l.v257 as i64), (l.v271 as i64), 0_i64]);
            return Some(1028);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return Some(1030);
        }
        1030 => {
            return Some(1031);
        }
        1031 => {
            return Some(if (0_i64 != 0_i64) { 1032 } else { 1036 });
        }
        1032 => {
            l.v636 = ((l.v335 as i64) as f64);
            let _ = sub_18cc27(&[(l.v257 as i64), (l.v271 as i64), (l.v337 as i64), l.v336, (l.v14 as i64), (l.v334 as i64), (l.v328 as i64), ((1.0_f64).to_bits() as i64)]);
            l.v335 = ((l.v636 as i64) as f64);
            return Some(if (((l.v615 as i64) & 0_i64) != 0_i64) { 1033 } else { 1035 });
        }
        1033 => {
            return Some(1034);
        }
        1034 => {
            l.v783 = ((l.v335 as i64) as f64);
            let _ = ((l.v763.wrapping_add(0_i64)), (l.v697 as i64));
            let _ = ((l.v760.wrapping_add(0_i64)), (l.v783 as i64));
            let _ = ((l.v760.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(2_i64)), (l.v819 as i64));
            let _ = ((l.v760.wrapping_add(3_i64)), 0_i64);
            l.v761 = l.v763;
            let _ = (0_i64, 0_i64);
            let _ = sub_1841da0(&[0_i64, l.v760, (l.v697 as i64)]);
            return Some(1035);
        }
        1035 => {
            return Some(1040);
        }
        1036 => {
            return Some(if (((l.v615 as i64) & 0_i64) != 0_i64) { 1037 } else { 1039 });
        }
        1037 => {
            return Some(1034);
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part26(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1841da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18cc27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c62960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v345 = (((l.v782 as i64).wrapping_mul((l.v648 as i64))) as f64);
            return Some(if (((if ((l.v689 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & (((l.v729 as i64) ^ 1_i64) & (l.v615 as i64))) == 0_i64) { 1041 } else { 1055 });
        }
        1041 => {
            l.v346 = ((l.v292.wrapping_add(65_i64)) as f64);
            return Some(if ((l.v346 as i64) == ((0.0_f64).to_bits() as i64)) { 1042 } else { 1043 });
        }
        1042 => {
            l.v346 = (((0.3_f64).to_bits() as i64) as f64);
            return Some(1043);
        }
        1043 => {
            l.v621 = (((l.v782 as i64).wrapping_mul((l.v648 as i64))) as f64);
            return Some(if ((l.v292.wrapping_add(512_i64)) == 0_i64) { 1044 } else { 1045 });
        }
        1044 => {
            l.v346 = (((0.3_f64).to_bits() as i64) as f64);
            return Some(1045);
        }
        1045 => {
            l.v347 = (((l.v237.wrapping_add(447_i64)).wrapping_add((((-1.5_f64).to_bits() as i64).wrapping_add((((-4.2_f64).to_bits() as i64).wrapping_add(((l.v681 as i64).wrapping_mul(((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v745 as i64).wrapping_mul((l.v672 as i64))))).wrapping_mul((((1.2_f64).to_bits() as i64).wrapping_mul((l.v346 as i64))))))))))))) as f32);
            let _ = (l.v763, (l.v347 as i64));
            let _ = sub_c62960(&[l.v55, (l.v210.wrapping_add(332_i64)), ((0.0_f64).to_bits() as i64), (l.v347 as i64), ((0.0_f64).to_bits() as i64)]);
            return Some(if (0_i64 != 0_i64) { 1046 } else { 1050 });
        }
        1046 => {
            let _ = sub_18cc27(&[l.v350, l.v351, l.v348, l.v349, (l.v14 as i64), (l.v352 as i64), (l.v353 as i64), (l.v354 as i64)]);
            return Some(if (((l.v615 as i64) & 0_i64) != 0_i64) { 1047 } else { 1049 });
        }
        1047 => {
            return Some(1048);
        }
        1048 => {
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            let _ = ((l.v760.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1841da0(&[0_i64, l.v760, (l.v352 as i64)]);
            return Some(1049);
        }
        1049 => {
            return Some(1054);
        }
        1050 => {
            return Some(if (((l.v615 as i64) & 0_i64) != 0_i64) { 1051 } else { 1053 });
        }
        1051 => {
            return Some(1048);
        }
        1052 => {
            return Some(1053);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            l.v345 = ((l.v621 as i64) as f64);
            return Some(1055);
        }
        1055 => {
            l.v355 = (((l.v648 as i64).wrapping_sub((l.v345 as i64))) as f64);
            l.v649 = (((l.v648 as i64).wrapping_sub((l.v345 as i64))) as f64);
            l.v356 = (l.v210.wrapping_add(144_i64));
            return Some(if (l.v356 == 0_i64) { 1056 } else { 1058 });
        }
        1056 => {
            return Some(1145);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            l.v20 = l.a2;
            l.v357 = (l.a2.wrapping_add(136_i64));
            l.v15 = ((12_i64.wrapping_mul(l.v356)) as u64);
            l.v358 = (l.a2.wrapping_add(160_i64));
            l.v359 = ((l.v234 as i64) as i8);
            l.v360 = ((l.a2.wrapping_add(168_i64)) as u64);
            return Some(if ((l.v359 as i64) != 0_i64) { 1059 } else { 1080 });
        }
        1059 => {
            l.v20 = 0_i64;
            l.v361 = (0_i64 as u64);
            return Some(1060);
        }
        1060 => {
            return Some(if true { 1061 } else { 1079 });
        }
        1061 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) == 0_i64) { 1062 } else { 1063 });
        }
        1062 => {
            l.v17 = (0_i64 as u64);
            return Some(1063);
        }
        1063 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1064 } else { 1066 });
        }
        1064 => {
            return Some(1143);
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            l.v14 = ((l.v55.wrapping_add(11256_i64)) as u64);
            return Some(if (((l.v14 as i64).wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1067 } else { 1069 });
        }
        1067 => {
            return Some(1299);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            l.v14 = ((l.v14 as i64).wrapping_add((296_i64.wrapping_mul((l.v17 as i64)))) as u64);
            l.v362 = ((l.v357.wrapping_add(l.v20)) as u64);
            l.v363 = (((l.v14 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v363 as i64) <= (l.v362 as i64)) { 1070 } else { 1071 });
        }
        1070 => {
            let _ = sub_172658(&[(l.v362 as i64), (l.v363 as i64), 0_i64]);
            return Some(1071);
        }
        1071 => {
            let _ = ((((l.v14 as i64).wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v362 as i64))).wrapping_add(405_i64)))), 0_i64);
            return Some(if ((l.v361 as i64) < (l.v360 as i64)) { 1072 } else { 1075 });
        }
        1072 => {
            l.v364 = (l.v358 as u64);
            l.v365 = (((l.v14 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v365 as i64) <= (l.v364 as i64)) { 1073 } else { 1074 });
        }
        1073 => {
            let _ = sub_172658(&[(l.v364 as i64), (l.v365 as i64), 0_i64]);
            return Some(1074);
        }
        1074 => {
            let _ = ((((l.v14 as i64).wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v364 as i64))).wrapping_add(405_i64)))), 0_i64);
            return Some(1075);
        }
        1075 => {
            l.v20 = (l.v20 as i64).wrapping_add(12_i64);
            l.v358 = (l.v358 as i64).wrapping_add(4_i64);
            l.v361 = (l.v361 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v15 as i64) == l.v20) { 1076 } else { 1078 });
        }
        1076 => {
            return Some(1145);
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

// split-helper 28/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part27(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 1081 } else { 1082 });
        }
        1081 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(1082);
        }
        1082 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1083 } else { 1085 });
        }
        1083 => {
            return Some(1143);
        }
        1084 => {
            return Some(1085);
        }
        1085 => {
            l.v366 = (l.v55.wrapping_add(11256_i64));
            return Some(if ((l.v366.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1086 } else { 1088 });
        }
        1086 => {
            return Some(1299);
        }
        1087 => {
            return Some(1088);
        }
        1088 => {
            l.xc = (12_i64.wrapping_mul(l.v356));
            l.v367 = ((296_i64.wrapping_mul((l.v17 as i64))).wrapping_add(l.v366));
            l.v368 = (l.v357 as u64);
            l.v369 = ((l.v367.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v369 as i64) <= (l.v368 as i64)) { 1089 } else { 1091 });
        }
        1089 => {
            return Some(1109);
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            let _ = ((l.v370 as i64), ((((-9.0_f64).to_bits() as i64).wrapping_mul((l.v355 as i64))).wrapping_add(((0.0_f64).to_bits() as i64))));
            l.v622 = ((l.v370 as i64) as u32);
            let _ = sub_bb7a10(&[((l.v367.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v368 as i64))))), (l.v370 as i64), ((l.v367.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v368 as i64))).wrapping_add(344_i64)))), ((l.v367.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v368 as i64))).wrapping_add(348_i64))))]);
            return Some(if ((l.v360 as i64) != 0_i64) { 1092 } else { 1096 });
        }
        1092 => {
            l.v371 = (l.v358 as u64);
            l.v372 = ((l.v367.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v372 as i64) <= (l.v371 as i64)) { 1093 } else { 1095 });
        }
        1093 => {
            return Some(1115);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            let _ = sub_bb7a10(&[((l.v367.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v371 as i64))))), (l.v622 as i64), ((l.v367.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v371 as i64))).wrapping_add(344_i64)))), ((l.v367.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v371 as i64))).wrapping_add(348_i64))))]);
            return Some(1096);
        }
        1096 => {
            return Some(if (l.v356 == 1_i64) { 1097 } else { 1099 });
        }
        1097 => {
            return Some(1145);
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 1100 } else { 1101 });
        }
        1100 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(1101);
        }
        1101 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1102 } else { 1104 });
        }
        1102 => {
            return Some(1143);
        }
        1103 => {
            return Some(1104);
        }
        1104 => {
            l.v373 = (l.v55.wrapping_add(11256_i64));
            return Some(if ((l.v373.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1105 } else { 1107 });
        }
        1105 => {
            return Some(1299);
        }
        1106 => {
            return Some(1107);
        }
        1107 => {
            l.v374 = ((296_i64.wrapping_mul((l.v17 as i64))).wrapping_add(l.v373));
            l.v368 = ((l.v357.wrapping_add(3_i64)) as u64);
            l.v369 = ((l.v374.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v369 as i64) <= (l.v368 as i64)) { 1108 } else { 1110 });
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            let _ = sub_172658(&[(l.v368 as i64), (l.v369 as i64), 0_i64]);
            return Some(1110);
        }
        1110 => {
            let _ = ((l.v375 as i64), ((((9.0_f64).to_bits() as i64).wrapping_mul((l.v649 as i64))).wrapping_add(((0.0_f64).to_bits() as i64))));
            l.v623 = ((l.v375 as i64) as u32);
            let _ = sub_bb7a10(&[((l.v374.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v368 as i64))))), (l.v375 as i64), ((l.v374.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v368 as i64))).wrapping_add(344_i64)))), ((l.v374.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v368 as i64))).wrapping_add(348_i64))))]);
            return Some(if ((l.v360 as i64) >= 2_i64) { 1111 } else { 1116 });
        }
        1111 => {
            l.v371 = ((l.v358.wrapping_add(4_i64)) as u64);
            l.v372 = ((l.v374.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v372 as i64) > (l.v371 as i64)) { 1112 } else { 1114 });
        }
        1112 => {
            let _ = sub_bb7a10(&[((l.v374.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v371 as i64))))), (l.v623 as i64), ((l.v374.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v371 as i64))).wrapping_add(344_i64)))), ((l.v374.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v371 as i64))).wrapping_add(348_i64))))]);
            return Some(1117);
        }
        1113 => {
            return Some(1114);
        }
        1114 => {
            return Some(1115);
        }
        1115 => {
            let _ = sub_172658(&[(l.v371 as i64), (l.v372 as i64), 0_i64]);
            return Some(1116);
        }
        1116 => {
            return Some(1117);
        }
        1117 => {
            l.v376 = ((l.v649 as i64) as f64);
            return Some(if (l.v356 != 2_i64) { 1118 } else { 1144 });
        }
        1118 => {
            l.v401 = (l.v358.wrapping_add(8_i64));
            l.v402 = (2_i64 as u64);
            l.v403 = 24_i64;
            return Some(1119);
        }
        1119 => {
            return Some(if true { 1120 } else { 1142 });
        }
        _ => None,
    }
}

// split-helper 29/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part28(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(if (((l.v402 as i64) | 2_i64) != 3_i64) { 1121 } else { 1122 });
        }
        1121 => {
            l.v376 = (((l.v649 as i64).wrapping_neg()) as f64);
            return Some(1122);
        }
        1122 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) == 0_i64) { 1123 } else { 1124 });
        }
        1123 => {
            l.v17 = (0_i64 as u64);
            return Some(1124);
        }
        1124 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1125 } else { 1127 });
        }
        1125 => {
            return Some(1142);
        }
        1126 => {
            return Some(1127);
        }
        1127 => {
            l.v404 = (l.v55.wrapping_add(11256_i64));
            return Some(if ((l.v404.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1128 } else { 1130 });
        }
        1128 => {
            return Some(1299);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            l.v405 = ((296_i64.wrapping_mul((l.v17 as i64))).wrapping_add(l.v404));
            l.v368 = ((l.v357.wrapping_add(({ let _d = 4_i64; if _d == 0 { 0_i64 } else { l.v403.wrapping_div(_d) } }))) as u64);
            l.v369 = ((l.v405.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v369 as i64) <= (l.v368 as i64)) { 1131 } else { 1133 });
        }
        1131 => {
            return Some(1109);
        }
        1132 => {
            return Some(1133);
        }
        1133 => {
            l.v406 = ((((l.v376 as i64).wrapping_mul(((9.0_f64).to_bits() as i64))).wrapping_add(((-0.6_f64).to_bits() as i64))) as f64);
            let _ = ((l.v406 as i64), (l.v406 as i64));
            l.v625 = ((((l.v406 as i64) as u32) as i64) as i32);
            let _ = sub_bb7a10(&[((l.v405.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v368 as i64))))), (l.v406 as i64), ((l.v405.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v368 as i64))).wrapping_add(344_i64)))), ((l.v405.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v368 as i64))).wrapping_add(348_i64))))]);
            return Some(if ((l.v402 as i64) < (l.v360 as i64)) { 1134 } else { 1138 });
        }
        1134 => {
            l.v371 = (l.v401 as u64);
            l.v372 = ((l.v405.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v372 as i64) <= (l.v371 as i64)) { 1135 } else { 1137 });
        }
        1135 => {
            return Some(1115);
        }
        1136 => {
            return Some(1137);
        }
        1137 => {
            let _ = sub_bb7a10(&[((l.v405.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v371 as i64))))), (l.v625 as i64), ((l.v405.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v371 as i64))).wrapping_add(344_i64)))), ((l.v405.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v371 as i64))).wrapping_add(348_i64))))]);
            return Some(1138);
        }
        1138 => {
            l.v403 = (l.v403 as i64).wrapping_add(12_i64);
            l.v401 = (l.v401 as i64).wrapping_add(4_i64);
            l.v402 = (l.v402 as i64).wrapping_add(1_i64) as u64;
            l.v55 = l.a1;
            l.v376 = ((l.v649 as i64) as f64);
            return Some(if (l.xc == l.v403) { 1139 } else { 1141 });
        }
        1139 => {
            return Some(1145);
        }
        1140 => {
            return Some(1141);
        }
        1141 => {
            return Some(1119);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            let _ = sub_172658(&[(l.v17 as i64), (l.v18 as i64), 0_i64]);
            return Some(1144);
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            l.v700 = ((l.a2.wrapping_add(216_i64)) as u64);
            return Some(if ((l.v702 as i64) >= (l.v700 as i64)) { 1146 } else { 1147 });
        }
        1146 => {
            l.v775 = (0_i64 as u64);
            l.v746 = 0_i64;
            return Some(1148);
        }
        1147 => {
            l.v377 = (l.a2.wrapping_add(208_i64));
            l.v746 = (l.v377.wrapping_add(((328_i64.wrapping_mul((l.v702 as i64))).wrapping_add(80_i64))));
            l.v775 = ((l.v377.wrapping_add(((328_i64.wrapping_mul((l.v702 as i64))).wrapping_add(84_i64)))) as u64);
            l.v770 = ((l.v377.wrapping_add(((328_i64.wrapping_mul((l.v702 as i64))).wrapping_add(88_i64)))) as u32);
            l.v378 = ((l.v377.wrapping_add(((328_i64.wrapping_mul((l.v702 as i64))).wrapping_add(116_i64)))) as f32);
            l.v767 = (_mm_cvtps_pd(&[(l.v377.wrapping_add(((328_i64.wrapping_mul((l.v702 as i64))).wrapping_add(108_i64))))]) as i128);
            l.v776 = ((l.v378 as i64) as f64);
            l.v799 = (_mm_cvtps_pd(&[(l.v377.wrapping_add(((328_i64.wrapping_mul((l.v702 as i64))).wrapping_add(100_i64))))]) as i128);
            return Some(1148);
        }
        1148 => {
            l.v209 = ((if ((l.v637.wrapping_add(328_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((((l.v801 as i64).wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = (((((l.v813 as i64).wrapping_add(0_i64)) as u8) as i64), (if (l.v209 as i64) == 0_i64 { 1_i64 } else { 0_i64 }));
            l.v379 = ((if ((l.v637.wrapping_add(329_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            l.v209 = ((if ((l.v637.wrapping_add(330_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v807 = ((l.v637.wrapping_add(326_i64)) as i128);
            let _ = (((l.v772 as i64).wrapping_add(0_i64)), 0_i64);
            l.v380 = ((if (l.v209 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v209 = ((if ((l.v637.wrapping_add(331_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v777 = ((((((l.v777 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as f64);
            l.v811 = ((((((l.v811 as i64) >> 8) << 8) | (((if (l.v209 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64))) as i128);
            l.v209 = ((if ((l.v637.wrapping_add(332_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((((l.v809 as i64).wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = (((((l.v812 as i64).wrapping_add(0_i64)) as u8) as i64), (if (l.v209 as i64) == 0_i64 { 1_i64 } else { 0_i64 }));
            l.v209 = ((if ((l.v637.wrapping_add(333_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v719 = ((l.v637.wrapping_add(327_i64)) as i128);
            l.v778 = ((((((l.v778 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as f64);
            let _ = (((((l.v798 as i64).wrapping_add(0_i64)) as u8) as i64), (if (l.v209 as i64) == 0_i64 { 1_i64 } else { 0_i64 }));
            l.v209 = ((if ((l.v637.wrapping_add(334_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((((l.v810 as i64).wrapping_add(0_i64)) as u8) as i64), 0_i64);
            l.v740 = ((if (l.v209 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v682 = ((if ((l.v637.wrapping_add(335_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v381 = ((l.v637.wrapping_add(336_i64)) as f64);
            l.v779 = ((((((l.v779 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as f64);
            l.v382 = (l.v637.wrapping_add(404_i64));
            l.v383 = ((if ((l.v381 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v382 != 0_i64) { 1149 } else { 1150 });
        }
        1149 => {
            l.v384 = (l.v382.wrapping_add(16_i64));
            return Some(1153);
        }
        1150 => {
            l.v384 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 1151 } else { 1152 });
        }
        1151 => {
            let _ = ((l.v763.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(0_i64)), l.v763);
            let _ = sub_225270(&[0_i64, 1_i64, l.v760, 0_i64, 0_i64]);
            return Some(1152);
        }
        1152 => {
            return Some(1153);
        }
        1153 => {
            l.v708 = (((l.v707 as i64).wrapping_mul(((-0.5_f64).to_bits() as i64))) as f64);
            l.v385 = (l.v384.wrapping_add(28_i64));
            l.v724 = ((l.v383 as i64) != 0_i64);
            return Some(if (l.v385 != 0_i64) { 1154 } else { 1195 });
        }
        1154 => {
            let _ = (((((l.v800 as i64).wrapping_add(0_i64)) as u8) as i64), (l.v379 as i64));
            l.v768 = ((((((l.v768 as i64) >> 8) << 8) | (((l.v380 as i64) as u8) as i64))) as f64);
            l.xd = (l.v384.wrapping_add(29_i64));
            return Some(1155);
        }
        1155 => {
            return Some(if (2_i64 != 0_i64) { 1156 } else { 1193 });
        }
        1156 => {
            l.v386 = (l.v385.wrapping_add(360_i64));
            l.v624 = l.v385;
            l.v692 = (l.v385.wrapping_add(313_i64));
            l.v387 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v692))));
            l.v388 = -1_i64;
            return Some(1157);
        }
        1157 => {
            return Some(if (l.v387 == 0_i64) { 1158 } else { 1160 });
        }
        1158 => {
            l.v388 = l.v692;
            return Some(1188);
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part29(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            l.v389 = (l.v386.wrapping_add(24_i64));
            l.v390 = ((l.v386.wrapping_add(2_i64)) as u64);
            l.v391 = (((l.v390 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v390 as i64) >= 5_i64) { 1161 } else { 1162 });
        }
        1161 => {
            l.v390 = (5_i64 as u64);
            return Some(1162);
        }
        1162 => {
            l.v392 = ((l.v391 as i64).wrapping_neg());
            l.v393 = (memcmp(&[0_i64, (l.v386.wrapping_add(1_i64)), (l.v390 as i64)]) as i32);
            return Some(if ((l.v393 as i64) != 0_i64) { 1163 } else { 1164 });
        }
        1163 => {
            l.v392 = (l.v393 as i64);
            return Some(1164);
        }
        1164 => {
            l.v394 = (((if (l.v392 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v392 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v388 = (l.v388 as i64).wrapping_add(1_i64) as i64;
            l.v387 = (l.v387 as i64).wrapping_sub(24_i64);
            l.v386 = l.v389;
            return Some(if ((l.v394 as i64) == 1_i64) { 1157 } else { 1165 });
        }
        1165 => {
            return Some(if ((l.v394 as i64) == 0_i64) { 1166 } else { 1187 });
        }
        1166 => {
            l.v395 = (32_i64.wrapping_mul(l.v388));
            l.v396 = (l.v624.wrapping_add(l.v395));
            l.v55 = l.a1;
            l.v380 = ((((l.v768 as i64) as u8) as i64) != 0_i64);
            l.v379 = (((((l.v800 as i64).wrapping_add(0_i64)) as u8) as i64) as i8);
            return Some(match (l.v624.wrapping_add(l.v395)) {
                0_i64 => 1168, /* unrecovered variant at 0x685c00 */
                1_i64 => 1170, /* unrecovered variant at 0x685c00 */
                2_i64 => 1172, /* unrecovered variant at 0x685c00 */
                3_i64 => 1180, /* unrecovered variant at 0x685c00 */
                _ => 1183, /* unrecovered default arm at 0x685c00 */
            });
        }
        1167 => {
            return Some(1168);
        }
        1168 => {
            return Some(1196);
        }
        1169 => {
            return Some(1170);
        }
        1170 => {
            l.v400 = ((l.v396.wrapping_add(1_i64)) as i8);
            return Some(1181);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            l.v398 = (l.v396.wrapping_add(1_i64));
            return Some(if (l.v398 != 0_i64) { 1173 } else { 1177 });
        }
        1173 => {
            return Some(if (l.v398 == 1_i64) { 1174 } else { 1175 });
        }
        1174 => {
            l.v399 = ((l.v396.wrapping_add(2_i64)) as f64);
            return Some(1176);
        }
        1175 => {
            l.v399 = ((l.v396.wrapping_add(2_i64)) as f64);
            return Some(1176);
        }
        1176 => {
            return Some(1178);
        }
        1177 => {
            l.v407 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v396.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v399 = (((_mm_unpackhi_pd(&[(l.v407 as i64), (l.v407 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v407 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1178);
        }
        1178 => {
            l.v397 = l.v601;
            l.v679 = ((if ((l.v399 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1198);
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            l.v400 = ((if ((l.v396.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(1181);
        }
        1181 => {
            l.v679 = ((l.v400 as i64) != 0_i64);
            l.v397 = l.v601;
            return Some(1185);
        }
        1182 => {
            return Some(1183);
        }
        1183 => {
            l.v679 = (1_i64 != 0_i64);
            return Some(1194);
        }
        1184 => {
            return Some(1185);
        }
        1185 => {
            return Some(1198);
        }
        1186 => {
            return Some(1187);
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            return Some(if (l.xd != 0_i64) { 1189 } else { 1191 });
        }
        1189 => {
            l.xd = (l.xd as i64).wrapping_sub(1_i64) as i64;
            l.v385 = (l.v624.wrapping_add(((8_i64.wrapping_mul(l.v388)).wrapping_add(632_i64))));
            return Some(1155);
        }
        1190 => {
            return Some(1191);
        }
        1191 => {
            return Some(1193);
        }
        1192 => {
            return Some(1155);
        }
        1193 => {
            l.v679 = (0_i64 != 0_i64);
            return Some(1194);
        }
        1194 => {
            l.v55 = l.a1;
            l.v397 = l.v601;
            l.v380 = ((((l.v768 as i64) as u8) as i64) != 0_i64);
            l.v379 = (((((l.v800 as i64).wrapping_add(0_i64)) as u8) as i64) as i8);
            return Some(1197);
        }
        1195 => {
            return Some(1196);
        }
        1196 => {
            l.v679 = (0_i64 != 0_i64);
            l.v397 = l.v601;
            return Some(1197);
        }
        1197 => {
            return Some(1198);
        }
        1198 => {
            l.v709 = (((l.v708 as i64).wrapping_mul(((0.075_f64).to_bits() as i64))) as f64);
            return Some(if ((l.a2.wrapping_add(192_i64)) != 0_i64) { 1199 } else { 1319 });
        }
        1199 => {
            l.xe = (l.a2.wrapping_add(192_i64));
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | (((if (l.v746 == 1_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            l.v17 = (0_i64 as u64);
            l.v15 = ((if (((l.v637.wrapping_add(507_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) as u64);
            return Some(if ((l.v637.wrapping_add(509_i64)) == 0_i64) { 1200 } else { 1201 });
        }
        _ => None,
    }
}

// split-helper 31/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part30(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            l.v15 = (0_i64 as u64);
            return Some(1201);
        }
        1201 => {
            return Some(if ((l.v55.wrapping_add(11376_i64)) != 0_i64) { 1202 } else { 1203 });
        }
        1202 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(1203);
        }
        1203 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1204 } else { 1206 });
        }
        1204 => {
            return Some(1143);
        }
        1205 => {
            return Some(1206);
        }
        1206 => {
            l.v20 = (l.v55.wrapping_add(11256_i64));
            return Some(if ((l.v20.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1207 } else { 1209 });
        }
        1207 => {
            return Some(1299);
        }
        1208 => {
            return Some(1209);
        }
        1209 => {
            l.v408 = (l.a2.wrapping_add(184_i64));
            l.v409 = ((296_i64.wrapping_mul((l.v17 as i64))).wrapping_add(l.v20));
            l.v410 = (l.v408 as u64);
            l.v411 = ((l.v409.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v411 as i64) > (l.v410 as i64)) { 1210 } else { 1317 });
        }
        1210 => {
            let _ = (((l.v412 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v725 = (((((l.v777 as i64) as u8) as i64) | ((l.v811 as i64) | (((((l.v809 as i64).wrapping_add(0_i64)) as u8) as i64) | (((((l.v812 as i64).wrapping_add(0_i64)) as u8) as i64) | ((((l.v778 as i64) as u8) as i64) | (((((l.v798 as i64).wrapping_add(0_i64)) as u8) as i64) | (((((l.v810 as i64).wrapping_add(0_i64)) as u8) as i64) | ((l.v740 as i64) | (((((l.v801 as i64).wrapping_add(0_i64)) as u8) as i64) | (((((l.v813 as i64).wrapping_add(0_i64)) as u8) as i64) | ((l.v379 as i64) | (((l.v772 as i64).wrapping_add(0_i64)) | ((l.v380 as i64) | (_mm_cvtsi128_si32(&[_mm_or_pd(&[_mm_cmpneq_sd(&[(l.v719 as i64), (l.v412 as i64)]), _mm_cmpneq_sd(&[(l.v807 as i64), (l.v412 as i64)])])]) | ((l.v682 as i64) | ((((l.v779 as i64) as u8) as i64) | (l.v724 as i64))))))))))))))))) as u8);
            l.v413 = ((l.v637.wrapping_add(330_i64)) as i128);
            l.v414 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v413 as i64), (l.v413 as i64)]), 0_i64]) as i128);
            l.v415 = ((l.v637.wrapping_add(331_i64)) as f64);
            l.v416 = (-4625196817309499392_i64 as i128);
            let _ = (((l.v416 as i64).wrapping_add(0_i64)), (((-0.25_f64).to_bits() as i64).wrapping_mul((l.v415 as i64))));
            l.v417 = ((((0.3_f64).to_bits() as i64).wrapping_mul((l.v415 as i64))) as f64);
            l.v418 = (((l.v415 as i64).wrapping_mul(((1.15_f64).to_bits() as i64))) as f64);
            l.v419 = (_mm_unpackhi_pd(&[(l.v767 as i64), (l.v767 as i64)]) as i128);
            let _ = ((l.v420 as i64), (l.v408.wrapping_add(3_i64)));
            let _ = ((l.v421 as i64), (l.v408.wrapping_add(4_i64)));
            l.v422 = ((l.v409.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v410 as i64)))));
            let _ = ((l.v423 as i64), (l.v422.wrapping_add(348_i64)));
            l.v424 = ((l.v408.wrapping_add(3_i64)) as i128);
            l.v683 = (((l.v725 as i64) & (l.v14 as i64)) as i8);
            l.v693 = ((((0.1_f64).to_bits() as i64).wrapping_mul(((l.v413 as i64).wrapping_add(0_i64)))) as f64);
            l.v720 = (((l.v414 as i64).wrapping_add(0_i64)) as f64);
            l.v741 = ((l.v637.wrapping_add(330_i64)) as f64);
            l.v425 = ((l.v15 as i64) as i8);
            return Some(if (((l.v725 as i64) & (l.v14 as i64)) != 0_i64) { 1211 } else { 1212 });
        }
        1211 => {
            l.v755 = (((l.v649 as i64).wrapping_add(((l.v413 as i64).wrapping_add(0_i64)))) as f64);
            l.v421 = (((l.v421 as i64).wrapping_add((((0.1_f64).to_bits() as i64).wrapping_mul(((l.v413 as i64).wrapping_add(0_i64)))))) as f64);
            let _ = ((l.v421 as i64), (l.v421 as i64));
            l.v424 = (_mm_cvtpd_ps(&[_mm_sub_pd(&[_mm_cvtps_pd(&[(l.v424 as i64)]), (l.v414 as i64)])]) as i128);
            return Some(1213);
        }
        1212 => {
            l.v755 = ((l.v649 as i64) as f64);
            return Some(1213);
        }
        1213 => {
            l.v772 = ((l.v424 as i64) as i128);
            l.v800 = ((l.v637.wrapping_add(332_i64)) as i128);
            l.v626 = (((l.v418 as i64).wrapping_add((l.v637.wrapping_add(335_i64)))) as f64);
            l.v811 = ((l.v637.wrapping_add(328_i64)) as i128);
            l.v777 = ((l.v637.wrapping_add(522_i64)) as f64);
            l.v822 = ((l.v637.wrapping_add(1054_i64)) as i128);
            l.v426 = ((l.v637.wrapping_add(4591_i64)) as i8);
            l.v427 = (l.v637.wrapping_add(51_i64));
            l.v638 = ((l.v637.wrapping_add(4598_i64)) as i8);
            l.v778 = ((l.v637.wrapping_add(329_i64)) as f64);
            let _ = (((l.v416 as i64).wrapping_add(0_i64)), (((l.v416 as i64).wrapping_add(0_i64)).wrapping_add((l.v637.wrapping_add(333_i64)))));
            l.v813 = ((l.v416 as i64) as i128);
            l.v798 = ((l.v637.wrapping_add(168_i64)) as i128);
            l.v428 = ((l.v637.wrapping_add(334_i64)) as i128);
            l.v779 = ((l.v417 as i64) as f64);
            let _ = (((l.v428 as i64).wrapping_add(0_i64)), (((l.v428 as i64).wrapping_add(0_i64)).wrapping_add((l.v417 as i64))));
            l.v810 = ((l.v428 as i64) as i128);
            l.v429 = ((l.v637.wrapping_add(327_i64)) as i128);
            let _ = ((l.v429 as i64), ((l.v429 as i64).wrapping_add(((l.v767 as i64).wrapping_add(0_i64)))));
            l.v823 = ((l.v429 as i64) as i128);
            l.v768 = ((l.v637.wrapping_add(519_i64)) as f64);
            l.v809 = ((l.v637.wrapping_add(260_i64)) as i128);
            l.v801 = ((l.v637.wrapping_add(1046_i64)) as i128);
            l.v814 = (((l.v637.wrapping_add(525_i64)).wrapping_add((l.v776 as i64))) as f64);
            let _ = (((l.v419 as i64).wrapping_add(0_i64)), (((l.v419 as i64).wrapping_add(0_i64)).wrapping_add((l.v637.wrapping_add(526_i64)))));
            l.v812 = ((l.v419 as i64) as i128);
            let _ = sub_bb7a10(&[l.v422, (l.v420 as i64), (l.v421 as i64), (l.v423 as i64)]);
            l.v430 = ((l.v755 as i64) as f32);
            let _ = ((l.v422.wrapping_add(328_i64)), ((l.v772 as i64).wrapping_add(0_i64)));
            let _ = ((l.v422.wrapping_add(336_i64)), (l.v430 as i64));
            let _ = ((l.v422.wrapping_add(412_i64)), 1_i64);
            l.v55 = l.a1;
            return Some(if (l.xe == 1_i64) { 1214 } else { 1216 });
        }
        1214 => {
            return Some(1320);
        }
        1215 => {
            return Some(1216);
        }
        1216 => {
            l.v209 = ((if (l.v427 == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v431 = (1_i64 as i8);
            return Some(if (!((l.v209 as i64) != 0_i64)) { 1217 } else { 1218 });
        }
        1217 => {
            l.v431 = ((l.v425 as i64) as i8);
            return Some(1218);
        }
        1218 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.a1.wrapping_add(11376_i64)) != 0_i64) { 1219 } else { 1220 });
        }
        1219 => {
            l.v17 = ((l.a1.wrapping_add(11380_i64)) as u64);
            return Some(1220);
        }
        1220 => {
            l.v18 = ((l.a1.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1221 } else { 1223 });
        }
        1221 => {
            return Some(1143);
        }
        1222 => {
            return Some(1223);
        }
        1223 => {
            l.v20 = (l.a1.wrapping_add(11256_i64));
            return Some(if ((l.v20.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1224 } else { 1226 });
        }
        1224 => {
            return Some(1299);
        }
        1225 => {
            return Some(1226);
        }
        1226 => {
            l.v432 = ((296_i64.wrapping_mul((l.v17 as i64))).wrapping_add(l.v20));
            l.v410 = ((l.v408.wrapping_add(9_i64)) as u64);
            l.v411 = ((l.v432.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v411 as i64) > (l.v410 as i64)) { 1227 } else { 1316 });
        }
        1227 => {
            l.v433 = ((l.v408.wrapping_add(6_i64)) as i128);
            l.v434 = ((l.v408.wrapping_add(15_i64)) as i128);
            l.v435 = (((l.v408.wrapping_add(14_i64)).wrapping_add((((((0.12_f64).to_bits() as i64).wrapping_mul((l.v689 as i64))).wrapping_sub((l.v709 as i64))).wrapping_add((((0.2_f64).to_bits() as i64).wrapping_mul((l.v805 as i64))))))) as f64);
            return Some(if ((l.v746 & 1_i64) == 0_i64) { 1228 } else { 1230 });
        }
        1228 => {
            l.v441 = (((l.v649 as i64).wrapping_neg()) as f64);
            return Some(1258);
        }
        1229 => {
            return Some(1230);
        }
        1230 => {
            l.v436 = (_mm_cvtps_pd(&[(l.v433 as i64)]) as i128);
            l.v437 = (_mm_cvtps_pd(&[(l.v434 as i64)]) as i128);
            return Some(if ((l.v426 as i64) != 0_i64) { 1231 } else { 1301 });
        }
        1231 => {
            l.v438 = (0_i64 as i128);
            l.v14 = ((l.v775 as i64) as u64);
            l.v15 = ((l.v770 as i64) as u64);
            return Some(if (((l.v773 as i64) < ((1.0_f64).to_bits() as i64)) && ((l.v397.wrapping_add(2673_i64)) != 0_i64)) { 1232 } else { 1246 });
        }
        1232 => {
            let _ = (((l.v439 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v438 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub((l.v773 as i64))));
            l.v440 = (_mm_andn_pd(&[_mm_cmpneq_sd(&[(l.v802 as i64), (l.v439 as i64)]), (l.v438 as i64)]) as i128);
            l.v441 = (((((1.8_f64).to_bits() as i64).wrapping_mul(((l.v440 as i64).wrapping_add(0_i64)))).wrapping_sub((l.v649 as i64))) as f64);
            l.v442 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v440 as i64), (l.v440 as i64)]), 0_i64]) as i128);
            l.v435 = (((l.v435 as i64).wrapping_sub((((l.v440 as i64).wrapping_add(0_i64)).wrapping_mul(((1.3_f64).to_bits() as i64))))) as f64);
            l.v443 = (_mm_add_pd(&[(l.v437 as i64), (l.v442 as i64)]) as i128);
            l.v444 = (_mm_add_pd(&[_mm_unpacklo_pd(&[(l.v442 as i64), (l.v440 as i64)]), (l.v436 as i64)]) as i128);
            l.v445 = ((l.v443 as i64) as i128);
            return Some(if ((l.v432.wrapping_add(8_i64)) <= (l.v775 as i64)) { 1233 } else { 1235 });
        }
        1233 => {
            return Some(1257);
        }
        1234 => {
            return Some(1235);
        }
        1235 => {
            return Some(1236);
        }
        1236 => {
            return Some(if (((l.v432.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v14 as i64))))) == (l.v15 as i64)) { 1237 } else { 1244 });
        }
        1237 => {
            return Some(if ((l.v411 as i64) <= (l.v14 as i64)) { 1238 } else { 1239 });
        }
        1238 => {
            let _ = sub_172658(&[(l.v14 as i64), (l.v411 as i64), 0_i64]);
            return Some(1239);
        }
        1239 => {
            l.v450 = (l.v432.wrapping_add(4_i64));
            return Some(if ((l.v450.wrapping_add(((432_i64.wrapping_mul((l.v14 as i64))).wrapping_add(416_i64)))) == 1_i64) { 1240 } else { 1243 });
        }
        _ => None,
    }
}

// split-helper 32/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part31(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            l.v451 = ((432_i64.wrapping_mul((l.v14 as i64))).wrapping_add(l.v450));
            let _ = ((l.v452 as i64), (l.v799 as i64));
            l.v798 = ((l.v444 as i64) as i128);
            let _ = ((l.v453 as i64), (l.v451.wrapping_add(340_i64)));
            l.v454 = (_mm_movehl_ps(&[(l.v799 as i64), (l.v799 as i64)]) as f64);
            let _ = ((l.v454 as i64), (l.v454 as i64));
            l.v627 = ((l.v441 as i64) as f64);
            l.v726 = ((l.v435 as i64) as f64);
            l.v801 = ((l.v445 as i64) as i128);
            let _ = sub_bb7a10(&[l.v451, (l.v453 as i64), (l.v452 as i64), (l.v454 as i64)]);
            let _ = (((l.v445 as i64).wrapping_add(0_i64)), ((l.v801 as i64).wrapping_add(0_i64)));
            l.v444 = ((l.v798 as i64) as i128);
            l.v435 = ((l.v726 as i64) as f64);
            l.v441 = ((l.v627 as i64) as f64);
            l.v455 = ((l.v776 as i64) as f32);
            let _ = ((l.v451.wrapping_add(328_i64)), ((l.v767 as i64).wrapping_add(0_i64)));
            let _ = ((l.v451.wrapping_add(336_i64)), (l.v455 as i64));
            let _ = ((l.v451.wrapping_add(412_i64)), 1_i64);
            let _ = ((l.v451.wrapping_add(405_i64)), (l.v431 as i64));
            l.v18 = ((l.a1.wrapping_add(11264_i64)) as u64);
            l.v17 = (0_i64 as u64);
            return Some(if ((l.a1.wrapping_add(11376_i64)) != 0_i64) { 1241 } else { 1242 });
        }
        1241 => {
            l.v17 = ((l.a1.wrapping_add(11380_i64)) as u64);
            return Some(1242);
        }
        1242 => {
            return Some(1243);
        }
        1243 => {
            return Some(1244);
        }
        1244 => {
            return Some(1257);
        }
        1245 => {
            return Some(1246);
        }
        1246 => {
            l.v446 = ((l.v798 as i64) as i128);
            return Some(if ((l.v638 as i64) != 0_i64) { 1247 } else { 1300 });
        }
        1247 => {
            l.v441 = (((l.v777 as i64).wrapping_sub((l.v649 as i64))) as f64);
            l.v435 = (((l.v435 as i64).wrapping_sub((l.v768 as i64))) as f64);
            l.v447 = (_mm_sub_pd(&[(l.v436 as i64), (l.v809 as i64)]) as i128);
            l.v445 = (_mm_add_pd(&[(l.v801 as i64), (l.v437 as i64)]) as i128);
            return Some(if (!((l.v679 as i64) != 0_i64)) { 1248 } else { 1253 });
        }
        1248 => {
            l.v799 = (_mm_add_pd(&[(l.v799 as i64), (l.v822 as i64)]) as i128);
            l.v767 = (_mm_unpacklo_pd(&[(l.v767 as i64), (l.v812 as i64)]) as i128);
            l.v776 = ((l.v814 as i64) as f64);
            l.v444 = ((l.v447 as i64) as i128);
            return Some(if ((l.v432.wrapping_add(8_i64)) <= (l.v775 as i64)) { 1249 } else { 1251 });
        }
        1249 => {
            return Some(1257);
        }
        1250 => {
            return Some(1251);
        }
        1251 => {
            return Some(1236);
        }
        1252 => {
            return Some(1253);
        }
        1253 => {
            l.v444 = ((l.v447 as i64) as i128);
            return Some(if ((l.v432.wrapping_add(8_i64)) > (l.v775 as i64)) { 1254 } else { 1256 });
        }
        1254 => {
            return Some(1236);
        }
        1255 => {
            return Some(1256);
        }
        1256 => {
            return Some(1257);
        }
        1257 => {
            l.v433 = (_mm_cvtpd_ps(&[(l.v444 as i64)]) as i128);
            let _ = ((l.v434 as i64), ((l.v445 as i64).wrapping_add(0_i64)));
            return Some(1258);
        }
        1258 => {
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1259 } else { 1261 });
        }
        1259 => {
            return Some(1143);
        }
        1260 => {
            return Some(1261);
        }
        1261 => {
            l.v456 = (l.a1.wrapping_add(11256_i64));
            l.v20 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v456.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) != -1_i64) { 1262 } else { 1298 });
        }
        1262 => {
            l.v628 = ((l.v441 as i64) as f64);
            l.v457 = (l.v20.wrapping_add(l.v456));
            l.v458 = ((l.v457.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v458 as i64) <= (l.v410 as i64)) { 1263 } else { 1265 });
        }
        1263 => {
            return Some(1264);
        }
        1264 => {
            let _ = sub_172658(&[(l.v410 as i64), (l.v458 as i64), 0_i64]);
            return Some(1265);
        }
        1265 => {
            l.v459 = (l.v457.wrapping_add(32_i64));
            l.v460 = (432_i64.wrapping_mul((l.v410 as i64)));
            let _ = ((l.v461 as i64), (l.v435 as i64));
            let _ = sub_bb7a10(&[(l.v459.wrapping_add((432_i64.wrapping_mul((l.v410 as i64))))), (l.v433 as i64), _mm_shuffle_ps(&[(l.v433 as i64), (l.v433 as i64), 85_i64]), (l.v461 as i64)]);
            l.v462 = ((l.v628 as i64) as f32);
            let _ = ((l.v459.wrapping_add((l.v460.wrapping_add(328_i64)))), ((l.v434 as i64).wrapping_add(0_i64)));
            let _ = ((l.v459.wrapping_add((l.v460.wrapping_add(336_i64)))), (l.v462 as i64));
            let _ = ((l.v459.wrapping_add((l.v460.wrapping_add(412_i64)))), 1_i64);
            l.v55 = l.a1;
            return Some(if (l.xe != 2_i64) { 1266 } else { 1296 });
        }
        1266 => {
            l.v742 = (((l.v741 as i64).wrapping_sub((l.v649 as i64))) as f64);
            l.v463 = ((36_i64.wrapping_mul(l.xe)).wrapping_sub(72_i64));
            l.v464 = (0_i64 as u64);
            return Some(1267);
        }
        1267 => {
            return Some(if true { 1268 } else { 1295 });
        }
        1268 => {
            l.v17 = ((l.v55.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v55.wrapping_add(11376_i64)) == 0_i64) { 1269 } else { 1270 });
        }
        1269 => {
            l.v17 = (0_i64 as u64);
            return Some(1270);
        }
        1270 => {
            l.v18 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1271 } else { 1273 });
        }
        1271 => {
            return Some(1143);
        }
        1272 => {
            return Some(1273);
        }
        1273 => {
            l.v20 = (l.v55.wrapping_add(11256_i64));
            l.v465 = (296_i64.wrapping_mul((l.v17 as i64)));
            return Some(if ((l.v20.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1274 } else { 1276 });
        }
        1274 => {
            return Some(1299);
        }
        1275 => {
            return Some(1276);
        }
        1276 => {
            l.v20 = (l.v20 as i64).wrapping_add(l.v465);
            l.v410 = ((l.v408.wrapping_add((({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v464 as i64).wrapping_div(_d) } }).wrapping_add(18_i64)))) as u64);
            l.v411 = ((l.v20.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v411 as i64) <= (l.v410 as i64)) { 1277 } else { 1279 });
        }
        1277 => {
            return Some(1318);
        }
        1278 => {
            return Some(1279);
        }
        1279 => {
            let _ = ((l.v466 as i64), (l.v408.wrapping_add((({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v464 as i64).wrapping_div(_d) } }).wrapping_add(22_i64)))));
            l.v467 = ((l.v408.wrapping_add((({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v464 as i64).wrapping_div(_d) } }).wrapping_add(24_i64)))) as f64);
            return Some(if ((l.v683 as i64) != 0_i64) { 1280 } else { 1281 });
        }
        _ => None,
    }
}

// split-helper 33/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part32(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            l.v466 = ((((l.v466 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v466 as i64), ((l.v466 as i64).wrapping_add((l.v693 as i64))));
            l.v467 = (((l.v467 as i64).wrapping_sub((l.v720 as i64))) as f64);
            l.v468 = ((l.v742 as i64) as f64);
            return Some(1282);
        }
        1281 => {
            l.v468 = (((l.v649 as i64).wrapping_neg()) as f64);
            return Some(1282);
        }
        1282 => {
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1283 } else { 1285 });
        }
        1283 => {
            return Some(1143);
        }
        1284 => {
            return Some(1285);
        }
        1285 => {
            l.v469 = (l.a1.wrapping_add(11256_i64));
            return Some(if ((l.v469.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) == -1_i64) { 1286 } else { 1288 });
        }
        1286 => {
            return Some(1299);
        }
        1287 => {
            return Some(1288);
        }
        1288 => {
            l.xf = ((l.v468 as i64) as f64);
            l.v629 = ((l.v467 as i64) as f64);
            l.v470 = (l.v465.wrapping_add(l.v469));
            l.v458 = ((l.v470.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v458 as i64) <= (l.v410 as i64)) { 1289 } else { 1291 });
        }
        1289 => {
            return Some(1264);
        }
        1290 => {
            return Some(1291);
        }
        1291 => {
            l.v471 = (432_i64.wrapping_mul((l.v410 as i64)));
            l.v472 = (l.v470.wrapping_add(32_i64));
            let _ = sub_bb7a10(&[(l.v471.wrapping_add(l.v472)), (l.v408.wrapping_add((({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v464 as i64).wrapping_div(_d) } }).wrapping_add(21_i64)))), (l.v466 as i64), ((l.v20.wrapping_add(32_i64)).wrapping_add((l.v471.wrapping_add(348_i64))))]);
            l.v473 = ((l.xf as i64) as f32);
            let _ = ((l.v472.wrapping_add((l.v471.wrapping_add(328_i64)))), (l.v629 as i64));
            let _ = ((l.v472.wrapping_add((l.v471.wrapping_add(336_i64)))), (l.v473 as i64));
            let _ = ((l.v472.wrapping_add((l.v471.wrapping_add(412_i64)))), 1_i64);
            l.v464 = ((l.v464 as i64).wrapping_add(36_i64) as u64);
            l.v55 = l.a1;
            l.v397 = l.v601;
            return Some(if (l.v463 == (l.v464 as i64)) { 1292 } else { 1294 });
        }
        1292 => {
            return Some(1320);
        }
        1293 => {
            return Some(1294);
        }
        1294 => {
            return Some(1267);
        }
        1295 => {
            return Some(1296);
        }
        1296 => {
            return Some(1320);
        }
        1297 => {
            return Some(1298);
        }
        1298 => {
            return Some(1299);
        }
        1299 => {
            let _ = sub_172730(&[0_i64, 5_i64, 0_i64, l.v20, (l.v14 as i64), (l.v15 as i64)]);
            return Some(1300);
        }
        1300 => {
            return Some(1302);
        }
        1301 => {
            l.v431 = (0_i64 as i8);
            l.v14 = ((l.v775 as i64) as u64);
            l.v15 = ((l.v770 as i64) as u64);
            l.v446 = ((l.v798 as i64) as i128);
            return Some(1302);
        }
        1302 => {
            return Some(if (((l.v725 as i64) & 1_i64) != 0_i64) { 1303 } else { 1310 });
        }
        1303 => {
            l.v441 = (((l.v626 as i64).wrapping_sub((l.v649 as i64))) as f64);
            let _ = (((l.v448 as i64).wrapping_add(1_i64)), ((l.v811 as i64).wrapping_add(1_i64)));
            let _ = (((l.v448 as i64).wrapping_add(0_i64)), ((l.v811 as i64).wrapping_sub((l.v779 as i64))));
            l.v435 = (((l.v435 as i64).wrapping_add((l.v778 as i64))) as f64);
            l.v444 = (_mm_add_pd(&[_mm_unpacklo_pd(&[(l.v446 as i64), (l.v813 as i64)]), (l.v436 as i64)]) as i128);
            l.v445 = (_mm_add_pd(&[_mm_unpacklo_pd(&[(l.v810 as i64), (l.v448 as i64)]), (l.v437 as i64)]) as i128);
            return Some(if (!((l.v679 as i64) != 0_i64)) { 1304 } else { 1309 });
        }
        1304 => {
            l.v799 = (_mm_add_pd(&[(l.v799 as i64), _mm_unpacklo_pd(&[(l.v800 as i64), (l.v807 as i64)])]) as i128);
            let _ = (((l.v449 as i64).wrapping_add(1_i64)), ((l.v767 as i64).wrapping_add(1_i64)));
            let _ = (((l.v449 as i64).wrapping_add(0_i64)), (l.v823 as i64));
            l.v767 = ((l.v449 as i64) as i128);
            return Some(if ((l.v432.wrapping_add(8_i64)) > (l.v14 as i64)) { 1305 } else { 1307 });
        }
        1305 => {
            return Some(1236);
        }
        1306 => {
            return Some(1307);
        }
        1307 => {
            return Some(1257);
        }
        1308 => {
            return Some(1309);
        }
        1309 => {
            return Some(1311);
        }
        1310 => {
            l.v441 = (((l.v649 as i64).wrapping_neg()) as f64);
            l.v445 = ((l.v437 as i64) as i128);
            l.v444 = ((l.v436 as i64) as i128);
            return Some(1311);
        }
        1311 => {
            return Some(if ((l.v432.wrapping_add(8_i64)) <= (l.v14 as i64)) { 1312 } else { 1314 });
        }
        1312 => {
            return Some(1257);
        }
        1313 => {
            return Some(1314);
        }
        1314 => {
            return Some(1236);
        }
        1315 => {
            return Some(1316);
        }
        1316 => {
            return Some(1317);
        }
        1317 => {
            return Some(1318);
        }
        1318 => {
            let _ = sub_172658(&[(l.v410 as i64), (l.v411 as i64), 0_i64]);
            return Some(1319);
        }
        1319 => {
            return Some(1320);
        }
        _ => None,
    }
}

// split-helper 34/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part33(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            return Some(if ((l.v702 as i64) >= (l.v700 as i64)) { 1321 } else { 1323 });
        }
        1321 => {
            return None;
        }
        1322 => {
            return Some(1323);
        }
        1323 => {
            l.v474 = (l.a2.wrapping_add(208_i64));
            l.v475 = (l.v474.wrapping_add((328_i64.wrapping_mul((l.v702 as i64)))));
            l.v684 = ((l.v475.wrapping_add(312_i64)) as u64);
            l.v721 = (l.v475.wrapping_add(316_i64));
            l.v476 = l.v637;
            return Some(if (((l.v397.wrapping_add(261_i64)) != -1_i64) && (((l.v758 as i64) != 0_i64) && (((l.v474.wrapping_add(((328_i64.wrapping_mul((l.v702 as i64))).wrapping_add(48_i64)))) & 1_i64) != 0_i64))) { 1324 } else { 1353 });
        }
        1324 => {
            l.v257 = ((l.v475.wrapping_add(52_i64)) as u64);
            l.v477 = ((l.v475.wrapping_add(60_i64)) as u64);
            l.v478 = (l.v55.wrapping_add(11256_i64));
            l.v479 = ((l.v55.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v479 as i64) <= (l.v477 as i64)) { 1325 } else { 1329 });
        }
        1325 => {
            return Some(if ((l.v479 as i64) == 0_i64) { 1326 } else { 1328 });
        }
        1326 => {
            return Some(1354);
        }
        1327 => {
            return Some(1328);
        }
        1328 => {
            return Some(1345);
        }
        1329 => {
            return Some(if (((l.v478.wrapping_add((296_i64.wrapping_mul((l.v477 as i64))))) != -1_i64) && ((l.v478.wrapping_add(((296_i64.wrapping_mul((l.v477 as i64))).wrapping_add(288_i64)))) == (l.v477 as i64))) { 1330 } else { 1344 });
        }
        1330 => {
            return Some(1331);
        }
        1331 => {
            return Some(if ((l.v477 as i64) < (l.v479 as i64)) { 1332 } else { 1342 });
        }
        1332 => {
            l.v482 = (296_i64.wrapping_mul((l.v477 as i64)));
            return Some(if ((l.v478.wrapping_add(l.v482)) != -1_i64) { 1333 } else { 1341 });
        }
        1333 => {
            l.v483 = (l.v482.wrapping_add(l.v478));
            return Some(if (((l.v483.wrapping_add(8_i64)) > (l.v257 as i64)) && (((l.v483.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v257 as i64))))) == (l.v475.wrapping_add(56_i64)))) { 1334 } else { 1340 });
        }
        1334 => {
            l.v271 = ((l.v483.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v271 as i64) <= (l.v257 as i64)) { 1335 } else { 1337 });
        }
        1335 => {
            return Some(1027);
        }
        1336 => {
            return Some(1337);
        }
        1337 => {
            l.v484 = (l.v483.wrapping_add(4_i64));
            return Some(if ((l.v484.wrapping_add(((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(416_i64)))) == 1_i64) { 1338 } else { 1339 });
        }
        1338 => {
            let _ = ((l.v485 as i64), (((l.v397.wrapping_add(264_i64)).wrapping_mul((l.v637.wrapping_add(549_i64)))).wrapping_add(((((0.1_f64).to_bits() as i64).wrapping_mul((l.v689 as i64))).wrapping_add((((l.v637.wrapping_add(539_i64)).wrapping_mul(((-1.8_f64).to_bits() as i64))).wrapping_add((((l.v637.wrapping_add(503_i64)).wrapping_mul(((2.8_f64).to_bits() as i64))).wrapping_add(((((l.v709 as i64).wrapping_mul(((3.0_f64).to_bits() as i64))).wrapping_sub(((l.v637.wrapping_add(534_i64)).wrapping_sub((((3.0_f64).to_bits() as i64).wrapping_mul((l.v637.wrapping_add(532_i64)))))))).wrapping_add((l.v766 as i64))))))))))));
            l.v486 = l.v475;
            let _ = sub_bb7a10(&[((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(l.v484)), ((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add((l.v484.wrapping_add(340_i64)))), (l.v485 as i64), ((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add((l.v484.wrapping_add(348_i64))))]);
            l.v475 = l.v486;
            return Some(1339);
        }
        1339 => {
            return Some(1340);
        }
        1340 => {
            return Some(1341);
        }
        1341 => {
            return Some(1342);
        }
        1342 => {
            return Some(1354);
        }
        1343 => {
            return Some(1344);
        }
        1344 => {
            return Some(1345);
        }
        1345 => {
            l.v480 = (0_i64 as u64);
            l.v481 = 0_i64;
            return Some(1346);
        }
        1346 => {
            return Some(if (((l.v478.wrapping_add(l.v481)) == -1_i64) || ((l.v478.wrapping_add((l.v481.wrapping_add(288_i64)))) != (l.v477 as i64))) { 1347 } else { 1351 });
        }
        1347 => {
            l.v480 = (l.v480 as i64).wrapping_add(1_i64) as u64;
            l.v481 = (l.v481 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v479 as i64))) == l.v481) { 1348 } else { 1350 });
        }
        1348 => {
            return Some(1354);
        }
        1349 => {
            return Some(1350);
        }
        1350 => {
            return Some(1346);
        }
        1351 => {
            l.v477 = ((l.v480 as i64) as u64);
            return Some(1331);
        }
        1352 => {
            return Some(1353);
        }
        1353 => {
            return Some(1354);
        }
        1354 => {
            return Some(if ((l.v685 as i64) != 0_i64) { 1355 } else { 1356 });
        }
        1355 => {
            l.v727 = (((l.v397.wrapping_add(310_i64)).wrapping_mul((l.v736 as i64))) as f64);
            l.v610 = (((l.v607 as i64).wrapping_mul((l.v397.wrapping_add(311_i64)))) as f64);
            l.v487 = (((l.v771 as i64).wrapping_add(0_i64)) as f64);
            return Some(1357);
        }
        1356 => {
            l.v727 = ((l.v397.wrapping_add(310_i64)) as f64);
            l.v610 = ((l.v397.wrapping_add(311_i64)) as f64);
            l.v487 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(1357);
        }
        1357 => {
            l.v488 = ((l.v397.wrapping_add(57_i64)) as f64);
            return Some(if ((l.v488 as i64) == ((0.0_f64).to_bits() as i64)) { 1358 } else { 1359 });
        }
        1358 => {
            l.v488 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(1359);
        }
        1359 => {
            return Some(if ((l.v397.wrapping_add(448_i64)) == 0_i64) { 1360 } else { 1361 });
        }
        _ => None,
    }
}

// split-helper 35/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part34(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let cos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            l.v488 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(1361);
        }
        1361 => {
            l.v489 = ((((-1.5_f64).to_bits() as i64).wrapping_mul((l.v709 as i64))) as f64);
            l.v756 = l.v475;
            l.v737 = ((l.v488 as i64) as f64);
            l.v686 = ((l.v397.wrapping_add(105_i64)) as f64);
            return Some(if ((l.v729 as i64) != 0_i64) { 1362 } else { 1363 });
        }
        1362 => {
            l.v489 = (((l.v489 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))) as f64);
            return Some(1363);
        }
        1363 => {
            l.v747 = ((l.v489 as i64) as f64);
            let _ = (((l.v802 as i64).wrapping_add(0_i64)), (l.v637.wrapping_add(532_i64)));
            l.v743 = ((l.v637.wrapping_add(542_i64)) as f64);
            l.v730 = ((l.v637.wrapping_add(534_i64)) as f64);
            l.v703 = ((l.v637.wrapping_add(518_i64)) as f64);
            let _ = (((l.v771 as i64).wrapping_add(0_i64)), ((l.v487 as i64).wrapping_mul((l.v397.wrapping_add(312_i64)))));
            l.v701 = ((l.v637.wrapping_add(537_i64)) as f64);
            let _ = (((l.v490 as i64).wrapping_add(0_i64)), cos(&[(l.v701 as i64)]));
            l.v491 = ((l.v686 as i64) as f64);
            return Some(if ((l.v686 as i64) == ((0.0_f64).to_bits() as i64)) { 1364 } else { 1365 });
        }
        1364 => {
            l.v491 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1365);
        }
        1365 => {
            return Some(if ((l.v397.wrapping_add(832_i64)) == 0_i64) { 1366 } else { 1367 });
        }
        1366 => {
            l.v491 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1367);
        }
        1367 => {
            l.v492 = (l.v665.wrapping_add(224_i64));
            l.xg = l.v492;
            l.v687 = ((l.v491 as i64) as f64);
            l.v773 = (((l.v490 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v492 != 0_i64) { 1368 } else { 1419 });
        }
        1368 => {
            l.v662 = (l.v665.wrapping_add(232_i64));
            return Some(1369);
        }
        1369 => {
            l.v493 = (l.v492.wrapping_add(360_i64));
            l.v630 = l.v492;
            l.v694 = (l.v492.wrapping_add(626_i64));
            l.v494 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v694))));
            l.v495 = -1_i64;
            return Some(1370);
        }
        1370 => {
            return Some(if (l.v494 != 0_i64) { 1371 } else { 1417 });
        }
        1371 => {
            l.v496 = (l.v493.wrapping_add(24_i64));
            l.v497 = ((l.v493.wrapping_add(16_i64)) as u64);
            l.v498 = (((l.v497 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v497 as i64) >= 7_i64) { 1372 } else { 1373 });
        }
        1372 => {
            l.v497 = (7_i64 as u64);
            return Some(1373);
        }
        1373 => {
            l.v499 = ((l.v498 as i64).wrapping_neg());
            l.v500 = (memcmp(&[0_i64, (l.v493.wrapping_add(8_i64)), (l.v497 as i64)]) as i32);
            return Some(if ((l.v500 as i64) != 0_i64) { 1374 } else { 1375 });
        }
        1374 => {
            l.v499 = (l.v500 as i64);
            return Some(1375);
        }
        1375 => {
            l.v501 = (((if (l.v499 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v499 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v495 = (l.v495 as i64).wrapping_add(1_i64) as i64;
            l.v494 = (l.v494 as i64).wrapping_sub(24_i64);
            l.v493 = l.v496;
            return Some(if ((l.v501 as i64) != 1_i64) { 1376 } else { 1416 });
        }
        1376 => {
            return Some(if ((l.v501 as i64) == 0_i64) { 1377 } else { 1410 });
        }
        1377 => {
            l.v502 = (32_i64.wrapping_mul(l.v495));
            return Some(if ((l.v630.wrapping_add(l.v502)) == 2_i64) { 1378 } else { 1391 });
        }
        1378 => {
            l.v503 = (l.v502.wrapping_add(l.v630));
            l.v504 = (l.v502.wrapping_add((l.v630.wrapping_add(8_i64))));
            l.v55 = l.a1;
            l.v476 = l.v637;
            return Some(if (l.v504 != 2_i64) { 1379 } else { 1390 });
        }
        1379 => {
            l.v397 = l.v601;
            return Some(if (l.v504 == 1_i64) { 1380 } else { 1384 });
        }
        1380 => {
            let _ = (((l.v490 as i64).wrapping_add(0_i64)), (l.v503.wrapping_add(16_i64)));
            l.v505 = (1_i64 as i8);
            l.v506 = ((l.v601.wrapping_add(107_i64)) as f64);
            let _ = (((l.v507 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v506 as i64) == ((0.0_f64).to_bits() as i64)) { 1381 } else { 1383 });
        }
        1381 => {
            return Some(1397);
        }
        1382 => {
            return Some(1383);
        }
        1383 => {
            return Some(1388);
        }
        1384 => {
            l.v508 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v503.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v490 = (_mm_unpackhi_pd(&[(l.v508 as i64), (l.v508 as i64)]) as i128);
            let _ = (((l.v490 as i64).wrapping_add(0_i64)), (((l.v490 as i64).wrapping_add(0_i64)).wrapping_add(((l.v508 as i64).wrapping_add(0_i64)))));
            l.v505 = (1_i64 as i8);
            l.v506 = ((l.v601.wrapping_add(107_i64)) as f64);
            let _ = (((l.v507 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v506 as i64) == ((0.0_f64).to_bits() as i64)) { 1385 } else { 1387 });
        }
        1385 => {
            return Some(1397);
        }
        1386 => {
            return Some(1387);
        }
        1387 => {
            return Some(1388);
        }
        1388 => {
            return Some(1423);
        }
        1389 => {
            return Some(1390);
        }
        1390 => {
            l.v490 = ((l.v503.wrapping_add(16_i64)) as i128);
            l.v505 = (1_i64 as i8);
            return Some(1392);
        }
        1391 => {
            l.v505 = (0_i64 as i8);
            l.v55 = l.a1;
            l.v476 = l.v637;
            return Some(1392);
        }
        1392 => {
            return Some(1393);
        }
        1393 => {
            l.v397 = l.v601;
            l.v506 = ((l.v601.wrapping_add(107_i64)) as f64);
            let _ = (((l.v507 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v506 as i64) != ((0.0_f64).to_bits() as i64)) { 1394 } else { 1396 });
        }
        1394 => {
            return Some(1423);
        }
        1395 => {
            return Some(1396);
        }
        1396 => {
            return Some(1397);
        }
        1397 => {
            l.v506 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v397.wrapping_add(848_i64)) != 0_i64) { 1398 } else { 1400 });
        }
        1398 => {
            return Some(1427);
        }
        1399 => {
            return Some(1400);
        }
        _ => None,
    }
}

// split-helper 36/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part35(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            return Some(1401);
        }
        1401 => {
            l.v506 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v505 as i64) != 0_i64) { 1402 } else { 1404 });
        }
        1402 => {
            return Some(1431);
        }
        1403 => {
            return Some(1404);
        }
        1404 => {
            return Some(1405);
        }
        1405 => {
            l.v510 = ((l.v397.wrapping_add(47_i64)) as f64);
            return Some(if ((l.v510 as i64) == ((0.0_f64).to_bits() as i64)) { 1406 } else { 1408 });
        }
        1406 => {
            return Some(1433);
        }
        1407 => {
            return Some(1408);
        }
        1408 => {
            return Some(1435);
        }
        1409 => {
            return Some(1410);
        }
        1410 => {
            return Some(1411);
        }
        1411 => {
            l.v476 = l.v637;
            return Some(if (l.v662 != 0_i64) { 1412 } else { 1414 });
        }
        1412 => {
            l.v662 = (l.v662 as i64).wrapping_sub(1_i64) as i64;
            l.v492 = (l.v630.wrapping_add(((8_i64.wrapping_mul(l.v495)).wrapping_add(632_i64))));
            return Some(1369);
        }
        1413 => {
            return Some(1414);
        }
        1414 => {
            l.v505 = (0_i64 as i8);
            l.v55 = l.a1;
            return Some(1393);
        }
        1415 => {
            return Some(1416);
        }
        1416 => {
            return Some(1370);
        }
        1417 => {
            l.v495 = l.v694;
            return Some(1411);
        }
        1418 => {
            return Some(1419);
        }
        1419 => {
            l.v505 = (0_i64 as i8);
            l.v506 = ((l.v397.wrapping_add(107_i64)) as f64);
            let _ = (((l.v507 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v506 as i64) == ((0.0_f64).to_bits() as i64)) { 1420 } else { 1422 });
        }
        1420 => {
            return Some(1397);
        }
        1421 => {
            return Some(1422);
        }
        1422 => {
            return Some(1423);
        }
        1423 => {
            return Some(if ((l.v397.wrapping_add(848_i64)) == 0_i64) { 1424 } else { 1426 });
        }
        1424 => {
            return Some(1401);
        }
        1425 => {
            return Some(1426);
        }
        1426 => {
            return Some(1427);
        }
        1427 => {
            return Some(if ((l.v505 as i64) == 0_i64) { 1428 } else { 1430 });
        }
        1428 => {
            return Some(1405);
        }
        1429 => {
            return Some(1430);
        }
        1430 => {
            return Some(1431);
        }
        1431 => {
            l.v509 = ((_mm_cmpneq_sd(&[(l.v490 as i64), (l.v507 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v506 as i64), (((l.v509 as i64) & ((l.v490 as i64).wrapping_add(0_i64))) | ((!(l.v509 as i64)) & (l.v506 as i64))));
            l.v510 = ((l.v397.wrapping_add(47_i64)) as f64);
            return Some(if ((l.v510 as i64) == ((0.0_f64).to_bits() as i64)) { 1432 } else { 1434 });
        }
        1432 => {
            return Some(1433);
        }
        1433 => {
            l.v510 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1434);
        }
        1434 => {
            return Some(1435);
        }
        1435 => {
            l.v631 = ((((-0.88_f64).to_bits() as i64).wrapping_mul((l.v672 as i64))) as f64);
            l.v673 = (((l.v672 as i64).wrapping_mul(((-0.8200000000000001_f64).to_bits() as i64))) as f64);
            l.v511 = ((l.v397.wrapping_add(41_i64)) as f64);
            return Some(if ((l.v397.wrapping_add(368_i64)) == 0_i64) { 1436 } else { 1437 });
        }
        1436 => {
            l.v510 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1437);
        }
        1437 => {
            l.v632 = (((l.v631 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v764 = (((l.v764 as i64).wrapping_mul((l.v748 as i64))) as f64);
            l.v674 = (((l.v673 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v511 as i64) == ((0.0_f64).to_bits() as i64)) { 1438 } else { 1439 });
        }
        1438 => {
            l.v511 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1439);
        }
        1439 => {
            l.v633 = (((l.v632 as i64).wrapping_mul(((1.75_f64).to_bits() as i64))) as f64);
            l.v512 = (((((-0.45_f64).to_bits() as i64).wrapping_mul((l.v748 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v663 = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.v764 as i64))) as f64);
            l.v675 = (((l.v674 as i64).wrapping_mul(((1.2_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v397.wrapping_add(320_i64)) == 0_i64) { 1440 } else { 1441 });
        }
        _ => None,
    }
}

// split-helper 37/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part36(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpgt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sin = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            l.v511 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1441);
        }
        1441 => {
            l.v634 = (((l.v633 as i64).wrapping_mul((l.v765 as i64))) as f64);
            l.v695 = ((l.v476.wrapping_add(550_i64)) as f64);
            l.v764 = ((l.v476.wrapping_add(539_i64)) as f64);
            l.v513 = (((((-0.8_f64).to_bits() as i64).wrapping_mul((l.v689 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v759 = ((l.v476.wrapping_add(545_i64)) as f64);
            l.v514 = (((l.v476.wrapping_add(533_i64)).wrapping_mul((l.v512 as i64))) as f64);
            l.v676 = (((l.v675 as i64).wrapping_mul((l.v765 as i64))) as f64);
            l.v515 = (l.v55.wrapping_add(11256_i64));
            l.v516 = ((l.v55.wrapping_add(11264_i64)) as u64);
            l.v517 = (((((l.v721 as u64) >> 32) as u16) as i64) as u64);
            return Some(if ((l.v516 as i64) > ((((l.v721 as u64) >> 32) as u16) as i64)) { 1442 } else { 1447 });
        }
        1442 => {
            l.v518 = l.v665;
            return Some(if (((l.v515.wrapping_add((296_i64.wrapping_mul(((((l.v721 as u64) >> 32) as u16) as i64))))) != -1_i64) && ((l.v515.wrapping_add(((296_i64.wrapping_mul(((((l.v721 as u64) >> 32) as u16) as i64))).wrapping_add(288_i64)))) == ((((l.v721 as u64) >> 32) as u16) as i64))) { 1443 } else { 1445 });
        }
        1443 => {
            return Some(1456);
        }
        1444 => {
            return Some(1445);
        }
        1445 => {
            return Some(1449);
        }
        1446 => {
            return Some(1447);
        }
        1447 => {
            l.v518 = l.v665;
            return Some(if ((l.v516 as i64) != 0_i64) { 1448 } else { 1465 });
        }
        1448 => {
            return Some(1449);
        }
        1449 => {
            l.v517 = (0_i64 as u64);
            l.v519 = 0_i64;
            return Some(1450);
        }
        1450 => {
            return Some(if (((l.v515.wrapping_add(l.v519)) == -1_i64) || ((l.v515.wrapping_add((l.v519.wrapping_add(288_i64)))) != ((((l.v721 as u64) >> 32) as u16) as i64))) { 1451 } else { 1455 });
        }
        1451 => {
            l.v517 = (l.v517 as i64).wrapping_add(1_i64) as u64;
            l.v519 = (l.v519 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v516 as i64))) == l.v519) { 1452 } else { 1454 });
        }
        1452 => {
            return Some(1466);
        }
        1453 => {
            return Some(1454);
        }
        1454 => {
            return Some(1450);
        }
        1455 => {
            return Some(1456);
        }
        1456 => {
            return Some(if (((l.v517 as i64) < (l.v516 as i64)) && ((l.v515.wrapping_add((296_i64.wrapping_mul((l.v517 as i64))))) != -1_i64)) { 1457 } else { 1464 });
        }
        1457 => {
            l.v520 = ((296_i64.wrapping_mul((l.v517 as i64))).wrapping_add(l.v515));
            return Some(if (((l.v520.wrapping_add(8_i64)) > (l.v684 as i64)) && (((l.v520.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v684 as i64))))) == l.v721)) { 1458 } else { 1463 });
        }
        1458 => {
            l.v521 = ((l.v520.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v521 as i64) <= (l.v684 as i64)) { 1459 } else { 1460 });
        }
        1459 => {
            let _ = sub_172658(&[(l.v684 as i64), (l.v521 as i64), 0_i64]);
            return Some(1460);
        }
        1460 => {
            l.v522 = (l.v520.wrapping_add(4_i64));
            return Some(if ((l.v522.wrapping_add(((432_i64.wrapping_mul((l.v684 as i64))).wrapping_add(416_i64)))) == 1_i64) { 1461 } else { 1462 });
        }
        1461 => {
            let _ = (((l.v523 as i64).wrapping_add(0_i64)), ((0.5_f64).to_bits() as i64));
            l.v524 = ((((((1.0_f64).to_bits() as i64).wrapping_sub((l.v750 as i64))).wrapping_mul((l.v506 as i64))).wrapping_add((((l.v687 as i64).wrapping_mul((l.v750 as i64))).wrapping_add(((l.v747 as i64).wrapping_add(((l.v773 as i64).wrapping_mul(((l.v804 as i64).wrapping_mul((((-0.01_f64).to_bits() as i64).wrapping_mul((l.v634 as i64))))))))))))) as f64);
            l.v525 = ((_mm_cmpgt_sd(&[(l.v808 as i64), (l.v523 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v523 as i64).wrapping_add(0_i64)), (((l.v663 as i64).wrapping_mul((l.v759 as i64))).wrapping_add(((((-0.4_f64).to_bits() as i64).wrapping_mul((l.v764 as i64))).wrapping_add(((((-0.35_f64).to_bits() as i64).wrapping_mul(((l.v695 as i64).wrapping_mul((l.v750 as i64))))).wrapping_add((l.v524 as i64))))))));
            l.v526 = (((((0.7_f64).to_bits() as i64).wrapping_mul(((l.v730 as i64).wrapping_mul(((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v817 as i64).wrapping_mul((l.v748 as i64))))).wrapping_mul(((l.v816 as i64).wrapping_mul((l.v765 as i64))))))))).wrapping_add((((((l.v525 as i64) & (((0.5_f64).to_bits() as i64).wrapping_sub((((l.v808 as i64).wrapping_add(0_i64)).wrapping_add(((-0.5_f64).to_bits() as i64)))))) | ((!(l.v525 as i64)) & ((l.v808 as i64).wrapping_add(0_i64)))).wrapping_mul((l.v806 as i64))).wrapping_add((((l.v815 as i64).wrapping_mul(((l.v750 as i64).wrapping_mul((l.v765 as i64))))).wrapping_add((((l.v476.wrapping_add(546_i64)).wrapping_mul((l.v663 as i64))).wrapping_sub(((l.v510 as i64).wrapping_mul((l.v703 as i64))))))))))) as f64);
            let _ = ((l.v527 as i64), (((((l.v730 as i64).wrapping_mul(((0.2_f64).to_bits() as i64))).wrapping_add(((l.v752 as i64).wrapping_mul((((-0.16_f64).to_bits() as i64).wrapping_mul(((l.v750 as i64).wrapping_mul((l.v513 as i64))))))))).wrapping_mul((l.v676 as i64))).wrapping_add((((l.v512 as i64).wrapping_mul((((l.v802 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v780 as i64).wrapping_mul((l.v737 as i64))))))).wrapping_add((((l.v743 as i64).wrapping_mul(((0.2_f64).to_bits() as i64))).wrapping_add((l.v703 as i64))))))));
            let _ = ((l.v528 as i64), (((l.v709 as i64).wrapping_mul((((-0.9_f64).to_bits() as i64).wrapping_mul((l.v676 as i64))))).wrapping_add((((l.v514 as i64).wrapping_mul(((l.v780 as i64).wrapping_mul((l.v737 as i64))))).wrapping_add(((l.v523 as i64).wrapping_add(0_i64)))))));
            l.v529 = ((((l.v511 as i64).wrapping_mul(((l.v689 as i64).wrapping_mul(((l.v750 as i64).wrapping_mul((l.v676 as i64))))))).wrapping_add((l.v526 as i64))) as f64);
            let _ = ((l.v529 as i64), (l.v529 as i64));
            let _ = sub_bb7a10(&[((432_i64.wrapping_mul((l.v684 as i64))).wrapping_add(l.v522)), (l.v528 as i64), (l.v527 as i64), (l.v529 as i64)]);
            l.v513 = (((((-0.8_f64).to_bits() as i64).wrapping_mul((l.v689 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.xg = (l.v518.wrapping_add(224_i64));
            return Some(1462);
        }
        1462 => {
            return Some(1463);
        }
        1463 => {
            return Some(1464);
        }
        1464 => {
            return Some(1465);
        }
        1465 => {
            return Some(1466);
        }
        1466 => {
            l.v530 = (((((-0.75_f64).to_bits() as i64).wrapping_mul((l.v748 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v531 = ((l.v397.wrapping_add(49_i64)) as f64);
            return Some(if ((l.v531 as i64) == ((0.0_f64).to_bits() as i64)) { 1467 } else { 1468 });
        }
        1467 => {
            l.v531 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1468);
        }
        1468 => {
            l.v532 = ((l.v397.wrapping_add(43_i64)) as f64);
            return Some(if ((l.v397.wrapping_add(384_i64)) == 0_i64) { 1469 } else { 1470 });
        }
        1469 => {
            l.v531 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1470);
        }
        1470 => {
            return Some(if ((l.v532 as i64) == ((0.0_f64).to_bits() as i64)) { 1471 } else { 1472 });
        }
        1471 => {
            l.v532 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1472);
        }
        1472 => {
            return Some(if ((l.v397.wrapping_add(336_i64)) == 0_i64) { 1473 } else { 1474 });
        }
        1473 => {
            l.v532 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1474);
        }
        1474 => {
            l.v696 = ((((l.v695 as i64).wrapping_mul(((0.2_f64).to_bits() as i64))).wrapping_add((((l.v476.wrapping_add(543_i64)).wrapping_mul((l.v530 as i64))).wrapping_add(((((l.v743 as i64).wrapping_mul(((l.v750 as i64).wrapping_mul(((-1.3_f64).to_bits() as i64))))).wrapping_sub(((l.v703 as i64).wrapping_mul((l.v531 as i64))))).wrapping_add((((l.v769 as i64).wrapping_mul(((((l.v513 as i64).wrapping_mul((((l.v649 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_mul((l.v750 as i64))))).wrapping_add((((l.v730 as i64).wrapping_mul(((0.35_f64).to_bits() as i64))).wrapping_sub(((l.v532 as i64).wrapping_mul(((l.v689 as i64).wrapping_mul((l.v750 as i64))))))))).wrapping_mul((l.v676 as i64))))).wrapping_add(((l.v727 as i64).wrapping_sub((((l.v727 as i64).wrapping_sub((l.v397.wrapping_add(313_i64)))).wrapping_mul(((l.v808 as i64).wrapping_add(0_i64)))))))))))))) as f64);
            l.v820 = ((l.v696 as i64) as f64);
            l.v744 = (((l.v476.wrapping_add(544_i64)).wrapping_mul((l.v530 as i64))) as f64);
            l.v728 = (sin(&[(l.v701 as i64)]) as f64);
            return Some(if ((l.v397.wrapping_add(2676_i64)) != 0_i64) { 1475 } else { 1476 });
        }
        1475 => {
            l.v533 = (((l.v476.wrapping_add(511_i64)).wrapping_mul(((3.0_f64).to_bits() as i64))) as f64);
            return Some(1477);
        }
        1476 => {
            l.v533 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1477);
        }
        1477 => {
            l.v731 = ((l.v533 as i64) as f64);
            l.v534 = ((l.v397.wrapping_add(45_i64)) as f64);
            return Some(if ((l.v534 as i64) == ((0.0_f64).to_bits() as i64)) { 1478 } else { 1479 });
        }
        1478 => {
            l.v534 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1479);
        }
        1479 => {
            return Some(if ((l.v397.wrapping_add(352_i64)) == 0_i64) { 1480 } else { 1481 });
        }
        _ => None,
    }
}

// split-helper 38/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part37(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            l.v534 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1481);
        }
        1481 => {
            l.v769 = ((l.v534 as i64) as f64);
            l.v664 = (((l.v663 as i64).wrapping_mul((l.v476.wrapping_add(547_i64)))) as f64);
            l.v535 = (((l.v610 as i64).wrapping_sub((l.v397.wrapping_add(314_i64)))) as f64);
            l.v704 = ((l.v535 as i64) as f64);
            l.v536 = l.xg;
            return Some(if (l.xg != 0_i64) { 1482 } else { 1539 });
        }
        1482 => {
            l.v688 = (l.v518.wrapping_add(232_i64));
            return Some(1483);
        }
        1483 => {
            return Some(if (2_i64 != 0_i64) { 1484 } else { 1538 });
        }
        1484 => {
            l.v537 = (l.v536.wrapping_add(360_i64));
            l.v710 = (l.v536.wrapping_add(626_i64));
            l.v538 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v710))));
            l.v539 = -1_i64;
            return Some(1485);
        }
        1485 => {
            return Some(if (l.v538 == 0_i64) { 1486 } else { 1488 });
        }
        1486 => {
            l.v539 = l.v710;
            return Some(1533);
        }
        1487 => {
            return Some(1488);
        }
        1488 => {
            l.v540 = (l.v537.wrapping_add(24_i64));
            l.v541 = ((l.v537.wrapping_add(16_i64)) as u64);
            l.v542 = (((l.v541 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v541 as i64) >= 4_i64) { 1489 } else { 1490 });
        }
        1489 => {
            l.v541 = (4_i64 as u64);
            return Some(1490);
        }
        1490 => {
            l.v543 = ((l.v542 as i64).wrapping_neg());
            l.v544 = (memcmp(&[0_i64, (l.v537.wrapping_add(8_i64)), (l.v541 as i64)]) as i32);
            return Some(if ((l.v544 as i64) != 0_i64) { 1491 } else { 1492 });
        }
        1491 => {
            l.v543 = (l.v544 as i64);
            return Some(1492);
        }
        1492 => {
            l.v545 = (((if (l.v543 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v543 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v539 = (l.v539 as i64).wrapping_add(1_i64) as i64;
            l.v538 = (l.v538 as i64).wrapping_sub(24_i64);
            l.v537 = l.v540;
            return Some(if ((l.v545 as i64) == 1_i64) { 1485 } else { 1493 });
        }
        1493 => {
            return Some(if ((l.v545 as i64) == 0_i64) { 1494 } else { 1532 });
        }
        1494 => {
            l.v547 = ((32_i64.wrapping_mul(l.v539)).wrapping_add(l.v536));
            l.v535 = (((0.0_f64).to_bits() as i64) as f64);
            l.v546 = l.xg;
            l.v548 = (l.v547 as i32);
            return Some(if ((l.v548 as i64) == 4_i64) { 1495 } else { 1509 });
        }
        1495 => {
            return Some(1496);
        }
        1496 => {
            return Some(if true { 1497 } else { 1504 });
        }
        1497 => {
            l.v549 = (l.v547.wrapping_add(3_i64));
            return Some(if (l.v549 != 1_i64) { 1498 } else { 1500 });
        }
        1498 => {
            return Some(1504);
        }
        1499 => {
            return Some(1500);
        }
        1500 => {
            l.v547 = (l.v547.wrapping_add(2_i64));
            l.v548 = (l.v547 as i32);
            return Some(if ((l.v548 as i64) != 4_i64) { 1501 } else { 1503 });
        }
        1501 => {
            return Some(1510);
        }
        1502 => {
            return Some(1503);
        }
        1503 => {
            return Some(1496);
        }
        1504 => {
            return Some(if (l.v549 != 0_i64) { 1505 } else { 1507 });
        }
        1505 => {
            return Some(1506);
        }
        1506 => {
            l.v535 = (0_i64 as f64);
            return Some(1507);
        }
        1507 => {
            return Some(1508);
        }
        1508 => {
            l.v476 = l.v637;
            return Some(1529);
        }
        1509 => {
            return Some(1510);
        }
        1510 => {
            return Some(match (l.v548 as i64) {
                0_i64 => 1512, /* unrecovered variant at 0x685c00 */
                1_i64 => 1514, /* unrecovered variant at 0x685c00 */
                2_i64 => 1516, /* unrecovered variant at 0x685c00 */
                3_i64 => 1524, /* unrecovered variant at 0x685c00 */
                5_i64 => 1526, /* unrecovered variant at 0x685c00 */
                _ => 1528, /* unrecovered default arm at 0x685c00 */
            });
        }
        1511 => {
            return Some(1512);
        }
        1512 => {
            return Some(1508);
        }
        1513 => {
            return Some(1514);
        }
        1514 => {
            l.v535 = ((l.v547.wrapping_add(1_i64)) as f64);
            return Some(1508);
        }
        1515 => {
            return Some(1516);
        }
        1516 => {
            l.v585 = (l.v547.wrapping_add(1_i64));
            return Some(if (l.v585 == 0_i64) { 1517 } else { 1519 });
        }
        1517 => {
            l.v586 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v547.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v535 = (((_mm_unpackhi_pd(&[(l.v586 as i64), (l.v586 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v586 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1508);
        }
        1518 => {
            return Some(1519);
        }
        1519 => {
            l.v476 = l.v637;
            return Some(if (l.v585 == 1_i64) { 1520 } else { 1521 });
        }
        _ => None,
    }
}

// split-helper 39/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part38(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            l.v535 = ((l.v547.wrapping_add(2_i64)) as f64);
            return Some(1522);
        }
        1521 => {
            l.v535 = ((l.v547.wrapping_add(2_i64)) as f64);
            return Some(1522);
        }
        1522 => {
            return Some(1528);
        }
        1523 => {
            return Some(1524);
        }
        1524 => {
            let _ = sub_a05bb0(&[(l.v547.wrapping_add(2_i64)), (l.v547.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]);
            l.v518 = l.v665;
            l.v546 = (l.v665.wrapping_add(224_i64));
            l.v476 = l.v637;
            return Some(1530);
        }
        1525 => {
            return Some(1526);
        }
        1526 => {
            return Some(1506);
        }
        1527 => {
            return Some(1528);
        }
        1528 => {
            return Some(1529);
        }
        1529 => {
            l.v518 = l.v665;
            return Some(1530);
        }
        1530 => {
            l.v550 = (1_i64 as i8);
            return Some(1541);
        }
        1531 => {
            return Some(1532);
        }
        1532 => {
            return Some(1533);
        }
        1533 => {
            l.v546 = l.xg;
            return Some(if (l.v688 != 0_i64) { 1534 } else { 1536 });
        }
        1534 => {
            l.v688 = (l.v688 as i64).wrapping_sub(1_i64) as i64;
            l.v536 = (l.v536.wrapping_add(((8_i64.wrapping_mul(l.v539)).wrapping_add(632_i64))));
            return Some(1483);
        }
        1535 => {
            return Some(1536);
        }
        1536 => {
            return Some(1538);
        }
        1537 => {
            return Some(1483);
        }
        1538 => {
            l.v476 = l.v637;
            l.v518 = l.v665;
            l.v550 = (0_i64 as i8);
            return Some(1540);
        }
        1539 => {
            l.v546 = 0_i64;
            l.v550 = (0_i64 as i8);
            return Some(1540);
        }
        1540 => {
            return Some(1541);
        }
        1541 => {
            l.v611 = (((l.v610 as i64).wrapping_add((((((((l.v818 as i64).wrapping_mul((((0.5_f64).to_bits() as i64).wrapping_mul(((0.075_f64).to_bits() as i64))))).wrapping_sub(((l.v782 as i64).wrapping_mul(((l.v818 as i64).wrapping_mul((((0.5_f64).to_bits() as i64).wrapping_mul(((0.075_f64).to_bits() as i64))))))))).wrapping_mul(((0.85_f64).to_bits() as i64))).wrapping_sub(((l.v769 as i64).wrapping_mul(((l.v689 as i64).wrapping_mul((l.v750 as i64))))))).wrapping_mul((l.v676 as i64))).wrapping_add(((((-1.5_f64).to_bits() as i64).wrapping_mul((l.v766 as i64))).wrapping_add(((((((-0.75_f64).to_bits() as i64).wrapping_mul((l.v748 as i64))).wrapping_add(((1.0_f64).to_bits() as i64))).wrapping_mul((((l.v715 as i64).wrapping_mul(((0.6_f64).to_bits() as i64))).wrapping_mul(((l.v765 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))))).wrapping_add((((l.v804 as i64).wrapping_mul((((l.v805 as i64).wrapping_mul(((l.v774 as i64).wrapping_mul((l.v750 as i64))))).wrapping_mul((l.v765 as i64))))).wrapping_add((((l.v634 as i64).wrapping_mul(((l.v728 as i64).wrapping_mul(((0.02_f64).to_bits() as i64))))).wrapping_add(((l.v744 as i64).wrapping_add(((l.v664 as i64).wrapping_sub((l.v731 as i64))))))))))))))))) as f64);
            return Some(if (((l.v550 as i64) & 1_i64) == 0_i64) { 1542 } else { 1543 });
        }
        1542 => {
            l.v535 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1543);
        }
        1543 => {
            let _ = (((l.v551 as i64).wrapping_add(1_i64)), ((l.v733 as i64).wrapping_add(1_i64)));
            let _ = (((l.v551 as i64).wrapping_add(0_i64)), ((((l.v733 as i64).wrapping_add(0_i64)).wrapping_add(((l.v704 as i64).wrapping_add((l.v535 as i64))))).wrapping_mul(((l.v808 as i64).wrapping_add(0_i64)))));
            l.v612 = (((l.v611 as i64).wrapping_sub(((l.v551 as i64).wrapping_add(0_i64)))) as f64);
            l.v783 = ((l.v612 as i64) as f64);
            return Some(if (l.v546 == 0_i64) { 1544 } else { 1546 });
        }
        1544 => {
            l.v566 = (0_i64 as i8);
            l.v564 = l.a1;
            return Some(1574);
        }
        1545 => {
            return Some(1546);
        }
        1546 => {
            l.v635 = (l.v518.wrapping_add(232_i64));
            return Some(1547);
        }
        1547 => {
            return Some(if (2_i64 != 0_i64) { 1548 } else { 1558 });
        }
        1548 => {
            l.v552 = (l.v546.wrapping_add(360_i64));
            l.xh = l.v546;
            l.v734 = (l.v546.wrapping_add(626_i64));
            l.v553 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v734))));
            l.v554 = -1_i64;
            return Some(1549);
        }
        1549 => {
            return Some(if (l.v553 == 0_i64) { 1550 } else { 1556 });
        }
        1550 => {
            l.v554 = l.v734;
            return Some(1551);
        }
        1551 => {
            return Some(if (l.v635 != 0_i64) { 1552 } else { 1554 });
        }
        1552 => {
            l.v635 = (l.v635 as i64).wrapping_sub(1_i64) as i64;
            l.v546 = (l.xh.wrapping_add(((8_i64.wrapping_mul(l.v554)).wrapping_add(632_i64))));
            return Some(1547);
        }
        1553 => {
            return Some(1554);
        }
        1554 => {
            return Some(1570);
        }
        1555 => {
            return Some(1556);
        }
        1556 => {
            return Some(1558);
        }
        1557 => {
            return Some(1547);
        }
        1558 => {
            l.v555 = (l.v552.wrapping_add(24_i64));
            l.v556 = ((l.v552.wrapping_add(16_i64)) as u64);
            l.v557 = (((l.v556 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v556 as i64) >= 4_i64) { 1559 } else { 1560 });
        }
        1559 => {
            l.v556 = (4_i64 as u64);
            return Some(1560);
        }
        _ => None,
    }
}

// split-helper 40/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part39(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1841da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18cc27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c62960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            l.v558 = ((l.v557 as i64).wrapping_neg());
            l.v559 = (memcmp(&[0_i64, (l.v552.wrapping_add(8_i64)), (l.v556 as i64)]) as i32);
            return Some(if ((l.v559 as i64) != 0_i64) { 1561 } else { 1562 });
        }
        1561 => {
            l.v558 = (l.v559 as i64);
            return Some(1562);
        }
        1562 => {
            l.v560 = (((if (l.v558 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v558 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v554 = (l.v554 as i64).wrapping_add(1_i64) as i64;
            l.v553 = (l.v553 as i64).wrapping_sub(24_i64);
            l.v552 = l.v555;
            return Some(if ((l.v560 as i64) == 1_i64) { 1563 } else { 1565 });
        }
        1563 => {
            return Some(1549);
        }
        1564 => {
            return Some(1565);
        }
        1565 => {
            return Some(if ((l.v560 as i64) != 0_i64) { 1566 } else { 1568 });
        }
        1566 => {
            return Some(1551);
        }
        1567 => {
            return Some(1568);
        }
        1568 => {
            l.v561 = (32_i64.wrapping_mul(l.v554));
            return Some(if ((l.xh.wrapping_add(l.v561)) != 2_i64) { 1569 } else { 1572 });
        }
        1569 => {
            return Some(1570);
        }
        1570 => {
            l.v566 = (0_i64 as i8);
            l.v564 = l.a1;
            l.v476 = l.v637;
            return Some(1574);
        }
        1571 => {
            return Some(1572);
        }
        1572 => {
            l.v562 = (l.v561.wrapping_add(l.xh));
            l.v563 = (l.v561.wrapping_add((l.xh.wrapping_add(8_i64))));
            l.v564 = l.a1;
            l.v476 = l.v637;
            return Some(if (l.v563 == 2_i64) { 1573 } else { 1579 });
        }
        1573 => {
            l.v551 = ((l.v562.wrapping_add(16_i64)) as i128);
            l.v566 = (1_i64 as i8);
            return Some(1574);
        }
        1574 => {
            l.v565 = l.v601;
            l.v567 = ((l.v601.wrapping_add(315_i64)) as f64);
            let _ = (((l.v568 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v566 as i64) != 0_i64) { 1575 } else { 1577 });
        }
        1575 => {
            return Some(1583);
        }
        1576 => {
            return Some(1577);
        }
        1577 => {
            return Some(1584);
        }
        1578 => {
            return Some(1579);
        }
        1579 => {
            l.v565 = l.v601;
            return Some(if (l.v563 == 1_i64) { 1580 } else { 1581 });
        }
        1580 => {
            l.v551 = (0_i64 as i128);
            let _ = (((l.v551 as i64).wrapping_add(0_i64)), (l.v562.wrapping_add(16_i64)));
            return Some(1582);
        }
        1581 => {
            l.v584 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v562.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v551 = (_mm_unpackhi_pd(&[(l.v584 as i64), (l.v584 as i64)]) as i128);
            let _ = (((l.v551 as i64).wrapping_add(0_i64)), (((l.v551 as i64).wrapping_add(0_i64)).wrapping_add(((l.v584 as i64).wrapping_add(0_i64)))));
            return Some(1582);
        }
        1582 => {
            l.v567 = ((l.v601.wrapping_add(315_i64)) as f64);
            let _ = (((l.v568 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(1583);
        }
        1583 => {
            l.v569 = ((_mm_cmpneq_sd(&[(l.v551 as i64), (l.v568 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v567 as i64), (((!(l.v569 as i64)) & (l.v567 as i64)) | (((l.v551 as i64).wrapping_add(0_i64)) & (l.v569 as i64))));
            return Some(1584);
        }
        1584 => {
            l.v570 = (((((l.v771 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v808 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v771 as i64).wrapping_add(0_i64)).wrapping_sub((l.v567 as i64))))))).wrapping_add((l.v476.wrapping_add(548_i64)))) as f64);
            l.v677 = (((l.v676 as i64).wrapping_mul((l.v476.wrapping_add(536_i64)))) as f64);
            l.v749 = (((l.v748 as i64).wrapping_mul(((l.v821 as i64).wrapping_add(0_i64)))) as f64);
            l.v571 = ((l.v565.wrapping_add(67_i64)) as f64);
            return Some(if ((l.v571 as i64) == ((0.0_f64).to_bits() as i64)) { 1585 } else { 1586 });
        }
        1585 => {
            l.v571 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1586);
        }
        1586 => {
            l.v781 = (((l.v781 as i64).wrapping_sub((l.v749 as i64))) as f64);
            l.v678 = (((l.v677 as i64).wrapping_add((l.v570 as i64))) as f64);
            return Some(if ((l.v565.wrapping_add(528_i64)) == 0_i64) { 1587 } else { 1588 });
        }
        1587 => {
            l.v571 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1588);
        }
        1588 => {
            l.v614 = ((l.v476.wrapping_add(503_i64)) as f64);
            let _ = ((l.v763.wrapping_add(0_i64)), ((l.v678 as i64).wrapping_add(((l.v781 as i64).wrapping_mul(((l.v571 as i64).wrapping_mul((l.v614 as i64))))))));
            l.v572 = ((l.v696 as i64) as f32);
            l.v573 = ((l.v612 as i64) as f32);
            l.v574 = ((l.v763.wrapping_add(0_i64)) as f32);
            let _ = ((((l.v760.wrapping_add(0_i64)) as u32) as i64), (l.v684 as i64));
            let _ = ((l.v760.wrapping_add(4_i64)), l.v721);
            let _ = sub_c62960(&[l.v564, l.v760, (l.v572 as i64), (l.v573 as i64), (l.v574 as i64)]);
            return Some(if (0_i64 != 0_i64) { 1589 } else { 1634 });
        }
        1589 => {
            let _ = sub_18cc27(&[l.v577, l.v578, l.v575, l.v576, l.v579, (l.v580 as i64), (l.v581 as i64), (l.v582 as i64)]);
            return Some(if (((l.v615 as i64) & 0_i64) == 0_i64) { 1590 } else { 1592 });
        }
        1590 => {
            return Some(1638);
        }
        1591 => {
            return Some(1592);
        }
        1592 => {
            return Some(1593);
        }
        1593 => {
            let _ = ((l.v760.wrapping_add(0_i64)), (l.v820 as i64));
            let _ = ((l.v760.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v760.wrapping_add(2_i64)), (l.v783 as i64));
            let _ = ((l.v760.wrapping_add(3_i64)), 0_i64);
            l.v761 = l.v763;
            let _ = (0_i64, 0_i64);
            let _ = sub_1841da0(&[0_i64, l.v760, (l.v580 as i64)]);
            l.v583 = l.v756;
            return Some(if (((l.v756.wrapping_add(64_i64)) & 1_i64) == 0_i64) { 1594 } else { 1596 });
        }
        1594 => {
            return None;
        }
        1595 => {
            return Some(1596);
        }
        1596 => {
            return Some(1597);
        }
        1597 => {
            return Some(if ((l.v565.wrapping_add(2661_i64)) == 0_i64) { 1598 } else { 1600 });
        }
        1598 => {
            return None;
        }
        1599 => {
            return Some(1600);
        }
        _ => None,
    }
}

// split-helper 41/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part40(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v564.wrapping_add(11376_i64)) != 0_i64) { 1601 } else { 1602 });
        }
        1601 => {
            l.v17 = ((l.v564.wrapping_add(11380_i64)) as u64);
            return Some(1602);
        }
        1602 => {
            l.v18 = ((l.v564.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v18 as i64) <= (l.v17 as i64)) { 1603 } else { 1605 });
        }
        1603 => {
            return Some(1143);
        }
        1604 => {
            return Some(1605);
        }
        1605 => {
            l.v20 = (l.v564.wrapping_add(11256_i64));
            l.v14 = ((296_i64.wrapping_mul((l.v17 as i64))) as u64);
            return Some(if ((l.v20.wrapping_add((296_i64.wrapping_mul((l.v17 as i64))))) != -1_i64) { 1606 } else { 1632 });
        }
        1606 => {
            l.v587 = ((l.v20.wrapping_add((l.v14 as i64))) as u64);
            return Some(if (((l.v587 as i64).wrapping_add(40_i64)) <= (l.v684 as i64)) { 1607 } else { 1608 });
        }
        1607 => {
            let _ = sub_172658(&[(l.v684 as i64), ((l.v587 as i64).wrapping_add(40_i64)), 0_i64]);
            return Some(1608);
        }
        1608 => {
            l.v257 = ((l.v583.wrapping_add(68_i64)) as u64);
            l.v588 = ((l.v583.wrapping_add(72_i64)) as i32);
            l.v589 = ((l.v583.wrapping_add(76_i64)) as u64);
            l.v590 = ((((l.v587 as i64).wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v684 as i64))).wrapping_add(344_i64)))) as f32);
            return Some(if (((l.v18 as i64) <= (l.v589 as i64)) || (((l.v20.wrapping_add((296_i64.wrapping_mul((l.v589 as i64))))) == -1_i64) || ((l.v20.wrapping_add(((296_i64.wrapping_mul((l.v589 as i64))).wrapping_add(288_i64)))) != (l.v589 as i64)))) { 1609 } else { 1616 });
        }
        1609 => {
            l.v591 = (0_i64 as u64);
            l.v592 = 0_i64;
            return Some(1610);
        }
        1610 => {
            return Some(if (((l.v20.wrapping_add(l.v592)) == -1_i64) || ((l.v20.wrapping_add((l.v592.wrapping_add(288_i64)))) != (l.v589 as i64))) { 1611 } else { 1615 });
        }
        1611 => {
            l.v591 = (l.v591 as i64).wrapping_add(1_i64) as u64;
            l.v592 = (l.v592 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v18 as i64))) == l.v592) { 1612 } else { 1614 });
        }
        1612 => {
            return None;
        }
        1613 => {
            return Some(1614);
        }
        1614 => {
            return Some(1610);
        }
        1615 => {
            l.v589 = ((l.v591 as i64) as u64);
            return Some(1616);
        }
        1616 => {
            return Some(if ((l.v589 as i64) >= (l.v18 as i64)) { 1617 } else { 1619 });
        }
        1617 => {
            return None;
        }
        1618 => {
            return Some(1619);
        }
        1619 => {
            l.v593 = (296_i64.wrapping_mul((l.v589 as i64)));
            return Some(if ((l.v20.wrapping_add(l.v593)) == -1_i64) { 1620 } else { 1622 });
        }
        1620 => {
            return None;
        }
        1621 => {
            return Some(1622);
        }
        1622 => {
            l.v594 = (l.v593.wrapping_add(l.v20));
            return Some(if (((l.v594.wrapping_add(8_i64)) <= (l.v257 as i64)) || (((l.v594.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v257 as i64))))) != (l.v588 as i64))) { 1623 } else { 1625 });
        }
        1623 => {
            return None;
        }
        1624 => {
            return Some(1625);
        }
        1625 => {
            l.v271 = ((l.v594.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v271 as i64) > (l.v257 as i64)) { 1626 } else { 1630 });
        }
        1626 => {
            l.v595 = (l.v594.wrapping_add(4_i64));
            return Some(if ((l.v595.wrapping_add(((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(416_i64)))) == 1_i64) { 1627 } else { 1628 });
        }
        1627 => {
            let _ = ((l.v596 as i64), (((l.v590 as i64).wrapping_mul(((-0.3_f64).to_bits() as i64))).wrapping_add(((-3.141592653589793_f64).to_bits() as i64))));
            let _ = ((l.v597 as i64), fmax(&[(((l.v764 as i64).wrapping_mul(((5.0_f64).to_bits() as i64))).wrapping_add((((l.v766 as i64).wrapping_mul(((-3.5_f64).to_bits() as i64))).wrapping_add((((l.v689 as i64).wrapping_mul((((0.2_f64).to_bits() as i64).wrapping_mul((l.v750 as i64))))).wrapping_add(((((l.v802 as i64).wrapping_add(0_i64)).wrapping_mul(((-3.8_f64).to_bits() as i64))).wrapping_sub(((l.v649 as i64).wrapping_add((l.v649 as i64))))))))))), ((-0.3_f64).to_bits() as i64)]));
            let _ = ((l.v598 as i64), (((l.v614 as i64).wrapping_mul(((-4.0_f64).to_bits() as i64))).wrapping_add((((l.v759 as i64).wrapping_mul(((-1.5_f64).to_bits() as i64))).wrapping_add(((l.v803 as i64).wrapping_mul(((0.2_f64).to_bits() as i64))))))));
            let _ = sub_bb7a10(&[((432_i64.wrapping_mul((l.v257 as i64))).wrapping_add(l.v595)), (l.v597 as i64), (l.v596 as i64), (l.v598 as i64)]);
            return Some(1628);
        }
        1628 => {
            return None;
        }
        1629 => {
            return Some(1630);
        }
        1630 => {
            return Some(1027);
        }
        1631 => {
            return Some(1632);
        }
        1632 => {
            return Some(1299);
        }
        1633 => {
            return Some(1634);
        }
        1634 => {
            return Some(if (((l.v615 as i64) & 0_i64) != 0_i64) { 1635 } else { 1637 });
        }
        1635 => {
            return Some(1593);
        }
        1636 => {
            return Some(1637);
        }
        1637 => {
            return Some(1638);
        }
        1638 => {
            l.v583 = l.v756;
            return Some(if (((l.v756.wrapping_add(64_i64)) & 1_i64) != 0_i64) { 1639 } else { 1641 });
        }
        1639 => {
            return Some(1597);
        }
        _ => None,
    }
}

// split-helper 42/42 | addr=0x685c00 | source=crates/kr-app/src/play/avatars.rs:349 | blocks=1640..1642
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_685c00_part41(l: &mut Locals685C00, pc: usize) -> Option<usize> {
    match pc {
        1640 => {
            return Some(1641);
        }
        1641 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x685c00 | size=24032B | source=crates/kr-app/src/play/avatars.rs:349
// attributed_module=kr_app::play::avatars | attr_crate=kr-app | attr_source=crates/kr-app/src/play/avatars.rs:1477 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_685c00(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64) {
    let mut l = Locals685C00 {
        a1,
        a2,
        a3,
        a4,
        a5,
        cosx: 0_u32,
        i: 0_i64,
        sinx: 0_u32,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_u64,
        v111: 0_i64,
        v112: 0_i32,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_i64,
        v116: false,
        v117: 0_i64,
        v118: 0.0_f64,
        v119: 0_i128,
        v12: 0.0_f64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_u64,
        v125: 0_u64,
        v126: 0_i64,
        v127: 0_i32,
        v128: 0_i8,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i8,
        v132: 0_i64,
        v133: 0.0_f64,
        v134: 0_i128,
        v135: 0_u64,
        v136: 0_u64,
        v137: 0_i128,
        v138: 0_i64,
        v139: 0.0_f64,
        v14: 0_u64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i64,
        v143: 0.0_f64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i32,
        v152: 0_i8,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i128,
        v157: 0.0_f64,
        v158: 0_i64,
        v159: 0_i128,
        v16: 0.0_f64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_u64,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_i32,
        v168: 0_i8,
        v169: 0_i32,
        v17: 0_u64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_u8,
        v176: 0_u8,
        v177: 0_i8,
        v178: 0.0_f64,
        v179: 0_i8,
        v18: 0_u64,
        v180: 0_i64,
        v181: 0.0_f64,
        v182: 0_i32,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i128,
        v186: 0.0_f64,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i128,
        v192: 0_i128,
        v193: 0_i128,
        v194: 0_i32,
        v195: 0.0_f64,
        v196: 0_i64,
        v197: 0.0_f64,
        v198: 0.0_f64,
        v199: 0.0_f64,
        v20: 0_i64,
        v200: 0_i128,
        v201: 0.0_f64,
        v202: 0.0_f64,
        v203: 0_i32,
        v204: 0.0_f64,
        v205: 0.0_f64,
        v206: 0.0_f64,
        v207: 0.0_f64,
        v208: 0_i64,
        v209: false,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: 0.0_f64,
        v213: 0_u64,
        v214: 0.0_f64,
        v215: 0.0_f64,
        v216: 0_i32,
        v217: 0.0_f64,
        v218: 0.0_f64,
        v219: 0_i64,
        v22: 0_u64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_u64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_i32,
        v227: 0_i8,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0.0_f32,
        v230: 0_i64,
        v231: 0_i128,
        v232: 0.0_f64,
        v233: 0.0_f64,
        v234: 0_i8,
        v235: 0_i8,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_u64,
        v24: 0_i64,
        v240: 0_u64,
        v241: 0.0_f32,
        v242: 0_i64,
        v243: 0_i128,
        v244: 0_i64,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i128,
        v248: 0.0_f32,
        v249: 0.0_f32,
        v25: 0_i128,
        v250: 0.0_f32,
        v251: 0_i128,
        v252: 0.0_f32,
        v253: 0.0_f32,
        v254: 0.0_f32,
        v255: 0.0_f64,
        v256: 0.0_f64,
        v257: 0_u64,
        v258: 0_i32,
        v259: 0_u64,
        v26: 0_i128,
        v260: 0_i64,
        v261: 0_u64,
        v262: 0.0_f64,
        v263: 0_i32,
        v264: 0_u64,
        v265: 0_i64,
        v266: 0_u64,
        v267: 0_u64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i128,
        v270: 0_i64,
        v271: 0_u64,
        v272: 0_i64,
        v273: 0.0_f64,
        v274: 0.0_f32,
        v275: 0.0_f64,
        v276: 0.0_f64,
        v277: 0.0_f64,
        v278: 0_i128,
        v279: 0_i64,
        v28: 0_i128,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_u64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i32,
        v288: 0_i8,
        v289: 0_i64,
        v29: 0_i128,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i8,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_u32,
        v30: 0_i128,
        v300: 0_i128,
        v301: 0_i128,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0.0_f64,
        v305: 0_u64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_u64,
        v309: 0_i32,
        v31: 0_i128,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i32,
        v317: 0_i64,
        v318: 0.0_f64,
        v319: 0_i8,
        v32: 0_i128,
        v320: 0.0_f64,
        v321: 0_i128,
        v322: 0_i128,
        v323: 0.0_f64,
        v324: 0.0_f64,
        v325: 0_i128,
        v326: 0.0_f64,
        v327: 0.0_f64,
        v328: 0.0_f64,
        v329: 0.0_f64,
        v33: 0_i128,
        v330: 0.0_f64,
        v331: 0.0_f64,
        v332: 0.0_f64,
        v333: 0.0_f64,
        v334: 0.0_f64,
        v335: 0.0_f64,
        v336: 0_i64,
        v337: 0_u64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i128,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_u32,
        v343: 0_u32,
        v344: 0.0_f64,
        v345: 0.0_f64,
        v346: 0.0_f64,
        v347: 0.0_f32,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i128,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0.0_f64,
        v353: 0.0_f64,
        v354: 0.0_f64,
        v355: 0.0_f64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i8,
        v36: 0_i128,
        v360: 0_u64,
        v361: 0_u64,
        v362: 0_u64,
        v363: 0_u64,
        v364: 0_u64,
        v365: 0_u64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_u64,
        v369: 0_u64,
        v37: 0_i64,
        v370: 0_u32,
        v371: 0_u64,
        v372: 0_u64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_u32,
        v376: 0.0_f64,
        v377: 0_i64,
        v378: 0.0_f32,
        v379: 0_i8,
        v38: 0.0_f64,
        v380: false,
        v381: 0.0_f64,
        v382: 0_i64,
        v383: false,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0.0_f64,
        v390: 0_u64,
        v391: 0_u64,
        v392: 0_i64,
        v393: 0_i32,
        v394: 0_i8,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0.0_f64,
        v40: 0.0_f64,
        v400: 0_i8,
        v401: 0_i64,
        v402: 0_u64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0.0_f64,
        v407: 0_i128,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0.0_f64,
        v410: 0_u64,
        v411: 0_u64,
        v412: 0_i128,
        v413: 0_i128,
        v414: 0_i128,
        v415: 0.0_f64,
        v416: 0_i128,
        v417: 0.0_f64,
        v418: 0.0_f64,
        v419: 0_i128,
        v42: 0_i64,
        v420: 0.0_f64,
        v421: 0.0_f64,
        v422: 0_i64,
        v423: 0.0_f64,
        v424: 0_i128,
        v425: 0_i8,
        v426: 0_i8,
        v427: 0_i64,
        v428: 0_i128,
        v429: 0_i128,
        v43: 0_i64,
        v430: 0.0_f32,
        v431: 0_i8,
        v432: 0_i64,
        v433: 0_i128,
        v434: 0_i128,
        v435: 0.0_f64,
        v436: 0_i128,
        v437: 0_i128,
        v438: 0_i128,
        v439: 0_i128,
        v44: 0_u64,
        v440: 0_i128,
        v441: 0.0_f64,
        v442: 0_i128,
        v443: 0_i128,
        v444: 0_i128,
        v445: 0_i128,
        v446: 0_i128,
        v447: 0_i128,
        v448: 0_i128,
        v449: 0_i128,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_u32,
        v453: 0.0_f64,
        v454: 0.0_f64,
        v455: 0.0_f32,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_u64,
        v459: 0_i64,
        v46: 0_u64,
        v460: 0_i64,
        v461: 0_u32,
        v462: 0.0_f32,
        v463: 0_i64,
        v464: 0_u64,
        v465: 0_i64,
        v466: 0.0_f64,
        v467: 0.0_f64,
        v468: 0.0_f64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0.0_f32,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_u64,
        v478: 0_i64,
        v479: 0_u64,
        v48: 0_i64,
        v480: 0_u64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_u32,
        v486: 0_i64,
        v487: 0.0_f64,
        v488: 0.0_f64,
        v489: 0.0_f64,
        v49: 0_i8,
        v490: 0_i128,
        v491: 0.0_f64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_u64,
        v498: 0_u64,
        v499: 0_i64,
        v50: 0_i64,
        v500: 0_i32,
        v501: 0_i8,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i8,
        v506: 0.0_f64,
        v507: 0_i128,
        v508: 0_i128,
        v509: 0.0_f64,
        v51: 0_i64,
        v510: 0.0_f64,
        v511: 0.0_f64,
        v512: 0.0_f64,
        v513: 0.0_f64,
        v514: 0.0_f64,
        v515: 0_i64,
        v516: 0_u64,
        v517: 0_u64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_u64,
        v522: 0_i64,
        v523: 0_i128,
        v524: 0.0_f64,
        v525: 0.0_f64,
        v526: 0.0_f64,
        v527: 0_u32,
        v528: 0_u32,
        v529: 0.0_f64,
        v53: 0_i8,
        v530: 0.0_f64,
        v531: 0.0_f64,
        v532: 0.0_f64,
        v533: 0.0_f64,
        v534: 0.0_f64,
        v535: 0.0_f64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0.0_f64,
        v540: 0_i64,
        v541: 0_u64,
        v542: 0_u64,
        v543: 0_i64,
        v544: 0_i32,
        v545: 0_i8,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i32,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i8,
        v551: 0_i128,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_u64,
        v557: 0_u64,
        v558: 0_i64,
        v559: 0_i32,
        v56: 0_i8,
        v560: 0_i8,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i8,
        v567: 0.0_f64,
        v568: 0_i128,
        v569: 0.0_f64,
        v57: 0_i64,
        v570: 0.0_f64,
        v571: 0.0_f64,
        v572: 0.0_f32,
        v573: 0.0_f32,
        v574: 0.0_f32,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_u64,
        v580: 0.0_f64,
        v581: 0.0_f64,
        v582: 0.0_f64,
        v583: 0_i64,
        v584: 0_i128,
        v585: 0_i64,
        v586: 0_i128,
        v587: 0_u64,
        v588: 0_i32,
        v589: 0_u64,
        v59: 0_i64,
        v590: 0.0_f32,
        v591: 0_u64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_u32,
        v597: 0_u32,
        v598: 0_u32,
        v599: 0.0_f32,
        v6: 0_i32,
        v60: 0_i64,
        v600: 0.0_f32,
        v601: 0_i64,
        v602: 0_i8,
        v603: 0_i64,
        v604: 0.0_f64,
        v605: 0.0_f64,
        v606: 0.0_f64,
        v607: 0.0_f64,
        v608: 0.0_f64,
        v609: 0.0_f64,
        v61: 0_u64,
        v610: 0.0_f64,
        v611: 0.0_f64,
        v612: 0.0_f64,
        v614: 0.0_f64,
        v615: 0_u8,
        v616: 0_i128,
        v617: 0.0_f32,
        v618: 0_u64,
        v619: 0.0_f64,
        v62: 0_i64,
        v620: 0.0_f64,
        v621: 0.0_f64,
        v622: 0_u32,
        v623: 0_u32,
        v624: 0_i64,
        v625: 0_i32,
        v626: 0.0_f64,
        v627: 0.0_f64,
        v628: 0.0_f64,
        v629: 0.0_f64,
        v63: 0_u64,
        v630: 0_i64,
        v631: 0.0_f64,
        v632: 0.0_f64,
        v633: 0.0_f64,
        v634: 0.0_f64,
        v635: 0_i64,
        v636: 0.0_f64,
        v637: 0_i64,
        v638: 0_i8,
        v639: 0.0_f64,
        v64: 0_i64,
        v640: 0.0_f32,
        v641: 0.0_f64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0.0_f64,
        v647: 0.0_f64,
        v648: 0.0_f64,
        v649: 0.0_f64,
        v65: 0_i64,
        v66: 0_u64,
        v662: 0_i64,
        v663: 0.0_f64,
        v664: 0.0_f64,
        v665: 0_i64,
        v666: 0_i128,
        v667: 0_i128,
        v668: 0_i64,
        v67: 0_i64,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0.0_f64,
        v673: 0.0_f64,
        v674: 0.0_f64,
        v675: 0.0_f64,
        v676: 0.0_f64,
        v677: 0.0_f64,
        v678: 0.0_f64,
        v679: false,
        v68: 0_u64,
        v680: 0_i8,
        v681: 0.0_f64,
        v682: false,
        v683: 0_i8,
        v684: 0_u64,
        v685: 0_i8,
        v686: 0.0_f64,
        v687: 0.0_f64,
        v688: 0_i64,
        v689: 0.0_f64,
        v69: 0_i64,
        v690: 0.0_f64,
        v691: 0_i64,
        v692: 0_i64,
        v693: 0.0_f64,
        v694: 0_i64,
        v695: 0.0_f64,
        v696: 0.0_f64,
        v697: 0.0_f64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v700: 0_u64,
        v701: 0.0_f64,
        v702: 0_u64,
        v703: 0.0_f64,
        v704: 0.0_f64,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0.0_f64,
        v708: 0.0_f64,
        v709: 0.0_f64,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_i64,
        v714: 0.0_f64,
        v715: 0.0_f64,
        v716: 0_i64,
        v717: 0.0_f64,
        v718: 0.0_f64,
        v719: 0_i128,
        v72: 0_i64,
        v720: 0.0_f64,
        v721: 0_i64,
        v722: 0.0_f64,
        v723: 0.0_f64,
        v724: false,
        v725: 0_u8,
        v726: 0.0_f64,
        v727: 0.0_f64,
        v728: 0.0_f64,
        v729: 0_i8,
        v73: 0_i64,
        v730: 0.0_f64,
        v731: 0.0_f64,
        v732: 0_i128,
        v733: 0_i128,
        v734: 0_i64,
        v735: 0.0_f64,
        v736: 0.0_f64,
        v737: 0.0_f64,
        v739: 0.0_f64,
        v74: 0_i64,
        v740: false,
        v741: 0.0_f64,
        v742: 0.0_f64,
        v743: 0.0_f64,
        v744: 0.0_f64,
        v745: 0.0_f64,
        v746: 0_i64,
        v747: 0.0_f64,
        v748: 0.0_f64,
        v749: 0.0_f64,
        v75: 0.0_f32,
        v750: 0.0_f64,
        v751: 0.0_f64,
        v752: 0.0_f64,
        v753: 0.0_f64,
        v754: 0_i64,
        v755: 0.0_f64,
        v756: 0_i64,
        v757: 0_i64,
        v758: 0_i8,
        v759: 0.0_f64,
        v76: 0_i128,
        v760: 0_i64,
        v761: 0_i64,
        v763: 0_i64,
        v764: 0.0_f64,
        v765: 0.0_f64,
        v766: 0.0_f64,
        v767: 0_i128,
        v768: 0.0_f64,
        v769: 0.0_f64,
        v77: 0.0_f32,
        v770: 0_u32,
        v771: 0_i128,
        v772: 0_i128,
        v773: 0.0_f64,
        v774: 0.0_f64,
        v775: 0_u64,
        v776: 0.0_f64,
        v777: 0.0_f64,
        v778: 0.0_f64,
        v779: 0.0_f64,
        v78: 0_i8,
        v780: 0.0_f64,
        v781: 0.0_f64,
        v782: 0.0_f64,
        v783: 0.0_f64,
        v784: 0_u32,
        v785: 0_u32,
        v786: 0_u32,
        v787: 0_u32,
        v788: 0_u32,
        v789: 0_u32,
        v79: 0_i64,
        v792: 0_u32,
        v793: 0_u32,
        v794: 0_u32,
        v795: 0_u32,
        v796: 0_u32,
        v797: 0_u32,
        v798: 0_i128,
        v799: 0_i128,
        v8: 0_i64,
        v80: 0_i64,
        v800: 0_i128,
        v801: 0_i128,
        v802: 0_i128,
        v803: 0.0_f64,
        v804: 0.0_f64,
        v805: 0.0_f64,
        v806: 0.0_f64,
        v807: 0_i128,
        v808: 0_i128,
        v809: 0_i128,
        v81: 0_i64,
        v810: 0_i128,
        v811: 0_i128,
        v812: 0_i128,
        v813: 0_i128,
        v814: 0.0_f64,
        v815: 0.0_f64,
        v816: 0.0_f64,
        v817: 0.0_f64,
        v818: 0.0_f64,
        v819: 0.0_f64,
        v82: 0_i64,
        v820: 0.0_f64,
        v821: 0_i128,
        v822: 0_i128,
        v823: 0_i128,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_i32,
        v95: 0_i32,
        v96: 0.0_f64,
        v97: 0_u64,
        v98: 0_u64,
        v99: 0_u64,
        x: 0_i32,
        xa: 0.0_f64,
        xb: 0_i64,
        xc: 0_i64,
        xd: 0_i64,
        xe: 0_i64,
        xf: 0.0_f64,
        xg: 0_i64,
        xh: 0_i64,
        xi: 0_i128,
        xj: 0.0_f32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_685c00_part0(&mut l, _pc),
            1 => sub_685c00_part1(&mut l, _pc),
            2 => sub_685c00_part2(&mut l, _pc),
            3 => sub_685c00_part3(&mut l, _pc),
            4 => sub_685c00_part4(&mut l, _pc),
            5 => sub_685c00_part5(&mut l, _pc),
            6 => sub_685c00_part6(&mut l, _pc),
            7 => sub_685c00_part7(&mut l, _pc),
            8 => sub_685c00_part8(&mut l, _pc),
            9 => sub_685c00_part9(&mut l, _pc),
            10 => sub_685c00_part10(&mut l, _pc),
            11 => sub_685c00_part11(&mut l, _pc),
            12 => sub_685c00_part12(&mut l, _pc),
            13 => sub_685c00_part13(&mut l, _pc),
            14 => sub_685c00_part14(&mut l, _pc),
            15 => sub_685c00_part15(&mut l, _pc),
            16 => sub_685c00_part16(&mut l, _pc),
            17 => sub_685c00_part17(&mut l, _pc),
            18 => sub_685c00_part18(&mut l, _pc),
            19 => sub_685c00_part19(&mut l, _pc),
            20 => sub_685c00_part20(&mut l, _pc),
            21 => sub_685c00_part21(&mut l, _pc),
            22 => sub_685c00_part22(&mut l, _pc),
            23 => sub_685c00_part23(&mut l, _pc),
            24 => sub_685c00_part24(&mut l, _pc),
            25 => sub_685c00_part25(&mut l, _pc),
            26 => sub_685c00_part26(&mut l, _pc),
            27 => sub_685c00_part27(&mut l, _pc),
            28 => sub_685c00_part28(&mut l, _pc),
            29 => sub_685c00_part29(&mut l, _pc),
            30 => sub_685c00_part30(&mut l, _pc),
            31 => sub_685c00_part31(&mut l, _pc),
            32 => sub_685c00_part32(&mut l, _pc),
            33 => sub_685c00_part33(&mut l, _pc),
            34 => sub_685c00_part34(&mut l, _pc),
            35 => sub_685c00_part35(&mut l, _pc),
            36 => sub_685c00_part36(&mut l, _pc),
            37 => sub_685c00_part37(&mut l, _pc),
            38 => sub_685c00_part38(&mut l, _pc),
            39 => sub_685c00_part39(&mut l, _pc),
            40 => sub_685c00_part40(&mut l, _pc),
            41 => sub_685c00_part41(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=native-exact | addr=0x68c570 | size=137138B | source=crates/kr-app/src/play/avatars.rs:349 | panic_locs=20
// attributed_module=kr_app::play::avatars | attr_crate=kr-app | attr_source=crates/kr-app/src/play/avatars.rs:718 | confidence=low (uncertain)
pub fn sub_68c570() {
    // IDA 0x68c570 (disasm fallback, 137,138 B): avatar skeletal/cosmetic render pass.
    // Full CFG + direct callees preserved in _meta/ida-playable/0x68c570_kr_app_play_avatars_sub_68c570.c.
}

// evidence=ida-playable | addr=0x6b8db0 | size=967B | source=crates/kr-app/src/play/avatars.rs:349
// attributed_module=kr_app::play::avatars | attr_crate=kr-app | attr_source=crates/kr-app/src/play/avatars.rs:1288 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6b8db0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f32) {
    let mut v10: i128 = 0_i128;
    let mut v11: bool = false;
    let mut v12: f32 = 0.0_f32;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: f32 = 0.0_f32;
    let mut v16: u64 = 0_u64;
    let mut v17: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: u64 = 0_u64;
    let mut v25: i64 = 0_i64;
    let mut v26: f32 = 0.0_f32;
    let mut v27: u64 = 0_u64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: u64 = 0_u64;
    let mut v32: i64 = 0_i64;
    let mut v33: u64 = 0_u64;
    let mut v34: u64 = 0_u64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: u64 = 0_u64;
    let mut v38: i64 = 0_i64;
    let mut v39: u64 = 0_u64;
    let mut v40: u64 = 0_u64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: u64 = 0_u64;
    let mut v44: i64 = 0_i64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: f64 = 0.0_f64;
    let mut v6: u64 = 0_u64;
    let mut v7: f64 = 0.0_f64;
    let mut v8: bool = false;
    let mut v9: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a40160 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a2.wrapping_add(344_i64)) == 1_i64) {
        v6 = ((a2.wrapping_add(348_i64)) as u64);
        let _ = sub_a40160(&[v47, a3, 0_i64, 7_i64]);
        if ((v47.wrapping_add(0_i64)) == 255_i64) {
            v8 = (0_i64 != 0_i64);
        } else {
            v8 = ((if ((v47.wrapping_add(0_i64)) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            if ((v47.wrapping_add(0_i64)) == 2_i64) {
                if (v48 != 0_i64) {
                    if (v48 == 1_i64) {
                        v9 = ((((v49 as i64) as i32) as i64) as f64);
                    } else {
                        v9 = ((v49 as i64) as f64);
                    }
                    v46 = ((v9 as i64) as f64);
                } else {
                    v10 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(v49 as i64), 0_i64]), 0_i64]) as i128);
                    v46 = (((_mm_unpackhi_pd(&[(v10 as i64), (v10 as i64)]).wrapping_add(0_i64)).wrapping_add(((v10 as i64).wrapping_add(0_i64)))) as f64);
                }
            }
            let _ = sub_f40b00(&[v47]);
            v7 = ((v46 as i64) as f64);
        }
        v11 = ((if ((v7 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
        v12 = ((v7 as i64) as f32);
        if ((v11 as i64) != 0_i64) {
            v12 = (((0.1_f64).to_bits() as i64) as f32);
        }
        if (!((v8 as i64) != 0_i64)) {
            v12 = (((0.1_f64).to_bits() as i64) as f32);
        }
        v15 = (sub_1fa2330(&[({ let _d = (v12 as i64); if _d == 0 { 0_i64 } else { ((a4 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))).wrapping_div(_d) } })]) as f32);
        v16 = (0_i64 as u64);
        if ((a1.wrapping_add(11376_i64)) != 0_i64) {
            v16 = ((a1.wrapping_add(11380_i64)) as u64);
        }
        v17 = ((a1.wrapping_add(11264_i64)) as u64);
        if ((v17 as i64) <= (v16 as i64)) {
            let _ = sub_172658(&[(v16 as i64), (v17 as i64), 0_i64]);
        }
        v18 = (a1.wrapping_add(11256_i64));
        v19 = (296_i64.wrapping_mul((v16 as i64)));
        if ((v18.wrapping_add((296_i64.wrapping_mul((v16 as i64))))) == -1_i64) {
            let _ = sub_172730(&[0_i64, 5_i64, 0_i64, v19, v13, v14]);
        }
        v20 = (v19.wrapping_add(v18));
        v21 = ((v20.wrapping_add(40_i64)) as u64);
        if ((v21 as i64) <= (v6 as i64)) {
            let _ = sub_172658(&[(v6 as i64), (v21 as i64), 0_i64]);
        }
        v22 = (v20.wrapping_add(32_i64));
        v23 = (432_i64.wrapping_mul((v6 as i64)));
        let _ = ((v22.wrapping_add((v23.wrapping_add(352_i64)))), (a4 as i64));
        let _ = ((v22.wrapping_add((v23.wrapping_add(356_i64)))), (a4 as i64));
        let _ = ((v22.wrapping_add((v23.wrapping_add(360_i64)))), (a4 as i64));
        let _ = ((v22.wrapping_add((v23.wrapping_add(412_i64)))), 1_i64);
        v24 = ((v20.wrapping_add(40_i64)) as u64);
        if ((v24 as i64) <= (v6 as i64)) {
            let _ = sub_172658(&[(v6 as i64), (v24 as i64), 0_i64]);
        }
        v25 = (v20.wrapping_add(32_i64));
        let _ = ((v25.wrapping_add((v23.wrapping_add(332_i64)))), ((v15 as i64).wrapping_mul(((-0.47999999_f64).to_bits() as i64))));
        let _ = ((v25.wrapping_add((v23.wrapping_add(412_i64)))), 1_i64);
        v26 = ((((((a4 as i64).wrapping_add((a4 as i64))).wrapping_add(((-2.0_f64).to_bits() as i64))).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((6.8000002_f64).to_bits() as i64))) as f32);
        if ((a2.wrapping_add(392_i64)) == 1_i64) {
            v27 = ((a2.wrapping_add(396_i64)) as u64);
            v28 = ((v20.wrapping_add(40_i64)) as u64);
            if ((v28 as i64) <= (v27 as i64)) {
                let _ = sub_172658(&[(v27 as i64), (v28 as i64), 0_i64]);
            }
            v29 = (v20.wrapping_add(32_i64));
            v30 = (432_i64.wrapping_mul((v27 as i64)));
            let _ = ((v29.wrapping_add((v30.wrapping_add(352_i64)))), (a4 as i64));
            let _ = ((v29.wrapping_add((v30.wrapping_add(356_i64)))), (a4 as i64));
            let _ = ((v29.wrapping_add((v30.wrapping_add(360_i64)))), (a4 as i64));
            let _ = ((v29.wrapping_add((v30.wrapping_add(412_i64)))), 1_i64);
            v31 = ((v20.wrapping_add(40_i64)) as u64);
            if ((v31 as i64) <= (v27 as i64)) {
                let _ = sub_172658(&[(v27 as i64), (v31 as i64), 0_i64]);
            }
            v32 = (v20.wrapping_add(32_i64));
            let _ = ((v32.wrapping_add((v30.wrapping_add(332_i64)))), ((v26 as i64).wrapping_sub(({ let _d = (a4 as i64); if _d == 0 { 0_i64 } else { (a2.wrapping_add(516_i64)).wrapping_div(_d) } }))));
            let _ = ((v32.wrapping_add((v30.wrapping_add(412_i64)))), 1_i64);
        }
        if ((a2.wrapping_add(360_i64)) != 0_i64) {
            v33 = ((a2.wrapping_add(364_i64)) as u64);
            v34 = ((v20.wrapping_add(40_i64)) as u64);
            if ((v34 as i64) <= (v33 as i64)) {
                let _ = sub_172658(&[(v33 as i64), (v34 as i64), 0_i64]);
            }
            v35 = (v20.wrapping_add(32_i64));
            v36 = (432_i64.wrapping_mul((v33 as i64)));
            let _ = ((v35.wrapping_add((v36.wrapping_add(352_i64)))), (a4 as i64));
            let _ = ((v35.wrapping_add((v36.wrapping_add(356_i64)))), (a4 as i64));
            let _ = ((v35.wrapping_add((v36.wrapping_add(360_i64)))), (a4 as i64));
            let _ = ((v35.wrapping_add((v36.wrapping_add(412_i64)))), 1_i64);
            v37 = ((v20.wrapping_add(40_i64)) as u64);
            if ((v37 as i64) <= (v33 as i64)) {
                let _ = sub_172658(&[(v33 as i64), (v37 as i64), 0_i64]);
            }
            v38 = (v20.wrapping_add(32_i64));
            let _ = ((v38.wrapping_add((v36.wrapping_add(332_i64)))), ((v26 as i64).wrapping_sub((a2.wrapping_add(508_i64)))));
            let _ = ((v38.wrapping_add((v36.wrapping_add(412_i64)))), 1_i64);
        }
        if ((a2.wrapping_add(376_i64)) != 0_i64) {
            v39 = ((a2.wrapping_add(380_i64)) as u64);
            v40 = ((v20.wrapping_add(40_i64)) as u64);
            if ((v40 as i64) <= (v39 as i64)) {
                let _ = sub_172658(&[(v39 as i64), (v40 as i64), 0_i64]);
            }
            v41 = (v20.wrapping_add(32_i64));
            v42 = (432_i64.wrapping_mul((v39 as i64)));
            let _ = ((v41.wrapping_add((v42.wrapping_add(352_i64)))), (a4 as i64));
            let _ = ((v41.wrapping_add((v42.wrapping_add(356_i64)))), (a4 as i64));
            let _ = ((v41.wrapping_add((v42.wrapping_add(360_i64)))), (a4 as i64));
            let _ = ((v41.wrapping_add((v42.wrapping_add(412_i64)))), 1_i64);
            v43 = ((v20.wrapping_add(40_i64)) as u64);
            if ((v43 as i64) <= (v39 as i64)) {
                let _ = sub_172658(&[(v39 as i64), (v43 as i64), 0_i64]);
            }
            v44 = (v20.wrapping_add(32_i64));
            let _ = ((v44.wrapping_add((v42.wrapping_add(332_i64)))), ((v26 as i64).wrapping_sub((a2.wrapping_add(512_i64)))));
            let _ = ((v44.wrapping_add((v42.wrapping_add(412_i64)))), 1_i64);
        }
    }
}

// split-locals | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1912 | chunks=48
#[allow(dead_code)]
struct Locals713380 {
    a1: i64,
    a2: i64,
    a3: u64,
    cosx: f32,
    dest: i64,
    i: i64,
    i1: i64,
    i2: i64,
    ii: i64,
    j: i64,
    jj: i64,
    k: i64,
    kk: i64,
    m: i64,
    mm: u64,
    n: i64,
    nn: u32,
    ptr: i64,
    s2: i64,
    s2a: i64,
    s2b: f64,
    s2c: f64,
    s2d: i16,
    s2e: i64,
    s2f: u64,
    s2g: i64,
    s2h: i64,
    s2i: i64,
    s2j: i64,
    s2k: f32,
    s2l: f32,
    s2m: i64,
    s2n: f32,
    si128: i128,
    sinx: f32,
    src: u8,
    srca: i64,
    srcb: i64,
    srcc: u32,
    srcd: u64,
    srce: i32,
    srcf: i64,
    srcg: i32,
    v10: i64,
    v100: i8,
    v1000: i64,
    v1001: f32,
    v1002: f32,
    v1003: i64,
    v1005: i64,
    v1006: u8,
    v1007: u8,
    v1008: u8,
    v1009: i64,
    v101: bool,
    v1010: i16,
    v1011: i64,
    v1012: i64,
    v1013: i64,
    v1014: u64,
    v1015: f32,
    v1016: u8,
    v1017: u8,
    v1018: u8,
    v102: u8,
    v1027: u8,
    v1028: i64,
    v1029: i64,
    v103: i64,
    v1030: i64,
    v1031: i32,
    v1032: u64,
    v1033: i8,
    v104: i128,
    v1049: i8,
    v1050: u8,
    v1051: u8,
    v1052: u64,
    v1053: u64,
    v1054: i64,
    v1055: i128,
    v1056: u16,
    v1057: i64,
    v1058: i64,
    v1059: i64,
    v106: i64,
    v1060: f32,
    v1061: i8,
    v1062: i8,
    v1063: u8,
    v1064: i8,
    v1065: i8,
    v1066: i8,
    v1067: i8,
    v1068: i8,
    v1069: i8,
    v107: i64,
    v1070: i8,
    v1071: i8,
    v1072: f64,
    v1073: u64,
    v1074: i128,
    v1075: i128,
    v1076: i128,
    v1077: i128,
    v1078: u64,
    v1079: i64,
    v108: i64,
    v1080: i64,
    v1081: i64,
    v1082: i64,
    v1083: i32,
    v1084: i32,
    v1085: i128,
    v1086: i64,
    v1087: i64,
    v1089: i64,
    v109: i64,
    v1090: f64,
    v1092: i64,
    v1094: f64,
    v1095: i64,
    v1096: u64,
    v1097: i32,
    v1098: i128,
    v1099: i64,
    v11: i128,
    v110: u32,
    v1100: i64,
    v1101: u64,
    v1102: i64,
    v1103: i64,
    v1104: i64,
    v1105: i64,
    v1106: i64,
    v1107: i64,
    v1108: i64,
    v1109: i64,
    v111: u64,
    v1110: i64,
    v1111: i64,
    v1112: i64,
    v1113: i64,
    v1115: i128,
    v1116: i64,
    v1117: i64,
    v1118: i64,
    v1119: i64,
    v1120: i64,
    v1121: f64,
    v1122: i64,
    v1123: i64,
    v1124: i64,
    v1125: i64,
    v1126: i64,
    v1127: i32,
    v1128: i32,
    v1129: i32,
    v113: i64,
    v1130: i32,
    v1131: u32,
    v1134: f32,
    v1135: f32,
    v1136: i64,
    v1137: i64,
    v1138: u64,
    v1139: i128,
    v114: i128,
    v1140: i128,
    v1141: i64,
    v1142: i64,
    v1143: i64,
    v1144: i64,
    v1145: i64,
    v1146: i64,
    v1147: u64,
    v1148: u64,
    v1149: i8,
    v115: i128,
    v1150: i8,
    v1151: u8,
    v1152: i128,
    v1153: i128,
    v1154: i128,
    v1155: i128,
    v1156: i128,
    v1157: i128,
    v1158: i128,
    v1159: i128,
    v1160: i64,
    v1161: i64,
    v1163: i64,
    v1164: i64,
    v1165: i64,
    v1166: i64,
    v1167: i64,
    v1168: i64,
    v1169: i128,
    v117: u64,
    v1170: i128,
    v1171: i128,
    v1172: i128,
    v1173: i64,
    v1174: i32,
    v1175: i64,
    v118: i128,
    v12: u64,
    v120: i64,
    v122: i128,
    v123: i128,
    v124: u8,
    v125: i32,
    v126: bool,
    v127: i64,
    v128: i64,
    v129: u64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: u32,
    v133: i64,
    v134: i64,
    v135: u64,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i128,
    v141: i128,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i128,
    v147: u64,
    v148: i64,
    v149: i64,
    v150: i64,
    v151: bool,
    v152: i64,
    v153: u64,
    v154: i64,
    v155: i64,
    v156: u64,
    v159: i8,
    v160: i128,
    v161: i64,
    v162: u64,
    v163: i64,
    v164: u64,
    v166: u64,
    v167: u64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i128,
    v177: i64,
    v179: i64,
    v18: i128,
    v180: i64,
    v181: i64,
    v182: i128,
    v183: i64,
    v186: i8,
    v187: i128,
    v188: i64,
    v189: i32,
    v19: i8,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: f64,
    v196: i64,
    v197: f64,
    v198: u64,
    v199: u64,
    v20: i64,
    v200: i64,
    v202: f64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: u32,
    v208: u64,
    v209: i64,
    v21: i8,
    v210: i128,
    v211: i128,
    v212: u64,
    v213: i128,
    v214: f64,
    v215: u64,
    v216: f64,
    v217: i64,
    v218: i128,
    v219: i64,
    v22: u8,
    v221: i128,
    v222: i128,
    v223: u32,
    v224: u64,
    v225: i64,
    v226: i128,
    v227: i128,
    v228: u64,
    v229: i128,
    v23: i32,
    v230: i64,
    v231: u64,
    v232: u64,
    v233: i64,
    v234: u64,
    v235: i64,
    v236: u64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i32,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: u64,
    v245: u32,
    v246: i32,
    v247: i16,
    v248: f64,
    v249: u64,
    v25: u32,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: u32,
    v254: i32,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: u64,
    v259: u64,
    v26: u32,
    v260: u64,
    v261: u64,
    v262: u64,
    v263: f64,
    v264: i128,
    v265: f64,
    v266: f64,
    v267: i64,
    v268: i128,
    v269: i128,
    v27: i64,
    v270: i32,
    v271: i32,
    v272: i8,
    v273: i8,
    v274: f64,
    v275: i128,
    v276: i8,
    v277: bool,
    v278: i128,
    v279: i128,
    v28: i64,
    v280: u64,
    v281: f64,
    v282: i64,
    v283: i128,
    v284: u64,
    v285: f64,
    v286: f64,
    v287: i64,
    v288: i128,
    v289: i128,
    v29: i64,
    v290: i128,
    v291: i128,
    v292: u32,
    v293: u64,
    v295: i64,
    v296: i128,
    v297: i128,
    v299: u64,
    v3: u64,
    v30: u64,
    v300: i128,
    v302: i64,
    v303: i64,
    v304: u64,
    v306: u64,
    v307: i64,
    v308: i64,
    v309: i128,
    v31: i8,
    v310: i128,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i128,
    v316: i64,
    v317: i64,
    v318: f64,
    v319: u64,
    v32: u64,
    v320: u64,
    v323: i8,
    v324: i64,
    v326: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: u64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i32,
    v341: i32,
    v342: i32,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: u64,
    v350: i64,
    v351: u64,
    v352: i64,
    v353: u64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: u64,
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
    v370: u64,
    v371: u64,
    v372: u64,
    v373: i64,
    v374: u64,
    v375: i64,
    v376: bool,
    v377: u64,
    v378: i64,
    v379: i8,
    v38: i128,
    v380: i8,
    v381: i8,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: u64,
    v387: i64,
    v388: i64,
    v389: u64,
    v39: i128,
    v390: u64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: u32,
    v398: i64,
    v399: bool,
    v4: i64,
    v400: i64,
    v401: i64,
    v402: u64,
    v403: i128,
    v405: i64,
    v406: i64,
    v407: u32,
    v408: i64,
    v409: i64,
    v41: u64,
    v410: i128,
    v411: i32,
    v412: u8,
    v413: i64,
    v414: u64,
    v415: u64,
    v416: u32,
    v417: u64,
    v418: i64,
    v419: i64,
    v42: i128,
    v420: i32,
    v421: i32,
    v422: i32,
    v423: i32,
    v424: i64,
    v425: u32,
    v426: i128,
    v427: i64,
    v428: u32,
    v429: u64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i128,
    v433: i128,
    v435: u64,
    v436: i128,
    v438: u8,
    v439: i64,
    v44: u64,
    v440: u32,
    v441: i64,
    v442: u64,
    v443: i64,
    v444: i64,
    v445: i128,
    v446: i128,
    v448: u64,
    v449: i128,
    v451: u64,
    v452: i64,
    v454: i64,
    v455: u64,
    v457: i64,
    v458: u64,
    v46: u64,
    v460: i64,
    v461: u64,
    v463: i64,
    v464: u64,
    v465: u32,
    v466: u64,
    v468: i64,
    v469: i64,
    v47: u64,
    v470: i128,
    v471: i128,
    v473: u64,
    v474: i128,
    v475: i128,
    v477: bool,
    v478: i64,
    v479: u64,
    v48: i128,
    v480: u64,
    v481: u64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: u64,
    v487: u64,
    v488: u64,
    v489: i32,
    v490: i64,
    v491: u64,
    v492: i64,
    v493: i32,
    v494: bool,
    v495: f64,
    v496: i32,
    v497: i64,
    v498: f64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i8,
    v504: u32,
    v505: u64,
    v507: i128,
    v508: i128,
    v509: u64,
    v511: i64,
    v512: f64,
    v513: f32,
    v514: f32,
    v515: f32,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: u64,
    v52: i64,
    v520: i64,
    v521: i32,
    v522: i32,
    v523: i64,
    v524: i64,
    v525: u64,
    v526: i64,
    v527: i64,
    v528: i8,
    v529: i64,
    v53: u64,
    v530: u64,
    v531: i64,
    v532: i128,
    v533: i64,
    v534: u64,
    v535: i64,
    v536: i128,
    v537: i64,
    v538: i128,
    v539: i128,
    v54: i64,
    v540: i128,
    v541: i128,
    v542: i128,
    v543: i128,
    v544: f32,
    v545: f32,
    v546: i128,
    v547: f32,
    v548: f32,
    v549: i128,
    v55: i64,
    v550: i128,
    v551: i128,
    v552: f64,
    v553: i64,
    v554: i32,
    v555: i64,
    v556: u32,
    v557: u32,
    v558: u64,
    v559: i32,
    v56: u64,
    v560: i16,
    v561: i64,
    v562: i64,
    v563: u32,
    v564: i32,
    v565: i16,
    v566: i64,
    v567: f32,
    v568: i64,
    v569: i64,
    v57: i64,
    v570: f32,
    v571: i64,
    v572: u64,
    v573: u64,
    v574: i64,
    v575: i64,
    v576: u64,
    v577: u64,
    v578: u32,
    v579: u64,
    v58: i32,
    v580: u64,
    v581: u64,
    v582: i64,
    v583: i64,
    v584: u64,
    v585: u64,
    v587: i64,
    v588: i64,
    v589: i64,
    v59: u64,
    v590: i16,
    v591: i64,
    v592: u64,
    v593: u8,
    v594: u64,
    v595: i64,
    v596: i64,
    v597: f64,
    v598: f64,
    v599: f64,
    v6: i64,
    v60: i64,
    v600: f32,
    v601: u64,
    v602: u64,
    v603: u64,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: i8,
    v609: u64,
    v61: u64,
    v610: i8,
    v611: u64,
    v612: bool,
    v613: i64,
    v614: i64,
    v615: u64,
    v616: i64,
    v617: i64,
    v618: u32,
    v619: u64,
    v620: u64,
    v621: i8,
    v622: i8,
    v623: i64,
    v624: u64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: u64,
    v63: i64,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: bool,
    v636: u32,
    v637: i64,
    v638: i64,
    v639: u64,
    v64: i64,
    v640: u64,
    v641: i64,
    v642: f64,
    v643: f32,
    v644: i64,
    v645: i64,
    v646: u64,
    v647: u64,
    v648: f64,
    v649: i64,
    v65: i128,
    v650: f32,
    v651: f64,
    v652: f32,
    v653: f32,
    v654: i64,
    v655: f32,
    v656: i64,
    v657: i64,
    v658: f64,
    v659: f64,
    v66: i128,
    v660: f64,
    v661: i64,
    v662: i64,
    v663: i64,
    v664: u64,
    v665: u64,
    v666: i64,
    v667: i64,
    v668: u64,
    v669: u64,
    v670: u64,
    v671: i64,
    v672: i64,
    v673: u64,
    v674: i64,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: f32,
    v68: u64,
    v680: f32,
    v681: f32,
    v682: i128,
    v683: i128,
    v684: i128,
    v685: i128,
    v686: i128,
    v687: i128,
    v688: i128,
    v689: i128,
    v69: i128,
    v690: i128,
    v691: i128,
    v692: i128,
    v693: i128,
    v694: i128,
    v695: i64,
    v696: i64,
    v697: i64,
    v698: i64,
    v699: i64,
    v7: i64,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: bool,
    v704: i64,
    v705: u64,
    v706: i64,
    v707: i8,
    v708: bool,
    v709: u64,
    v71: i64,
    v710: i64,
    v711: f32,
    v712: f32,
    v713: f32,
    v714: i128,
    v715: i128,
    v716: i128,
    v717: i128,
    v718: i128,
    v719: i128,
    v72: u32,
    v720: i128,
    v721: i128,
    v722: i128,
    v723: i128,
    v724: i128,
    v725: i128,
    v726: i128,
    v727: i64,
    v728: i64,
    v729: i64,
    v73: i64,
    v730: i64,
    v731: i64,
    v732: i64,
    v733: i64,
    v734: u64,
    v735: u64,
    v736: i64,
    v737: i64,
    v738: i64,
    v739: u64,
    v74: u64,
    v740: i64,
    v741: i64,
    v742: i64,
    v743: i64,
    v744: i64,
    v745: i64,
    v746: i64,
    v747: u32,
    v748: u32,
    v749: i64,
    v750: i64,
    v751: i128,
    v752: f32,
    v753: i128,
    v754: i64,
    v755: i64,
    v756: i64,
    v757: i64,
    v758: u64,
    v76: u64,
    v760: i64,
    v761: u64,
    v762: u64,
    v764: i64,
    v765: u64,
    v767: i64,
    v768: i64,
    v769: i64,
    v77: i64,
    v770: u64,
    v771: i64,
    v772: i64,
    v773: i64,
    v774: i64,
    v775: i64,
    v776: u64,
    v777: i64,
    v779: i128,
    v78: i128,
    v780: i128,
    v782: u64,
    v783: i128,
    v785: i64,
    v786: i64,
    v787: u64,
    v788: i32,
    v789: i64,
    v79: i128,
    v790: u32,
    v791: u64,
    v793: i128,
    v794: i128,
    v795: i64,
    v796: i64,
    v797: i64,
    v798: u64,
    v799: i128,
    v80: i64,
    v800: i64,
    v801: i64,
    v802: i64,
    v803: u64,
    v804: i64,
    v805: u64,
    v806: u64,
    v808: i128,
    v809: i128,
    v81: i64,
    v811: u64,
    v812: i128,
    v814: i64,
    v815: i64,
    v816: f32,
    v817: i64,
    v818: i64,
    v819: i64,
    v82: i128,
    v820: i64,
    v821: u64,
    v822: u64,
    v823: i64,
    v824: i32,
    v825: i64,
    v826: i64,
    v827: i64,
    v828: f32,
    v829: f32,
    v83: u32,
    v830: f32,
    v831: f32,
    v832: f32,
    v833: f32,
    v834: f32,
    v835: i128,
    v836: i128,
    v837: f32,
    v838: f32,
    v839: i128,
    v84: u64,
    v840: i128,
    v841: i128,
    v842: i128,
    v843: f32,
    v844: i128,
    v845: i128,
    v846: i128,
    v847: i128,
    v848: i128,
    v849: i128,
    v850: i128,
    v851: f32,
    v852: i128,
    v853: i128,
    v854: i128,
    v855: i128,
    v856: i64,
    v857: i64,
    v858: i64,
    v859: i64,
    v86: f64,
    v860: i64,
    v861: f32,
    v862: f32,
    v863: f32,
    v864: f32,
    v865: f32,
    v866: f32,
    v867: f32,
    v868: f32,
    v869: f32,
    v870: f32,
    v871: f32,
    v872: f32,
    v873: f32,
    v874: f32,
    v875: f32,
    v876: f64,
    v877: f64,
    v878: f32,
    v879: i64,
    v88: i8,
    v880: i64,
    v882: i64,
    v883: i128,
    v885: i64,
    v886: i64,
    v887: i128,
    v888: f32,
    v889: i128,
    v89: i64,
    v890: f32,
    v891: i128,
    v892: i128,
    v893: i128,
    v894: i128,
    v895: i128,
    v896: f32,
    v897: f32,
    v898: f32,
    v899: i128,
    v9: i64,
    v90: i64,
    v900: i128,
    v901: i128,
    v902: i128,
    v903: i128,
    v904: i128,
    v905: i128,
    v906: i128,
    v907: i128,
    v908: i128,
    v909: i128,
    v91: i64,
    v910: i128,
    v911: i128,
    v912: i128,
    v913: i128,
    v914: f64,
    v915: i64,
    v916: i64,
    v917: i64,
    v918: i64,
    v919: f32,
    v92: i64,
    v920: i64,
    v921: i64,
    v922: i16,
    v923: i64,
    v924: i64,
    v926: i32,
    v927: i64,
    v928: i64,
    v929: i128,
    v93: i64,
    v930: i64,
    v931: i64,
    v932: i64,
    v933: i32,
    v934: i64,
    v935: i32,
    v936: i64,
    v937: i64,
    v938: i64,
    v939: i64,
    v94: i8,
    v940: i64,
    v941: u64,
    v942: i64,
    v943: i64,
    v944: i64,
    v945: i32,
    v948: i64,
    v949: i128,
    v95: i8,
    v950: i128,
    v951: u64,
    v952: i128,
    v954: u64,
    v955: u64,
    v956: i64,
    v957: i128,
    v958: i64,
    v959: i64,
    v96: i64,
    v960: i128,
    v961: i64,
    v962: i64,
    v963: u64,
    v964: i64,
    v965: u64,
    v966: u64,
    v967: u64,
    v968: u64,
    v969: i64,
    v97: i64,
    v970: u64,
    v971: i64,
    v972: i64,
    v973: i64,
    v974: i64,
    v975: i64,
    v976: i64,
    v977: i64,
    v978: i64,
    v979: i64,
    v98: i64,
    v980: i64,
    v981: i64,
    v982: i64,
    v983: i64,
    v984: i64,
    v985: i64,
    v986: i64,
    v987: i64,
    v988: u64,
    v989: i128,
    v99: i64,
    v990: i128,
    v991: i8,
    v992: u64,
    v993: i64,
    v994: u64,
    v995: u64,
    v996: i64,
    v997: i64,
    v998: u64,
    v999: i128,
    x: i64,
}

// split-helper 1/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part0(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_685ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v105;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // _BOOL8 v1162;
            l.v3 = ((l.a3 as i64) as u64);
            l.v4 = l.a2;
            l.v5 = l.a1;
            l.v277 = ((if (((l.a1.wrapping_add(90_i64)).wrapping_add(11_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1078 = ((l.a3 as i64) as u64);
            return Some(if ((l.v277 as i64) != 0_i64) { 1 } else { 12 });
        }
        1 => {
            let _ = (((l.a1.wrapping_add(90_i64)).wrapping_add(11_i64)), 1_i64);
            l.v6 = ((l.a1.wrapping_add(70_i64)).wrapping_add(0_i64));
            l.v7 = ((l.a1.wrapping_add(70_i64)).wrapping_add(1_i64));
            return Some(if (l.v7 != 0_i64) { 2 } else { 7 });
        }
        2 => {
            l.i = 0_i64;
            return Some(3);
        }
        3 => {
            return Some(if (l.i != l.v7) { 4 } else { 6 });
        }
        4 => {
            l.v9 = (l.v6.wrapping_add(l.i));
            let _ = sub_685ab0(&[l.v9]);
            let _ = free(&[l.v9]);
            return Some(3);
        }
        5 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(3);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(if (((l.v5.wrapping_add(69_i64)).wrapping_add(1_i64)) != 0_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = free(&[l.v6]);
            return Some(9);
        }
        9 => {
            let _ = (((l.v5.wrapping_add(69_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v5.wrapping_add(70_i64)).wrapping_add(0_i64)), 8_i64);
            let _ = (((l.v5.wrapping_add(70_i64)).wrapping_add(1_i64)), 0_i64);
            l.v10 = ((l.v5.wrapping_add(89_i64)).wrapping_add(0_i64));
            l.v3 = ((l.v1078 as i64) as u64);
            l.v4 = l.a2;
            return Some(if (l.v10 != 0_i64) { 10 } else { 11 });
        }
        10 => {
            let _ = sub_685ab0(&[((l.v5.wrapping_add(89_i64)).wrapping_add(0_i64))]);
            let _ = free(&[l.v10]);
            return Some(11);
        }
        11 => {
            let _ = (((l.v5.wrapping_add(89_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v5.wrapping_add(73_i64)).wrapping_add(0_i64)), 0_i64);
            l.v11 = (_mm_cvtsi32_si128(&[((l.v5.wrapping_add(73_i64)).wrapping_add(1_i64))]) as i128);
            let _ = (((l.v5.wrapping_add(73_i64)).wrapping_add(2_i64)), 0_i64);
            let _ = (((l.v5.wrapping_add(73_i64)).wrapping_add(3_i64)), _mm_cvtsi128_si32(&[(l.v11 as i64)]));
            return Some(12);
        }
        12 => {
            l.v1072 = (sub_b68380(&[l.a1]) as f64);
            l.v12 = ((l.v3 as i64) as u64);
            l.v13 = ((l.v3 as i64).wrapping_add(4216_i64));
            l.v14 = malloc(&[((4_i64.wrapping_mul(l.v13)).wrapping_add(4_i64))]);
            return Some(if (l.v14 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            let _ = sub_16c973(&[4_i64, ((4_i64.wrapping_mul(l.v13)).wrapping_add(4_i64))]);
            return Some(1022);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v1099 = (l.v13.wrapping_add(1_i64));
            l.v1100 = l.v14;
            l.v1101 = (0_i64 as u64);
            l.v19 = ((((l.v5.wrapping_add(90_i64)).wrapping_add(9_i64)) | ((l.v12 as i64).wrapping_add(4028_i64))) as i8);
            l.v20 = ((l.v12 as i64).wrapping_add(4696_i64));
            return Some(if ((((l.v5.wrapping_add(90_i64)).wrapping_add(12_i64)) & 1_i64) != 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v20 = ((l.v5.wrapping_add(90_i64)).wrapping_add(10_i64));
            return Some(17);
        }
        17 => {
            l.v21 = (l.v20 as i8);
            l.v22 = (((l.v12 as i64).wrapping_add(5250_i64)) as u8);
            l.v1147 = (((l.v12 as i64).wrapping_add(3736_i64)) as u64);
            l.v1148 = (((l.v12 as i64).wrapping_add(3736_i64)) as u64);
            l.v1060 = ((((((l.v1060 as i64) >> 8) << 8) | (((l.v19 as i64) as u8) as i64))) as f32);
            l.v1149 = ((l.v19 as i64) as i8);
            let _ = (((l.v1098 as i64).wrapping_add(0_i64)), (l.v21 as i64));
            l.v1150 = ((l.v21 as i64) as i8);
            l.v1051 = ((l.v22 as i64) as u8);
            l.v1151 = ((l.v22 as i64) as u8);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)), ((l.v12 as i64).wrapping_add(3672_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), ((l.v12 as i64).wrapping_add(3670_i64)));
            l.v23 = ((((l.v5.wrapping_add(90_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)) as i32);
            l.v24 = (((l.v5.wrapping_add(90_i64)).wrapping_add(15_i64)) as i32);
            let _ = (((l.v5.wrapping_add(90_i64)).wrapping_add(15_i64)), ((l.v12 as i64).wrapping_add(3672_i64)));
            let _ = ((((l.v5.wrapping_add(90_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)), ((l.v12 as i64).wrapping_add(3670_i64)));
            l.v1005 = l.v5;
            return Some(if ((l.v23 as i64) != 2_i64) { 18 } else { 66 });
        }
        18 => {
            l.v25 = ((((l.v24 as i64).wrapping_shl((16_i64 as u32))) | (l.v23 as i64)) as u32);
            return Some(if (((l.v25 as i64) & 16777215_i64) != (((((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_shl((16_i64 as u32))) & 16777215_i64) | ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)))) { 19 } else { 65 });
        }
        19 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v25 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v25 as i64).wrapping_shr((8_i64 as u32))));
            return Some(if (((l.v1078 as i64).wrapping_add(4224_i64)) == 1_i64) { 20 } else { 63 });
        }
        20 => {
            l.v26 = (((l.v1078 as i64).wrapping_add(4228_i64)) as u32);
            l.v27 = (((l.v1078 as i64).wrapping_add(4208_i64)).wrapping_sub(4616_i64));
            l.v28 = (4616_i64.wrapping_mul(l.v13));
            return Some(21);
        }
        21 => {
            return Some(if (l.v28 != 0_i64) { 22 } else { 62 });
        }
        22 => {
            l.v29 = (l.v27.wrapping_add(4616_i64));
            l.v28 = (l.v28 as i64).wrapping_sub(4616_i64);
            l.v277 = ((if ((l.v27.wrapping_add(9144_i64)) == (l.v26 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v27 = (l.v27 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v277 as i64) != 0_i64) { 23 } else { 61 });
        }
        23 => {
            l.v30 = ((l.v29.wrapping_add(493_i64)) as u64);
            l.v31 = (1_i64 as i8);
            return Some(if (((l.v30 as i64) >= (l.v29.wrapping_add(87_i64))) || (((({ l.v32 = (((l.v29.wrapping_add(86_i64)).wrapping_add((8_i64.wrapping_mul((l.v30 as i64))))) as u64); (l.v32 as i64) }) & -9223372036854775808_i64) != 0_i64) || ({ let _ = ({ l.v28 = ((l.v1078 as i64).wrapping_add(4072_i64)); (l.v28 as i64) }); ((l.v32 as i64) >= (l.v28.wrapping_add(32_i64))) }))) { 24 } else { 28 });
        }
        24 => {
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(62);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(35);
        }
        28 => {
            l.v28 = (l.v28.wrapping_add(24_i64));
            l.v33 = (2696_i64.wrapping_mul((l.v32 as i64)));
            return Some(if ((l.v28.wrapping_add((l.v33.wrapping_add(2671_i64)))) != 0_i64) { 29 } else { 30 });
        }
        29 => {
            l.v34 = 2_i64;
            return Some(31);
        }
        30 => {
            l.v28 = (l.v28 as i64).wrapping_add(l.v33);
            l.v34 = (l.v28.wrapping_add(2649_i64));
            return Some(31);
        }
        31 => {
            l.v997 = l.v34;
            l.v31 = (0_i64 as i8);
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(62);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v35 = (sub_109d660(&[((l.v1005.wrapping_add(82_i64)).wrapping_add(0_i64)), ((l.v1005.wrapping_add(82_i64)).wrapping_add(1_i64)), (l.v26 as i64), l.v28]) as u64);
            l.v36 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v37 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(1_i64));
            l.v38 = (_mm_cvtsi32_si128(&[((l.v35 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v39 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v38 as i64), (l.v38 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = 0_i64;
            return Some(36);
        }
        36 => {
            return Some(if true { 37 } else { 46 });
        }
        37 => {
            l.v41 = ((l.v37 & (l.v35 as i64)) as u64);
            l.v42 = (_mm_loadu_si128(&[(l.v36.wrapping_add((l.v41 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v42 as i64), (l.v39 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 39 } else { 41 });
        }
        38 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(36);
        }
        39 => {
            return Some(46);
        }
        _ => None,
    }
}

// split-helper 2/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part1(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_24fc00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v42 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(64);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v35 = ((l.j.wrapping_add(((l.v41 as i64).wrapping_add(16_i64)))) as u64);
            return Some(36);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 55 });
        }
        48 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-536_i64.wrapping_mul((l.v37 & ((l.v41 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v26 as i64) == (l.v36.wrapping_add((0_i64.wrapping_sub(536_i64))))) { 49 } else { 51 });
        }
        49 => {
            return Some(55);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(42);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(47);
        }
        55 => {
            return Some(if ((l.v31 as i64) == 0_i64) { 56 } else { 59 });
        }
        56 => {
            l.v43 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v997));
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(l.v997)) != l.v43) { 57 } else { 58 });
        }
        57 => {
            l.v44 = ((0_i64.wrapping_add(l.v36)) as u64);
            let _ = (((l.v44 as i64).wrapping_sub(528_i64)), l.v43);
            let _ = (((l.v44 as i64).wrapping_sub(520_i64)), (l.v30 as i64));
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(62);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(21);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v5 = l.v1005;
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = (((l.v5.wrapping_add(72_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v13 != 0_i64) { 67 } else { 1614 });
        }
        67 => {
            l.mm = ((l.v1078 as i64) as u64);
            l.v46 = (((l.v1078 as i64).wrapping_add(4208_i64)) as u64);
            l.v1073 = (((l.v46 as i64).wrapping_add((4616_i64.wrapping_mul(l.v13)))) as u64);
            l.v1168 = (l.v5.wrapping_add(80_i64));
            l.v1140 = ((((((l.v1140 as i64) >> 8) << 8) | ((((l.v1078 as i64).wrapping_add(4698_i64)) as u8) as i64))) as i128);
            l.x = ((l.v1078 as i64).wrapping_add(4080_i64));
            l.v1131 = ((((l.v1078 as i64).wrapping_add(3670_i64)) | (((l.v1078 as i64).wrapping_add(3672_i64)).wrapping_shl((16_i64 as u32)))) as u32);
            l.v1167 = (l.v5.wrapping_add(1_i64));
            l.v1166 = ((l.v1078 as i64).wrapping_add(1392_i64));
            l.v1165 = ((l.v1078 as i64).wrapping_add(1400_i64));
            l.v1164 = ((l.v1078 as i64).wrapping_add(1408_i64));
            l.v1144 = ((l.v1078 as i64).wrapping_add(1376_i64));
            l.v1143 = ((l.v1078 as i64).wrapping_add(1368_i64));
            l.v1089 = ((l.v1078 as i64).wrapping_add(1056_i64));
            let _ = ((l.v1157 as i64), ((l.v1078 as i64).wrapping_add(1064_i64)));
            l.v1145 = ((l.v1078 as i64).wrapping_add(4072_i64));
            l.v1163 = 288230376151711742_i64;
            l.v1084 = (-2_i64 as i32);
            return Some(68);
        }
        68 => {
            l.v17 = (l.v46 as i64);
            l.v46 = ((l.v46 as i64).wrapping_add(4616_i64) as u64);
            return Some(if ((l.v17.wrapping_add(4550_i64)) == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(68);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v58 = ((l.v17.wrapping_add(1132_i64)) as i32);
            l.v59 = ((l.v1101 as i64) as u64);
            l.v998 = (l.v17 as u64);
            return Some(if ((l.v1101 as i64) == l.v1099) { 72 } else { 73 });
        }
        72 => {
            let _ = sub_24fc00(&[l.v1099]);
            l.v17 = (l.v998 as i64);
            return Some(73);
        }
        73 => {
            l.v60 = (l.v17.wrapping_add(4528_i64));
            let _ = ((l.v1100.wrapping_add((l.v59 as i64))), (l.v58 as i64));
            l.v56 = (((l.v59 as i64).wrapping_add(1_i64)) as u64);
            l.v1101 = ((l.v56 as i64) as u64);
            l.v5 = l.v1005;
            return Some(if ((l.v17.wrapping_add(4546_i64)) == 0_i64) { 74 } else { 154 });
        }
        74 => {
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) != 0_i64) { 75 } else { 96 });
        }
        75 => {
            l.v56 = (l.v60 as u64);
            l.v61 = (sub_109d660(&[((l.v1005.wrapping_add(82_i64)).wrapping_add(0_i64)), ((l.v1005.wrapping_add(82_i64)).wrapping_add(1_i64)), (l.v56 as i64), (l.mm as i64)]) as u64);
            l.v17 = (l.v998 as i64);
            l.v63 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v64 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(1_i64));
            l.v65 = (_mm_cvtsi32_si128(&[((l.v61 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v66 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v65 as i64), (l.v65 as i64)]), 0_i64]), 68_i64]) as i128);
            l.k = 0_i64;
            return Some(76);
        }
        76 => {
            return Some(if true { 77 } else { 86 });
        }
        77 => {
            l.v68 = ((l.v64 & (l.v61 as i64)) as u64);
            l.v69 = (_mm_loadu_si128(&[(l.v63.wrapping_add((l.v68 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v69 as i64), (l.v66 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 79 } else { 81 });
        }
        78 => {
            l.k = (l.k as i64).wrapping_add(16_i64);
            return Some(76);
        }
        79 => {
            return Some(86);
        }
        _ => None,
    }
}

// split-helper 3/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part2(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184ae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d2f4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_685ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_68bd70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fde4f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v69 as i64), -1_i64])]) != 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(97);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v61 = ((l.k.wrapping_add(((l.v68 as i64).wrapping_add(16_i64)))) as u64);
            return Some(76);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if true { 88 } else { 95 });
        }
        88 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v56 as i64) == (l.v63.wrapping_sub(((536_i64.wrapping_mul((l.v64 & ((l.v68 as i64).wrapping_add(0_i64))))).wrapping_sub(536_i64))))) { 89 } else { 91 });
        }
        89 => {
            return Some(95);
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(82);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(87);
        }
        95 => {
            return Some(153);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if (0_i64 != 0_i64) { 98 } else { 102 });
        }
        98 => {
            let _ = sub_18d2f4(&[]);
            l.v17 = (l.v998 as i64);
            return Some(if (0_i64 != 1_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(155);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(106);
        }
        102 => {
            return Some(if (0_i64 != 1_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(155);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 8_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            l.v71 = l.v17;
            let _ = sub_68bd70(&[l.dest, (l.v17.wrapping_add(3208_i64))]);
            let _ = sub_fde4f0(&[l.dest, (l.v71.wrapping_add(1568_i64)), l.ptr, 0_i64]);
            let _ = sub_685ab0(&[l.dest]);
            l.v72 = ((l.v71.wrapping_add(1132_i64)) as u32);
            l.v74 = (sub_109d660(&[((l.v1005.wrapping_add(76_i64)).wrapping_add(0_i64)), ((l.v1005.wrapping_add(76_i64)).wrapping_add(1_i64)), (l.v72 as i64), l.v73]) as u64);
            l.v76 = (((l.v74 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.mm = (((l.v1005.wrapping_add(74_i64)).wrapping_add(0_i64)) as u64);
            l.v77 = ((l.v1005.wrapping_add(74_i64)).wrapping_add(1_i64));
            l.v78 = (_mm_cvtsi32_si128(&[((l.v74 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v79 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v78 as i64), (l.v78 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v80 = 0_i64;
            l.v81 = (l.v74 as i64);
            return Some(107);
        }
        107 => {
            return Some(if true { 108 } else { 125 });
        }
        108 => {
            let _ = (0_i64, (l.v77 & l.v81));
            l.v82 = (_mm_loadu_si128(&[((l.mm as i64).wrapping_add(0_i64))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v82 as i64), (l.v79 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(125);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v82 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 113 } else { 124 });
        }
        113 => {
            return Some(if (((l.v1005.wrapping_add(75_i64)).wrapping_add(0_i64)) == 0_i64) { 114 } else { 115 });
        }
        114 => {
            l.v758 = ((l.v74 as i64) as u64);
            let _ = sub_184ae0(&[(l.v1005.wrapping_add(74_i64)), (l.v1005.wrapping_add(76_i64))]);
            l.v74 = ((l.v758 as i64) as u64);
            l.v60 = ((l.v998 as i64).wrapping_add(4528_i64));
            l.mm = (((l.v1005.wrapping_add(74_i64)).wrapping_add(0_i64)) as u64);
            l.v77 = ((l.v1005.wrapping_add(74_i64)).wrapping_add(1_i64));
            return Some(115);
        }
        115 => {
            l.v84 = ((l.v77 & (l.v74 as i64)) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.mm as i64).wrapping_add((l.v84 as i64)))])]));
            return Some(if (0_i64 != 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v86 = ((l.v1072 as i64) as f64);
            return Some(120);
        }
        117 => {
            l.v757 = 16_i64;
            return Some(118);
        }
        118 => {
            l.v84 = ((l.v77 & (l.v757.wrapping_add((l.v84 as i64)))) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.mm as i64).wrapping_add((l.v84 as i64)))])]));
            l.v86 = ((l.v1072 as i64) as f64);
            l.v757 = (l.v757 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 118 } else { 119 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part3(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v77 & ((l.v84 as i64).wrapping_add(0_i64))));
            l.v88 = (((l.mm as i64).wrapping_add(0_i64)) as i8);
            return Some(if ((l.v88 as i64) >= 0_i64) { 121 } else { 122 });
        }
        121 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[(l.mm as i64)])]));
            l.v86 = ((l.v1072 as i64) as f64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v88 = (((l.mm as i64).wrapping_add(0_i64)) as i8);
            return Some(122);
        }
        122 => {
            let _ = (0_i64, (l.v77 & (0_i64.wrapping_sub(16_i64))));
            let _ = (((l.mm as i64).wrapping_add(0_i64)), (l.v76 as i64));
            let _ = (((l.mm as i64).wrapping_add((0_i64.wrapping_add(16_i64)))), (l.v76 as i64));
            l.v17 = ((l.mm as i64).wrapping_sub((16_i64.wrapping_mul(0_i64))));
            let _ = ((l.v17.wrapping_sub(4_i64)), (l.v72 as i64));
            let _ = ((l.v17.wrapping_sub(1_i64)), (l.v86 as i64));
            let _ = ((l.v1005.wrapping_add(75_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v1005.wrapping_add(75_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v88 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            return Some(135);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v81 = (l.v80.wrapping_add((0_i64.wrapping_add(16_i64))));
            l.v80 = (l.v80 as i64).wrapping_add(16_i64);
            return Some(107);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if true { 127 } else { 134 });
        }
        127 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v77 & (0_i64.wrapping_add(0_i64))))));
            l.v17 = ((l.mm as i64).wrapping_sub(0_i64));
            return Some(if (((l.mm as i64).wrapping_sub((0_i64.wrapping_sub(16_i64)))) == (l.v72 as i64)) { 128 } else { 130 });
        }
        128 => {
            return Some(134);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v83 = ((0_i64.wrapping_sub(1_i64)) as u32);
            l.v83 = ((((((l.v83 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as u32);
            let _ = (0_i64, (l.v83 as i64));
            return Some(if ((l.v83 as i64) == 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(112);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(126);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v89 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) && (((l.v1072 as i64).wrapping_sub((l.v17.wrapping_sub(1_i64)))) < ((3000.0_f64).to_bits() as i64))) { 136 } else { 144 });
        }
        136 => {
            l.v90 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v91 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(137);
        }
        137 => {
            return Some(if ((l.v91.wrapping_sub(1_i64)) != 0_i64) { 138 } else { 139 });
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v91 = (l.v91 as i64).wrapping_add(3_i64);
            l.v89 = (l.v89 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v89 != 0_i64) { 137 } else { 140 });
        }
        140 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = free(&[l.v90]);
            return Some(142);
        }
        142 => {
            return Some(68);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v92 = l.v60;
            l.v56 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 145 } else { 150 });
        }
        145 => {
            l.v93 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(146);
        }
        146 => {
            return Some(if ((l.v93.wrapping_sub(1_i64)) != 0_i64) { 147 } else { 148 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v93 = (l.v93 as i64).wrapping_add(3_i64);
            l.v89 = (l.v89 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v89 != 0_i64) { 146 } else { 149 });
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 151 } else { 152 });
        }
        151 => {
            let _ = free(&[(l.v56 as i64)]);
            return Some(152);
        }
        152 => {
            l.v60 = l.v92;
            l.v17 = (l.v998 as i64);
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v94 = ((l.v17.wrapping_add(4546_i64)) as i8);
            l.v95 = (1_i64 as i8);
            return Some(if (((l.v94 as i64) == 1_i64) && ((l.v1140 as i64) != 0_i64)) { 156 } else { 178 });
        }
        156 => {
            l.v96 = l.v1089;
            return Some(if (l.v1089 != 0_i64) { 157 } else { 177 });
        }
        157 => {
            l.v97 = (l.v1157 as i64);
            return Some(158);
        }
        158 => {
            return Some(if (2_i64 != 0_i64) { 159 } else { 176 });
        }
        159 => {
            l.v98 = (8_i64.wrapping_mul((l.v96.wrapping_add(450_i64))));
            l.v99 = -1_i64;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part4(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if (l.v98 == 0_i64) { 161 } else { 166 });
        }
        161 => {
            l.v99 = (l.v96.wrapping_add(450_i64));
            l.v17 = (l.v998 as i64);
            l.v101 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v101 as i64) != 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(179);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(172);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v100 = (((if (l.v60 > (l.v96.wrapping_add(((8_i64.wrapping_mul(l.v99)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v60 < (l.v96.wrapping_add(((8_i64.wrapping_mul(l.v99)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v99 = (l.v99 as i64).wrapping_add(1_i64) as i64;
            l.v98 = (l.v98 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v100 as i64) == 1_i64) { 160 } else { 167 });
        }
        167 => {
            return Some(if ((l.v100 as i64) != 0_i64) { 168 } else { 174 });
        }
        168 => {
            l.v17 = (l.v998 as i64);
            l.v101 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v101 as i64) != 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(179);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v96 = (l.v96.wrapping_add(((8_i64.wrapping_mul(l.v99)).wrapping_add(456_i64))));
            return Some(158);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(176);
        }
        175 => {
            return Some(158);
        }
        176 => {
            l.v95 = (((l.v96.wrapping_add(((32_i64.wrapping_mul(l.v99)).wrapping_add(30_i64)))) | ((l.v96.wrapping_add(((32_i64.wrapping_mul(l.v99)).wrapping_add(29_i64)))) ^ 1_i64)) as i8);
            l.v17 = (l.v998 as i64);
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v102 = (((l.v95 as i64) & (((l.v1098 as i64).wrapping_add(0_i64)) & (l.v94 as i64))) as u8);
            return Some(if ((l.v102 as i64) != 1_i64) { 180 } else { 183 });
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v124 = (0_i64 as u8);
            return Some(204);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v103 = (l.v17.wrapping_add(400_i64));
            return Some(if ((l.v103 < 0_i64) || (l.v103 >= (l.x.wrapping_add(32_i64)))) { 184 } else { 192 });
        }
        184 => {
            l.v56 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 185 } else { 191 });
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(if ((((l.v1060 as i64) as u8) as i64) != 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(181);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(200);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v56 = (0_i64 as u64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(196);
        }
        192 => {
            l.v56 = (((l.x.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul(l.v103)))) as u64);
            return Some(if (0_i64 == 0_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(186);
        }
        194 => {
            return Some(195);
        }
        195 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(196);
        }
        196 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.ptr);
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            l.v17 = (l.v998 as i64);
            return Some(if ((((l.v1060 as i64) as u8) as i64) != 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(181);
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

// split-helper 6/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part5(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_68bf40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = (((l.v104 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((((l.v56 as i64).wrapping_add(312_i64)) != ((0.0_f64).to_bits() as i64)) || (((l.v56 as i64).wrapping_add(320_i64)) != ((0.0_f64).to_bits() as i64))) { 201 } else { 203 });
        }
        201 => {
            return Some(181);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v124 = (((((_mm_cmpeq_sd(&[((l.v56 as i64).wrapping_add(328_i64)), (l.v104 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as u8);
            return Some(204);
        }
        204 => {
            let _ = (0_i64, (if (((l.v1005.wrapping_add(89_i64)).wrapping_add(0_i64)) != 0_i64) { 1_i64 } else { 0_i64 }));
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), (l.v102 as i64));
            l.v106 = l.v17;
            l.s2 = sub_68bf40(&[l.v17, (l.v102 as i64), (l.v124 as i64), 0_i64]);
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) != 0_i64) { 205 } else { 249 });
        }
        205 => {
            l.v107 = l.v60;
            l.v108 = ((l.v1005.wrapping_add(82_i64)).wrapping_add(0_i64));
            l.v109 = ((l.v1005.wrapping_add(82_i64)).wrapping_add(1_i64));
            l.v110 = (l.v107 as u32);
            l.v111 = (sub_109d660(&[l.v108, l.v109, l.v107, l.v54]) as u64);
            l.v113 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v56 = (((l.v1005.wrapping_add(80_i64)).wrapping_add(1_i64)) as u64);
            l.v114 = (_mm_cvtsi32_si128(&[((l.v111 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v115 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v114 as i64), (l.v114 as i64)]), 0_i64]), 68_i64]) as i128);
            l.m = 0_i64;
            return Some(206);
        }
        206 => {
            return Some(if true { 207 } else { 216 });
        }
        207 => {
            l.v117 = (((l.v56 as i64) & (l.v111 as i64)) as u64);
            l.v118 = (_mm_loadu_si128(&[(l.v113.wrapping_add((l.v117 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v118 as i64), (l.v115 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 209 } else { 211 });
        }
        208 => {
            l.m = (l.m as i64).wrapping_add(16_i64);
            return Some(206);
        }
        209 => {
            return Some(216);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v118 as i64), -1_i64])]) != 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(229);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v111 = ((l.m.wrapping_add(((l.v117 as i64).wrapping_add(16_i64)))) as u64);
            return Some(206);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(if true { 218 } else { 225 });
        }
        218 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v120 = (-536_i64.wrapping_mul(((l.v56 as i64) & ((l.v117 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v110 as i64) == (l.v113.wrapping_add((l.v120.wrapping_sub(536_i64))))) { 219 } else { 221 });
        }
        219 => {
            return Some(225);
        }
        220 => {
            return Some(221);
        }
        221 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(212);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(217);
        }
        225 => {
            let _ = (0_i64, (l.v113.wrapping_add(l.v120)));
            return Some(if ((0_i64.wrapping_sub(56_i64)) == l.s2) { 226 } else { 228 });
        }
        226 => {
            l.v151 = (0_i64 != 0_i64);
            l.v4 = l.a2;
            return Some(357);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v53 = (sub_109d660(&[l.v108, l.v109, (l.v110 as i64), l.m]) as u64);
            l.v122 = (_mm_cvtsi32_si128(&[((l.v53 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v123 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v122 as i64), (l.v122 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v54 = 0_i64;
            l.v46 = (((l.v998 as i64).wrapping_add(4616_i64)) as u64);
            return Some(230);
        }
        230 => {
            return Some(if true { 231 } else { 239 });
        }
        231 => {
            l.v47 = (((l.v56 as i64) & (l.v53 as i64)) as u64);
            l.v48 = (_mm_loadu_si128(&[(l.v113.wrapping_add((l.v47 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v48 as i64), (l.v123 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(239);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v52 = 2_i64;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v48 as i64), -1_i64])]) != 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(251);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v53 = ((l.v54.wrapping_add(((l.v47 as i64).wrapping_add(16_i64)))) as u64);
            l.v54 = (l.v54 as i64).wrapping_add(16_i64);
            return Some(230);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part6(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_68c570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7111f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_713190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if true { 241 } else { 248 });
        }
        241 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v50 = (-536_i64.wrapping_mul(((l.v56 as i64) & ((l.v47 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v110 as i64) == (l.v113.wrapping_add((l.v50.wrapping_sub(536_i64))))) { 242 } else { 244 });
        }
        242 => {
            return Some(248);
        }
        243 => {
            return Some(244);
        }
        244 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(235);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(240);
        }
        248 => {
            l.v55 = (l.v50.wrapping_add(l.v113));
            l.v52 = (l.v55.wrapping_sub(528_i64));
            l.v56 = ((l.v55.wrapping_sub(520_i64)) as u64);
            return Some(250);
        }
        249 => {
            l.v110 = (l.v60 as u32);
            l.v52 = 2_i64;
            l.v46 = ((l.v106.wrapping_add(4616_i64)) as u64);
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v4 = l.a2;
            l.v57 = (l.v110 as i64);
            l.v5 = l.v1005;
            let _ = sub_7111f0(&[l.v1005, l.a2, l.v57, l.v54]);
            return Some(if (((l.v1005.wrapping_add(90_i64)).wrapping_add(8_i64)) != 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(68);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v125 = ((l.v1147 as i64) as i32);
            let _ = sub_713190(&[l.ptr, l.v1005, (l.v998 as i64), (l.v1147 as i64), (l.v1051 as i64)]);
            let _ = sub_68c570(&[l.v1173, l.a2, (l.v998 as i64), (l.v125 as i64), (((l.v1060 as i64) as u8) as i64), l.ptr, ((l.v1055 as i64).wrapping_add(0_i64)), l.s2]);
            l.v126 = ((if (l.v52 == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v127 = 0_i64;
            return Some(if (l.v52 == 2_i64) { 255 } else { 256 });
        }
        255 => {
            l.v52 = 0_i64;
            return Some(256);
        }
        256 => {
            return Some(if (((l.v102 as i64) & (l.v126 as i64)) == 1_i64) { 257 } else { 263 });
        }
        257 => {
            l.v56 = (((l.v998 as i64).wrapping_add(3944_i64)) as u64);
            l.v128 = ((l.v998 as i64).wrapping_add(688_i64));
            l.v127 = (((((l.v1131 as i64) as u64) >> 16) as u16) as i64);
            l.v101 = ((if ((l.v56 as i64) < ((l.v998 as i64).wrapping_add(696_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (((((l.v1131 as i64) as u64) >> 16) as u8) as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v1131 as i64));
            return Some(if (((l.v101 as i64) != 0_i64) && (((({ l.v129 = ((l.v128.wrapping_add((8_i64.wrapping_mul((l.v56 as i64))))) as u64); (l.v129 as i64) }) & -9223372036854775808_i64) == 0_i64) && ({ let _ = ({ l.v127 = l.v1145; (l.v127 as i64) }); ((l.v129 as i64) < (l.v1145.wrapping_add(32_i64))) }))) { 258 } else { 261 });
        }
        258 => {
            l.v127 = (l.v1145.wrapping_add(24_i64));
            l.v130 = (2696_i64.wrapping_mul((l.v129 as i64)));
            l.v131 = 2_i64;
            return Some(if ((l.v127.wrapping_add((l.v130.wrapping_add(2671_i64)))) == 0_i64) { 259 } else { 260 });
        }
        259 => {
            l.v127 = (l.v127 as i64).wrapping_add(l.v130);
            l.v131 = (l.v127.wrapping_add(2649_i64));
            return Some(260);
        }
        260 => {
            l.v52 = ((l.dest.wrapping_add(0_i64)).wrapping_add(l.v131));
            return Some(262);
        }
        261 => {
            l.v52 = 0_i64;
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            let _ = ((l.v1173.wrapping_add(0_i64)), l.v52);
            let _ = ((l.v1173.wrapping_add(1_i64)), (l.v56 as i64));
            l.v132 = (((l.v998 as i64).wrapping_add(4528_i64)) as u32);
            l.v133 = (l.v1173.wrapping_add(26_i64));
            l.v134 = (l.v1173.wrapping_add(27_i64));
            l.v135 = (sub_109d660(&[((l.v1005.wrapping_add(88_i64)).wrapping_add(0_i64)), ((l.v1005.wrapping_add(88_i64)).wrapping_add(1_i64)), (l.v132 as i64), l.v127]) as u64);
            l.v137 = (((l.v135 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v138 = ((l.v1005.wrapping_add(86_i64)).wrapping_add(0_i64));
            l.v139 = ((l.v1005.wrapping_add(86_i64)).wrapping_add(1_i64));
            l.v140 = (_mm_cvtsi32_si128(&[((l.v135 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v141 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v140 as i64), (l.v140 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v142 = 0_i64;
            l.v143 = (l.v135 as i64);
            return Some(264);
        }
        264 => {
            return Some(if true { 265 } else { 339 });
        }
        265 => {
            l.v144 = (l.v139 & l.v143);
            l.v145 = (_mm_loadu_si128(&[(l.v138.wrapping_add(l.v144))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v145 as i64), (l.v141 as i64)])]));
            l.v147 = ((l.v998 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(339);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.v149 = _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v145 as i64), -1_i64])]);
            return Some(if (l.v149 != 0_i64) { 270 } else { 338 });
        }
        270 => {
            return Some(if (((l.v1005.wrapping_add(87_i64)).wrapping_add(0_i64)) != 0_i64) { 271 } else { 276 });
        }
        271 => {
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(280);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v762 = ((l.v135 as i64) as u64);
            l.v152 = sub_1846ab0(&[l.v149, l.v144, l.v142]);
            l.v135 = ((l.v762 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v153 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(281);
        }
        276 => {
            l.v761 = ((l.v135 as i64) as u64);
            let _ = sub_184580(&[(l.v1005.wrapping_add(86_i64)), (l.v1005.wrapping_add(88_i64)), l.v142]);
            l.v135 = ((l.v761 as i64) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) != 1_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(275);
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

// split-helper 8/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part7(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_move_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_188670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v152 = __readfsqword(&[4294967272_i64]);
            l.v153 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(281);
        }
        281 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v152.wrapping_add(1_i64))]);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.dest.wrapping_add(4_i64)), 0_i64);
            l.v154 = ((l.v1005.wrapping_add(86_i64)).wrapping_add(0_i64));
            l.v155 = ((l.v1005.wrapping_add(86_i64)).wrapping_add(1_i64));
            l.v156 = ((l.v155 & (l.v135 as i64)) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v154.wrapping_add((l.v156 as i64)))])]));
            return Some(if (0_i64 == 0_i64) { 282 } else { 285 });
        }
        282 => {
            l.v760 = 16_i64;
            return Some(283);
        }
        283 => {
            l.v156 = ((l.v155 & (l.v760.wrapping_add((l.v156 as i64)))) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v154.wrapping_add((l.v156 as i64)))])]));
            l.v760 = (l.v760 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 283 } else { 284 });
        }
        284 => {
            return Some(285);
        }
        285 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v155 & ((l.v156 as i64).wrapping_add(0_i64))));
            l.v159 = ((l.v154.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v159 as i64) >= 0_i64) { 286 } else { 287 });
        }
        286 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v154])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v159 = ((l.v154.wrapping_add(0_i64)) as i8);
            return Some(287);
        }
        287 => {
            let _ = ((l.v154.wrapping_add(0_i64)), (l.v137 as i64));
            let _ = (((l.v154.wrapping_add(1_i64)).wrapping_add((l.v155 & (0_i64.wrapping_sub(16_i64))))), (l.v137 as i64));
            l.v150 = (l.v154.wrapping_sub((56_i64.wrapping_mul(0_i64))));
            let _ = (((l.v150.wrapping_add(-4_i64)).wrapping_add(2_i64)), (l.v132 as i64));
            l.v160 = ((l.dest.wrapping_add(1_i64)) as i128);
            let _ = ((l.v150.wrapping_sub(52_i64)), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v150.wrapping_sub(36_i64)), (l.v160 as i64));
            let _ = (((l.v150.wrapping_add(-2_i64)).wrapping_add(3_i64)), ((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)));
            let _ = (((l.v150.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v152);
            let _ = (((l.v150.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v153 as i64));
            let _ = ((l.v1005.wrapping_add(87_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v1005.wrapping_add(87_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v159 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v147 = ((l.v998 as i64) as u64);
            l.v4 = l.a2;
            return Some(if (l.v134 == 0_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(352);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v161 = (l.v133.wrapping_add((328_i64.wrapping_mul(l.v134))));
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), l.v161);
            return Some(292);
        }
        292 => {
            return Some(if ((l.v133.wrapping_add(152_i64)) != 2_i64) { 293 } else { 335 });
        }
        293 => {
            l.s2a = (l.v133.wrapping_add(192_i64));
            l.v162 = ((l.v133.wrapping_add(200_i64)) as u64);
            l.v163 = (l.v133.wrapping_add(256_i64));
            l.v164 = (sub_5891a0(&[((l.v150.wrapping_add(-1_i64)).wrapping_add(0_i64)), ((l.v150.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.v163]) as u64);
            l.v147 = ((l.v998 as i64) as u64);
            l.v166 = ((l.v164 as i64) as u64);
            l.v167 = (((l.v164 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v168 = ((l.v150.wrapping_add(-3_i64)).wrapping_add(0_i64));
            l.v169 = ((l.v150.wrapping_add(-3_i64)).wrapping_add(1_i64));
            l.v170 = (_mm_cvtsi32_si128(&[(l.v167 as i64)]) as i128);
            l.v171 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v170 as i64), (l.v170 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v172 = 0_i64;
            l.v173 = (l.v166 as i64);
            return Some(294);
        }
        294 => {
            return Some(if true { 295 } else { 311 });
        }
        295 => {
            l.v174 = (l.v169 & l.v173);
            l.v175 = (_mm_loadu_si128(&[(l.v168.wrapping_add(l.v174))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v175 as i64), (l.v171 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(311);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v175 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 300 } else { 310 });
        }
        300 => {
            return Some(if (((l.v150.wrapping_add(-2_i64)).wrapping_add(0_i64)) == 0_i64) { 301 } else { 302 });
        }
        301 => {
            let _ = sub_188670(&[(l.v150.wrapping_add(-3_i64)), (l.v150.wrapping_add(-1_i64)), l.v172]);
            l.v147 = ((l.v998 as i64) as u64);
            l.v168 = ((l.v150.wrapping_add(-3_i64)).wrapping_add(0_i64));
            l.v169 = ((l.v150.wrapping_add(-3_i64)).wrapping_add(1_i64));
            return Some(302);
        }
        302 => {
            l.v182 = (_mm_loadl_epi64(&[(l.v133.wrapping_add(264_i64))]) as i128);
            l.v183 = (l.v169 & (l.v166 as i64));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v168.wrapping_add(l.v183))])]));
            return Some(if (0_i64 == 0_i64) { 303 } else { 306 });
        }
        303 => {
            l.v200 = 16_i64;
            return Some(304);
        }
        304 => {
            l.v183 = (l.v169 & (l.v200.wrapping_add(l.v183)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v168.wrapping_add(l.v183))])]));
            l.v200 = (l.v200 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 304 } else { 305 });
        }
        305 => {
            return Some(306);
        }
        306 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v169 & (l.v183.wrapping_add(0_i64))));
            l.v186 = ((l.v168.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v186 as i64) >= 0_i64) { 307 } else { 308 });
        }
        307 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v168])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v186 = ((l.v168.wrapping_add(0_i64)) as i8);
            return Some(308);
        }
        308 => {
            l.v180 = (l.v133.wrapping_add(264_i64));
            let _ = ((l.v168.wrapping_add(0_i64)), (l.v167 as i64));
            let _ = (((l.v168.wrapping_add(1_i64)).wrapping_add((l.v169 & (0_i64.wrapping_sub(16_i64))))), (l.v167 as i64));
            l.v179 = (l.v168.wrapping_sub((40_i64.wrapping_mul(0_i64))));
            let _ = (((l.v179.wrapping_add(-3_i64)).wrapping_add(1_i64)), l.v163);
            let _ = ((l.v179.wrapping_add(-2_i64)), _mm_move_epi64(&[(l.v182 as i64)]));
            l.v181 = l.s2a;
            let _ = (((l.v179.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.s2a);
            let _ = (((l.v179.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v162 as i64));
            let _ = ((l.v150.wrapping_add(-2_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v150.wrapping_sub(2_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v186 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            return Some(321);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v173 = (l.v172.wrapping_add((l.v174.wrapping_add(16_i64))));
            l.v172 = (l.v172 as i64).wrapping_add(16_i64);
            return Some(294);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(if true { 313 } else { 320 });
        }
        313 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v177 = (-5_i64.wrapping_mul((l.v169 & (l.v174.wrapping_add(0_i64)))));
            return Some(if (((l.v168.wrapping_add(-2_i64)).wrapping_add((l.v177.wrapping_sub(1_i64)))) == l.v163) { 314 } else { 316 });
        }
        314 => {
            return Some(320);
        }
        315 => {
            return Some(316);
        }
        316 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 317 } else { 319 });
        }
        317 => {
            return Some(299);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(312);
        }
        _ => None,
    }
}

// split-helper 9/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part8(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_move_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_685370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_685ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_71bcd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c880d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v179 = (l.v168.wrapping_add((8_i64.wrapping_mul(l.v177))));
            l.v180 = (l.v133.wrapping_add(264_i64));
            l.v181 = l.s2a;
            return Some(321);
        }
        321 => {
            l.v187 = (l.v180 as i128);
            l.v4 = l.a2;
            return Some(if (((l.v179.wrapping_add(-2_i64)) == (l.v187 as i64)) && ((((l.v179.wrapping_add(-1_i64)).wrapping_add(1_i64)) == (l.v162 as i64)) && ({ let _ = ({ l.v188 = ((l.v179.wrapping_add(-1_i64)).wrapping_add(0_i64)); (l.v188 as i64) }); ({ let _ = ({ l.s2b = ((l.v179.wrapping_add(-2_i64)) as f64); (l.s2b as i64) }); ({ let _ = ({ l.v1075 = (l.v180 as i128); (l.v1075 as i64) }); ({ let _ = ({ l.v189 = (bcmp(&[l.v188, l.v181, (l.v162 as i64)]) as i32); (l.v189 as i64) }); ({ let _ = ({ l.v187 = ((l.v1075 as i64) as i128); (l.v187 as i64) }); ({ let _ = ({ l.v147 = ((l.v998 as i64) as u64); (l.v147 as i64) }); ((l.v189 as i64) == 0_i64) }) }) }) }) }) }))) { 322 } else { 333 });
        }
        322 => {
            l.v195 = (((l.v179.wrapping_add(-2_i64)).wrapping_add(1_i64)) as f64);
            l.v5 = l.v1005;
            l.v161 = ((l.v1055 as i64).wrapping_add(0_i64));
            return Some(if ((l.v195 as i64) > ((0.0_f64).to_bits() as i64)) { 323 } else { 332 });
        }
        323 => {
            l.v197 = (sub_1fa22b0(&[l.v192, l.v193, l.v190, l.v191, l.v194, (l.v998 as i64), fmax(&[((l.s2b as i64).wrapping_add((l.v195 as i64))), ((0.0_f64).to_bits() as i64)])]) as f64);
            l.v147 = ((l.v998 as i64) as u64);
            l.v198 = (0_i64 as u64);
            return Some(if ((l.v197 as i64) >= ((0.0_f64).to_bits() as i64)) { 324 } else { 325 });
        }
        324 => {
            l.v198 = ((l.v197 as i64) as u64);
            return Some(325);
        }
        325 => {
            return Some(if ((l.v197 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 326 } else { 327 });
        }
        326 => {
            l.v198 = (-1_i64 as u64);
            return Some(327);
        }
        327 => {
            l.v199 = ((l.v133.wrapping_add(232_i64)) as u64);
            return Some(if ((l.v199 as i64) < (l.v198 as i64)) { 328 } else { 329 });
        }
        328 => {
            l.v198 = ((l.v133.wrapping_add(232_i64)) as u64);
            return Some(329);
        }
        329 => {
            return Some(if ((l.v198 as i64) != (l.v133.wrapping_add(224_i64))) { 330 } else { 331 });
        }
        330 => {
            let _ = ((l.v133.wrapping_add(224_i64)), (l.v198 as i64));
            let _ = sub_c880d0(&[l.a2, (l.v133.wrapping_add(152_i64)), (l.v197 as i64), (l.v199 as i64), l.v196, (l.v998 as i64)]);
            l.v147 = ((l.v998 as i64) as u64);
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(334);
        }
        333 => {
            let _ = ((l.v179.wrapping_add(-2_i64)), _mm_move_epi64(&[(l.v187 as i64)]));
            let _ = (((l.v179.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v181);
            let _ = (((l.v179.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v162 as i64));
            l.v5 = l.v1005;
            l.v161 = ((l.v1055 as i64).wrapping_add(0_i64));
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v133 = (l.v133 as i64).wrapping_add(328_i64);
            return Some(if (l.v133 != l.v161) { 292 } else { 336 });
        }
        336 => {
            return Some(352);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v143 = (l.v142.wrapping_add((l.v144.wrapping_add(16_i64))));
            l.v142 = (l.v142 as i64).wrapping_add(16_i64);
            return Some(264);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(if true { 341 } else { 348 });
        }
        341 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v148 = (-56_i64.wrapping_mul((l.v139 & (l.v144.wrapping_add(0_i64)))));
            return Some(if ((l.v138.wrapping_add((l.v148.wrapping_sub(56_i64)))) == (l.v132 as i64)) { 342 } else { 344 });
        }
        342 => {
            return Some(348);
        }
        343 => {
            return Some(344);
        }
        344 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 345 } else { 347 });
        }
        345 => {
            return Some(269);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(340);
        }
        348 => {
            l.v150 = (l.v148.wrapping_add(l.v138));
            l.v4 = l.a2;
            return Some(if (l.v134 != 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(291);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(if (((l.v147 as i64).wrapping_add(4546_i64)) != 0_i64) { 353 } else { 354 });
        }
        353 => {
            let _ = ((l.v5.wrapping_add(0_i64)), 1_i64);
            l.v202 = ((l.v1072 as i64) as f64);
            let _ = ((l.v5.wrapping_add(1_i64)), (l.v1072 as i64));
            l.v203 = l.v1167;
            let _ = ((l.v1167.wrapping_add(2_i64)), (l.v1174 as i64));
            let _ = (l.v203, (l.v1173.wrapping_add(60_i64)));
            let _ = ((l.v5.wrapping_add(2_i64)), (l.v202 as i64));
            return Some(354);
        }
        354 => {
            let _ = sub_71bcd0(&[l.dest]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 2_i64) { 355 } else { 356 });
        }
        355 => {
            let _ = sub_685370(&[l.dest]);
            return Some(356);
        }
        356 => {
            let _ = sub_685ab0(&[l.ptr]);
            l.v151 = ((if (((l.v5.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(357);
        }
        357 => {
            l.mm = (2_i64 as u64);
            l.v1079 = 2_i64;
            let _ = (0_i64, (l.v998 as i64));
            return Some(if ((l.v151 as i64) != 0_i64) { 358 } else { 363 });
        }
        358 => {
            l.v5 = l.v1005;
            l.v46 = (((l.v998 as i64).wrapping_add(4616_i64)) as u64);
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(597);
        }
        _ => None,
    }
}

// split-helper 10/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part9(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let pow = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(447);
        }
        362 => {
            return Some(363);
        }
        363 => {
            l.v204 = ((l.v998 as i64).wrapping_add(408_i64));
            l.s2c = (((l.v998 as i64).wrapping_add(416_i64)) as f64);
            l.v205 = ((l.v998 as i64).wrapping_add(424_i64));
            let _ = (l.v1080, ((l.v998 as i64).wrapping_add(432_i64)));
            let _ = (((l.v1085 as i64).wrapping_add(0_i64)), ((l.v998 as i64).wrapping_add(448_i64)));
            l.v206 = ((l.v998 as i64).wrapping_add(456_i64));
            l.v1075 = (((l.v998 as i64).wrapping_add(464_i64)) as i128);
            l.v1074 = (((l.v998 as i64).wrapping_add(480_i64)) as i128);
            l.v1052 = (((l.v998 as i64).wrapping_add(496_i64)) as u64);
            l.v1076 = (((l.v998 as i64).wrapping_add(488_i64)) as i128);
            l.v1055 = (((l.v998 as i64).wrapping_add(504_i64)) as i128);
            l.v1008 = (((l.v998 as i64).wrapping_add(506_i64)) as u8);
            l.v1027 = (((l.v998 as i64).wrapping_add(505_i64)) as u8);
            l.src = (((l.v998 as i64).wrapping_add(504_i64)) as u8);
            l.v207 = (((l.v998 as i64).wrapping_add(4528_i64)) as u32);
            l.v208 = (sub_109d660(&[((l.v1005.wrapping_add(82_i64)).wrapping_add(0_i64)), ((l.v1005.wrapping_add(82_i64)).wrapping_add(1_i64)), (l.v207 as i64), 2_i64]) as u64);
            l.v209 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.mm = (((l.v1005.wrapping_add(80_i64)).wrapping_add(1_i64)) as u64);
            l.v210 = (_mm_cvtsi32_si128(&[((l.v208 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v211 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v210 as i64), (l.v210 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            return Some(364);
        }
        364 => {
            return Some(if true { 365 } else { 436 });
        }
        365 => {
            l.v212 = (((l.mm as i64) & (l.v208 as i64)) as u64);
            l.v213 = (_mm_loadu_si128(&[(l.v209.wrapping_add((l.v212 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v213 as i64), (l.v211 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 367 } else { 431 });
        }
        366 => {
            let _ = (0_i64, 16_i64);
            return Some(364);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(if true { 369 } else { 376 });
        }
        369 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-536_i64.wrapping_mul(((l.mm as i64) & ((l.v212 as i64).wrapping_add(0_i64))))));
            let _ = (0_i64, (l.v998 as i64));
            l.v214 = ((l.s2c as i64) as f64);
            return Some(if ((l.v207 as i64) == (l.v209.wrapping_add((0_i64.wrapping_sub(536_i64))))) { 370 } else { 372 });
        }
        370 => {
            return Some(376);
        }
        371 => {
            return Some(372);
        }
        372 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(432);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(368);
        }
        376 => {
            l.v215 = ((0_i64.wrapping_add(l.v209)) as u64);
            return Some(if (l.v204 == 2_i64) { 377 } else { 379 });
        }
        377 => {
            return Some(440);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v216 = ((l.v1072 as i64) as f64);
            return Some(if ((l.v215 as i64) == 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(385);
        }
        382 => {
            return Some(383);
        }
        383 => {
            l.v217 = ((l.v215 as i64).wrapping_sub(512_i64));
            return Some(if (l.v217 == 2_i64) { 384 } else { 391 });
        }
        384 => {
            let _ = (((l.v215 as i64).wrapping_sub(512_i64)), l.v204);
            let _ = (((l.v215 as i64).wrapping_sub(504_i64)), (l.v214 as i64));
            let _ = (((l.v215 as i64).wrapping_sub(496_i64)), l.v205);
            l.v218 = (l.v1080 as i128);
            let _ = (((l.v215 as i64).wrapping_sub(488_i64)), l.v1080);
            l.v219 = ((l.v1085 as i64).wrapping_add(0_i64));
            let _ = (((l.v215 as i64).wrapping_sub(472_i64)), ((l.v1085 as i64).wrapping_add(0_i64)));
            let _ = (((l.v215 as i64).wrapping_sub(464_i64)), l.v206);
            l.si128 = (_mm_load_si128(&[(l.v1075 as i64)]) as i128);
            let _ = (((l.v215 as i64).wrapping_sub(456_i64)), (l.si128 as i64));
            l.v221 = (_mm_load_si128(&[(l.v1074 as i64)]) as i128);
            let _ = (((l.v215 as i64).wrapping_sub(440_i64)), (l.v221 as i64));
            let _ = (((l.v215 as i64).wrapping_sub(424_i64)), (l.v1052 as i64));
            l.v222 = (_mm_load_si128(&[(l.v1055 as i64)]) as i128);
            let _ = (((l.v215 as i64).wrapping_sub(416_i64)), ((l.v222 as i64).wrapping_add(0_i64)));
            let _ = (((l.v215 as i64).wrapping_sub(408_i64)), (l.v216 as i64));
            l.v1159 = ((l.v222 as i64) as i128);
            l.v1084 = (((l.v222 as i64).wrapping_add(4_i64)) as i32);
            l.v1049 = (((l.v222 as i64).wrapping_add(6_i64)) as i8);
            l.v1016 = (((l.v222 as i64).wrapping_add(7_i64)) as u8);
            l.v1121 = ((l.v214 as i64) as f64);
            l.v1120 = l.v205;
            l.v1094 = (l.v219 as f64);
            l.v1102 = l.v206;
            l.v1153 = ((l.v221 as i64) as i128);
            l.v1155 = (_mm_load_si128(&[(l.v1076 as i64)]) as i128);
            l.v1158 = ((l.v1052 as i64) as i128);
            l.v1007 = ((l.src as i64) as u8);
            l.v1006 = ((l.v1027 as i64) as u8);
            l.v1050 = ((l.v1008 as i64) as u8);
            l.v1079 = l.v204;
            l.v1139 = ((l.v218 as i64) as i128);
            l.v1152 = ((l.si128 as i64) as i128);
            return Some(385);
        }
        385 => {
            l.v4 = l.a2;
            l.v5 = l.v1005;
            return Some(386);
        }
        386 => {
            l.v46 = ((0_i64.wrapping_add(4616_i64)) as u64);
            return Some(if (((l.v5.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 387 } else { 389 });
        }
        387 => {
            return Some(597);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(447);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v263 = (pow(&[((0.75_f64).to_bits() as i64), (fmin(&[((250.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), ((l.v1072 as i64).wrapping_sub(((l.v215 as i64).wrapping_sub(408_i64))))])]).wrapping_mul(((0.06_f64).to_bits() as i64)))]) as f64);
            l.v264 = (0_i64 as i128);
            let _ = (((l.v264 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub((l.v263 as i64))));
            let _ = (((l.v215 as i64).wrapping_sub(408_i64)), (l.v1072 as i64));
            return Some(if ((l.v204 & 1_i64) != 0_i64) { 392 } else { 396 });
        }
        392 => {
            return Some(if ((l.v217 & 1_i64) != 0_i64) { 393 } else { 394 });
        }
        393 => {
            l.v266 = (((l.v215 as i64).wrapping_sub(504_i64)) as f64);
            let _ = (0_i64, (l.v1016 as i64));
            let _ = (0_i64, (l.v998 as i64));
            l.v265 = ((l.s2c as i64) as f64);
            return Some(395);
        }
        394 => {
            l.v265 = ((l.s2c as i64) as f64);
            l.v266 = ((l.s2c as i64) as f64);
            let _ = (0_i64, (l.v1016 as i64));
            let _ = (0_i64, (l.v998 as i64));
            return Some(395);
        }
        395 => {
            l.v1079 = 1_i64;
            l.v1121 = (((((l.v265 as i64).wrapping_sub((l.v266 as i64))).wrapping_mul(((l.v264 as i64).wrapping_add(0_i64)))).wrapping_add((l.v266 as i64))) as f64);
            return Some(397);
        }
        396 => {
            l.v1079 = 0_i64;
            let _ = (0_i64, (l.v1016 as i64));
            let _ = (0_i64, (l.v998 as i64));
            return Some(397);
        }
        397 => {
            l.v268 = (((l.v215 as i64).wrapping_sub(432_i64)) as i128);
            l.v269 = (_mm_load_si128(&[(l.v1055 as i64)]) as i128);
            l.v270 = (_mm_cvtsi128_si32(&[(l.v269 as i64)]) as i32);
            l.v1172 = ((l.v269 as i64) as i128);
            l.v271 = (((l.v269 as i64).wrapping_add(1_i64)) as i32);
            l.v272 = (((l.v269 as i64).wrapping_add(4_i64)) as i8);
            return Some(if ((l.v206 | l.v205) != 0_i64) { 398 } else { 399 });
        }
        398 => {
            l.v272 = (1_i64 as i8);
            return Some(399);
        }
        399 => {
            let _ = (((l.v215 as i64).wrapping_sub(8_i64)), (l.v272 as i64));
            return Some(if (((l.v270 as i64) & 16777216_i64) != 0_i64) { 400 } else { 405 });
        }
        _ => None,
    }
}

// split-helper 11/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part10(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srli_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if ((l.v205 & 1_i64) == 0_i64) { 401 } else { 403 });
        }
        401 => {
            l.v273 = (1_i64 as i8);
            l.v274 = (((0.0_f64).to_bits() as i64) as f64);
            l.v275 = (_mm_loadl_epi64(&[0_i64]) as i128);
            return Some(410);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            l.v273 = (1_i64 as i8);
            l.v274 = ((l.v1085 as i64) as f64);
            l.v275 = (_mm_load_si128(&[l.v1080]) as i128);
            return Some(409);
        }
        405 => {
            l.v274 = (((-0.38_f64).to_bits() as i64) as f64);
            l.v273 = (((l.v269 as i64).wrapping_add(4_i64)) as i8);
            l.v275 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((l.v205 & 1_i64) != 0_i64) { 406 } else { 408 });
        }
        406 => {
            return Some(404);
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
            l.v276 = ((l.v206 | (if (((l.v270 as i64) & 16777216_i64) != 0_i64) { 1_i64 } else { 0_i64 })) as i8);
            l.v277 = ((if ((l.v206 & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v5 = l.v1005;
            return Some(if ((l.v206 & 1_i64) == 0_i64) { 411 } else { 412 });
        }
        411 => {
            l.v1074 = (0_i64 as i128);
            return Some(412);
        }
        412 => {
            l.v4 = l.a2;
            return Some(if ((l.v277 as i64) != 0_i64) { 413 } else { 414 });
        }
        413 => {
            l.v1075 = (-4625196817309499392_i64 as i128);
            return Some(414);
        }
        414 => {
            l.v278 = (_mm_unpacklo_pd(&[(l.v264 as i64), (l.v264 as i64)]) as i128);
            return Some(if (((l.v273 as i64) & 1_i64) != 0_i64) { 415 } else { 419 });
        }
        415 => {
            l.v279 = ((l.v275 as i64) as i128);
            l.v280 = (((l.v215 as i64).wrapping_sub(496_i64)) as u64);
            return Some(if (((l.v280 as i64) & 1_i64) != 0_i64) { 416 } else { 417 });
        }
        416 => {
            l.v281 = (((l.v215 as i64).wrapping_sub(472_i64)) as f64);
            return Some(418);
        }
        417 => {
            l.v281 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(418);
        }
        418 => {
            l.v283 = (_mm_and_si128(&[_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_shuffle_epi32(&[(l.v280 as i64), 0_i64]), 31_i64]), 31_i64]), _mm_loadu_si128(&[((l.v215 as i64).wrapping_sub(488_i64))])]) as i128);
            l.v1139 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(l.v279 as i64), (l.v283 as i64)]), (l.v278 as i64)]), (l.v283 as i64)]) as i128);
            l.v1094 = (((((l.v274 as i64).wrapping_sub((l.v281 as i64))).wrapping_mul(((l.v264 as i64).wrapping_add(0_i64)))).wrapping_add((l.v281 as i64))) as f64);
            l.v282 = 1_i64;
            return Some(420);
        }
        419 => {
            l.v282 = 0_i64;
            return Some(420);
        }
        420 => {
            return Some(if (((l.v276 as i64) & 1_i64) != 0_i64) { 421 } else { 425 });
        }
        421 => {
            l.v284 = (((l.v215 as i64).wrapping_sub(464_i64)) as u64);
            return Some(if (((l.v284 as i64) & 1_i64) != 0_i64) { 422 } else { 423 });
        }
        422 => {
            l.v285 = (((l.v215 as i64).wrapping_sub(440_i64)) as f64);
            return Some(424);
        }
        423 => {
            l.v285 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(424);
        }
        424 => {
            l.v290 = (_mm_and_si128(&[_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_shuffle_epi32(&[(l.v284 as i64), 0_i64]), 31_i64]), 31_i64]), _mm_loadu_si128(&[((l.v215 as i64).wrapping_sub(456_i64))])]) as i128);
            let _ = (((l.v264 as i64).wrapping_add(0_i64)), ((((l.v264 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v1074 as i64).wrapping_sub((l.v285 as i64))))).wrapping_add((l.v285 as i64))));
            l.v287 = 1_i64;
            l.v289 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_sub_pd(&[(l.v1075 as i64), (l.v290 as i64)]), (l.v278 as i64)]), (l.v290 as i64)]) as i128);
            l.v286 = ((l.v1094 as i64) as f64);
            l.v288 = ((l.v1139 as i64) as i128);
            return Some(426);
        }
        425 => {
            l.v286 = ((l.v1094 as i64) as f64);
            l.v264 = ((l.v1094 as i64) as i128);
            l.v287 = 0_i64;
            l.v288 = ((l.v1139 as i64) as i128);
            l.v289 = ((l.v1139 as i64) as i128);
            return Some(426);
        }
        426 => {
            l.v1084 = ((l.v271 as i64) as i32);
            l.v291 = (_mm_add_pd(&[_mm_mul_pd(&[(l.v278 as i64), _mm_sub_pd(&[(l.v1076 as i64), (l.v268 as i64)])]), (l.v268 as i64)]) as i128);
            let _ = (((l.v215 as i64).wrapping_sub(512_i64)), l.v1079);
            let _ = (((l.v215 as i64).wrapping_sub(504_i64)), (l.v1121 as i64));
            l.v1120 = l.v282;
            let _ = (((l.v215 as i64).wrapping_sub(496_i64)), l.v282);
            let _ = (((l.v215 as i64).wrapping_sub(488_i64)), (l.v288 as i64));
            let _ = (((l.v215 as i64).wrapping_sub(472_i64)), (l.v286 as i64));
            l.v1102 = l.v287;
            let _ = (((l.v215 as i64).wrapping_sub(464_i64)), l.v287);
            l.v1152 = ((l.v289 as i64) as i128);
            let _ = (((l.v215 as i64).wrapping_sub(456_i64)), (l.v289 as i64));
            l.v1153 = ((l.v264 as i64) as i128);
            let _ = (((l.v215 as i64).wrapping_sub(440_i64)), ((l.v264 as i64).wrapping_add(0_i64)));
            let _ = (((l.v215 as i64).wrapping_sub(432_i64)), (l.v291 as i64));
            let _ = (0_i64, (l.src as i64));
            let _ = (((l.v215 as i64).wrapping_sub(416_i64)), (l.src as i64));
            let _ = (0_i64, (l.v1027 as i64));
            let _ = (((l.v215 as i64).wrapping_sub(415_i64)), (l.v1027 as i64));
            l.mm = ((l.v1008 as i64) as u64);
            let _ = (((l.v215 as i64).wrapping_sub(414_i64)), (l.v1008 as i64));
            l.v1171 = (_mm_load_si128(&[(l.v1055 as i64)]) as i128);
            l.v1049 = (((l.v1171 as i64).wrapping_add(6_i64)) as i8);
            let _ = (((l.v215 as i64).wrapping_sub(413_i64)), _mm_cvtsi128_si32(&[_mm_srli_epi64(&[(l.v1171 as i64), 24_i64])]));
            let _ = (((l.v215 as i64).wrapping_sub(409_i64)), 0_i64);
            l.v1155 = ((l.v291 as i64) as i128);
            l.v1158 = (_mm_unpackhi_pd(&[(l.v291 as i64), (l.v291 as i64)]) as i128);
            l.v1007 = ((l.src as i64) as u8);
            l.v1006 = ((l.v1027 as i64) as u8);
            l.v1050 = ((l.v1008 as i64) as u8);
            l.v46 = ((0_i64.wrapping_add(4616_i64)) as u64);
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) != 0_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(447);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(597);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(432);
        }
        432 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v213 as i64), -1_i64])]));
            let _ = (0_i64, (l.v998 as i64));
            l.v214 = ((l.s2c as i64) as f64);
            return Some(if (0_i64 != 0_i64) { 433 } else { 435 });
        }
        433 => {
            return Some(436);
        }
        434 => {
            return Some(435);
        }
        435 => {
            l.v208 = ((0_i64.wrapping_add(((l.v212 as i64).wrapping_add(16_i64)))) as u64);
            return Some(364);
        }
        436 => {
            l.v215 = (0_i64 as u64);
            return Some(if (l.v204 != 2_i64) { 437 } else { 439 });
        }
        437 => {
            return Some(380);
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

// split-helper 12/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part11(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v4 = l.a2;
            l.v5 = l.v1005;
            return Some(if ((l.v215 as i64) == 0_i64) { 441 } else { 443 });
        }
        441 => {
            return Some(386);
        }
        442 => {
            return Some(443);
        }
        443 => {
            let _ = (((l.v215 as i64).wrapping_sub(512_i64)), 2_i64);
            l.v46 = ((0_i64.wrapping_add(4616_i64)) as u64);
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 444 } else { 446 });
        }
        444 => {
            return Some(597);
        }
        445 => {
            return Some(446);
        }
        446 => {
            return Some(447);
        }
        447 => {
            l.v223 = ((0_i64.wrapping_add(4528_i64)) as u32);
            l.v224 = (sub_109d660(&[((l.v5.wrapping_add(82_i64)).wrapping_add(0_i64)), ((l.v5.wrapping_add(82_i64)).wrapping_add(1_i64)), (l.v223 as i64), (l.mm as i64)]) as u64);
            l.v225 = ((l.v5.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.mm = (((l.v5.wrapping_add(80_i64)).wrapping_add(1_i64)) as u64);
            l.v226 = (_mm_cvtsi32_si128(&[((l.v224 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v227 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v226 as i64), (l.v226 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            return Some(448);
        }
        448 => {
            return Some(if true { 449 } else { 458 });
        }
        449 => {
            l.v228 = (((l.mm as i64) & (l.v224 as i64)) as u64);
            l.v229 = (_mm_loadu_si128(&[(l.v225.wrapping_add((l.v228 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v229 as i64), (l.v227 as i64)])]));
            let _ = (0_i64, (l.v998 as i64));
            return Some(if (0_i64 != 0_i64) { 451 } else { 453 });
        }
        450 => {
            let _ = (0_i64, 16_i64);
            return Some(448);
        }
        451 => {
            return Some(458);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v229 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 455 } else { 457 });
        }
        455 => {
            return Some(597);
        }
        456 => {
            return Some(457);
        }
        457 => {
            l.v224 = ((0_i64.wrapping_add(((l.v228 as i64).wrapping_add(16_i64)))) as u64);
            return Some(448);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(if true { 460 } else { 467 });
        }
        460 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-536_i64.wrapping_mul(((l.mm as i64) & ((l.v228 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v223 as i64) == (l.v225.wrapping_add((0_i64.wrapping_sub(536_i64))))) { 461 } else { 463 });
        }
        461 => {
            return Some(467);
        }
        462 => {
            return Some(463);
        }
        463 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(454);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(459);
        }
        467 => {
            l.v17 = (0_i64.wrapping_add(l.v225));
            return Some(if (((l.v998 as i64).wrapping_add(408_i64)) == 2_i64) { 468 } else { 470 });
        }
        468 => {
            l.mm = ((l.v17.wrapping_sub(38_i64)) as u64);
            return Some(572);
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.mm = ((l.v17.wrapping_sub(38_i64)) as u64);
            return Some(if ((((l.v998 as i64).wrapping_add(509_i64)) == 0_i64) || ((((l.v998 as i64).wrapping_add(507_i64)) & 1_i64) != 0_i64)) { 471 } else { 571 });
        }
        471 => {
            return Some(if ((l.mm as i64) != -1_i64) { 472 } else { 474 });
        }
        472 => {
            return Some(597);
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.v1136 = 0_i64;
            l.v1137 = 4_i64;
            l.v1138 = (0_i64 as u64);
            l.v237 = (l.v17.wrapping_sub(39_i64));
            return Some(if (l.v237 == 0_i64) { 475 } else { 478 });
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v267 = (l.v17.wrapping_sub(304_i64));
            let _ = ((l.v267.wrapping_add(2_i64)), (l.v1138 as i64));
            let _ = (l.v267, l.v1136);
            let _ = ((l.v267.wrapping_add(1_i64)), l.v1137);
            l.v4 = l.a2;
            return Some(597);
        }
        477 => {
            return Some(478);
        }
        478 => {
            l.v238 = (l.v17.wrapping_sub(40_i64));
            l.v239 = (l.v238.wrapping_add((328_i64.wrapping_mul(l.v237))));
            l.v1028 = l.v17;
            l.srca = l.v239;
            return Some(479);
        }
        479 => {
            return Some(if (2_i64 != 0_i64) { 480 } else { 570 });
        }
        _ => None,
    }
}

// split-helper 13/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part12(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        480 => {
            let _ = (0_i64, (l.a2.wrapping_add(11380_i64)));
            return Some(if ((l.a2.wrapping_add(11376_i64)) == 0_i64) { 481 } else { 482 });
        }
        481 => {
            let _ = (0_i64, 0_i64);
            return Some(482);
        }
        482 => {
            let _ = (0_i64, (l.a2.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 483 } else { 485 });
        }
        483 => {
            return Some(1064);
        }
        484 => {
            return Some(485);
        }
        485 => {
            l.v240 = (l.a2.wrapping_add(11256_i64));
            l.mm = ((296_i64.wrapping_mul(0_i64)) as u64);
            return Some(if ((l.v240.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 486 } else { 488 });
        }
        486 => {
            return Some(592);
        }
        487 => {
            return Some(488);
        }
        488 => {
            l.v241 = ((l.mm as i64).wrapping_add(l.v240));
            let _ = (0_i64, (l.v238.wrapping_add(312_i64)));
            let _ = (0_i64, (l.v241.wrapping_add(64_i64)));
            return Some(if (0_i64 <= 0_i64) { 489 } else { 491 });
        }
        489 => {
            return Some(563);
        }
        490 => {
            return Some(491);
        }
        491 => {
            l.mm = ((l.v238.wrapping_add(316_i64)) as u64);
            l.v242 = (l.v241.wrapping_add(56_i64));
            return Some(if ((l.v242.wrapping_add((4_i64.wrapping_mul(0_i64)))) != (l.mm as i64)) { 492 } else { 494 });
        }
        492 => {
            return Some(563);
        }
        493 => {
            return Some(494);
        }
        494 => {
            let _ = (0_i64, (l.v241.wrapping_add(40_i64)));
            return Some(if (0_i64 <= 0_i64) { 495 } else { 497 });
        }
        495 => {
            return Some(1118);
        }
        496 => {
            return Some(497);
        }
        497 => {
            l.v243 = (l.v241.wrapping_add(32_i64));
            l.mm = ((432_i64.wrapping_mul(0_i64)) as u64);
            return Some(if ((l.v243.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(416_i64)))) == 0_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(563);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v244 = ((l.v243.wrapping_add(((l.mm as i64).wrapping_add(368_i64)))) as u64);
            l.mm = (4294967295_i64 as u64);
            return Some(if ((l.v244 as i64) == 4294967295_i64) { 501 } else { 503 });
        }
        501 => {
            return Some(563);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(if (0_i64 <= (l.v244 as i64)) { 504 } else { 505 });
        }
        504 => {
            let _ = sub_172658(&[(l.v244 as i64), 0_i64, 0_i64]);
            return Some(505);
        }
        505 => {
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), (l.v241.wrapping_add(40_i64)));
            let _ = (((l.v1075 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (0_i64 <= (l.v244 as i64)) { 506 } else { 507 });
        }
        506 => {
            let _ = sub_172658(&[(l.v244 as i64), ((l.v1075 as i64).wrapping_add(0_i64)), 0_i64]);
            return Some(507);
        }
        507 => {
            l.v1009 = l.v243;
            l.v245 = ((l.v243.wrapping_add(((432_i64.wrapping_mul((l.v244 as i64))).wrapping_add(376_i64)))) as u32);
            let _ = (((l.v1074 as i64).wrapping_add(0_i64)), l.v242);
            l.v246 = ((l.v242.wrapping_add((4_i64.wrapping_mul((l.v244 as i64))))) as i32);
            l.v247 = ((l.v241.wrapping_add(288_i64)) as i16);
            l.v248 = (malloc(&[48_i64]) as f64);
            return Some(if ((l.v248 as i64) == ((0.0_f64).to_bits() as i64)) { 508 } else { 510 });
        }
        508 => {
            return Some(1524);
        }
        509 => {
            return Some(510);
        }
        510 => {
            let _ = ((l.v248 as i64), (l.v244 as i64));
            let _ = (((l.v248 as i64).wrapping_add(4_i64)), (l.v246 as i64));
            let _ = (((l.v248 as i64).wrapping_add(8_i64)), (l.v247 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v248 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (0_i64, (l.v998 as i64));
            l.v17 = l.v1028;
            l.v249 = (((l.v1055 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v245 as i64) == -1_i64) { 511 } else { 512 });
        }
        511 => {
            l.v250 = 1_i64;
            l.v249 = ((((((l.v249 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(523);
        }
        512 => {
            l.s2d = ((l.v247 as i64) as i16);
            l.v250 = 1_i64;
            l.v251 = 20_i64;
            let _ = (0_i64, ((l.v1075 as i64).wrapping_add(0_i64)));
            let _ = (0_i64, ((l.v1074 as i64).wrapping_add(0_i64)));
            l.v252 = l.v1009;
            return Some(513);
        }
        513 => {
            let _ = (0_i64, (l.v245 as i64));
            return Some(if ((l.v249 as i64) <= (l.v245 as i64)) { 514 } else { 516 });
        }
        514 => {
            return Some(1815);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(if (0_i64 <= (l.v245 as i64)) { 517 } else { 519 });
        }
        517 => {
            return Some(1448);
        }
        518 => {
            return Some(519);
        }
        519 => {
            l.v253 = ((l.v252.wrapping_add(((432_i64.wrapping_mul((l.v245 as i64))).wrapping_add(376_i64)))) as u32);
            l.v254 = ((0_i64.wrapping_add((4_i64.wrapping_mul((l.v245 as i64))))) as i32);
            return Some(if (l.v250 == ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64))) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part13(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ba550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = sub_18ae00(&[l.dest, l.v250, 1_i64, 4_i64, 12_i64]);
            l.v252 = l.v1009;
            let _ = (0_i64, ((l.v1074 as i64).wrapping_add(0_i64)));
            l.v249 = (((l.v1055 as i64).wrapping_add(0_i64)) as u64);
            let _ = (0_i64, ((l.v1075 as i64).wrapping_add(0_i64)));
            l.v17 = l.v1028;
            let _ = (0_i64, (l.v998 as i64));
            l.v248 = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) as f64);
            return Some(521);
        }
        521 => {
            let _ = (((l.v248 as i64).wrapping_add((l.v251.wrapping_sub(8_i64)))), (l.v245 as i64));
            let _ = (((l.v248 as i64).wrapping_add((l.v251.wrapping_sub(4_i64)))), (l.v254 as i64));
            let _ = (((l.v248 as i64).wrapping_add(l.v251)), (l.s2d as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            l.v251 = (l.v251 as i64).wrapping_add(12_i64);
            l.v245 = ((l.v253 as i64) as u32);
            return Some(if ((l.v253 as i64) != -1_i64) { 513 } else { 522 });
        }
        522 => {
            l.v248 = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) as f64);
            l.v249 = ((((((l.v249 as i64) >> 8) << 8) | (((if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(523);
        }
        523 => {
            l.v255 = ((l.v248 as i64).wrapping_add((12_i64.wrapping_mul(l.v250))));
            l.v256 = (l.v17.wrapping_sub(43_i64));
            l.s2e = (l.v17.wrapping_sub(42_i64));
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), (l.v17.wrapping_sub(104_i64)));
            let _ = (((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v17.wrapping_sub(25_i64)));
            let _ = (((l.v1074 as i64).wrapping_add(0_i64)), (l.v17.wrapping_sub(24_i64)));
            l.v1010 = ((l.v17.wrapping_sub(46_i64)) as i16);
            l.v257 = (l.v248 as i64);
            return Some(524);
        }
        524 => {
            l.v258 = (l.v257 as u64);
            l.v259 = ((l.v257.wrapping_add(1_i64)) as u64);
            return Some(if (((l.v238.wrapping_add(120_i64)) != 1_i64) || (((l.v238.wrapping_add(124_i64)) != __PAIR64__(&[(l.v259 as i64), (l.v258 as i64)])) || ({ let _ = ({ l.mm = (((((l.v259 as i64) as u64) >> 32) as i64) as u64); (l.mm as i64) }); ((l.v238.wrapping_add(132_i64)) != (((((l.v259 as i64) as u64) >> 32) as u16) as i64)) }))) { 525 } else { 559 });
        }
        525 => {
            return Some(if ((l.v238.wrapping_add(296_i64)) == 2_i64) { 526 } else { 554 });
        }
        526 => {
            l.mm = (((((l.v259 as i64) as u64) >> 32) as i64) as u64);
            return Some(527);
        }
        527 => {
            return Some(if (l.s2e != 0_i64) { 528 } else { 535 });
        }
        528 => {
            let _ = (0_i64, 0_i64);
            return Some(529);
        }
        529 => {
            return Some(if (((l.v256.wrapping_add(0_i64)) != __PAIR64__(&[(l.v259 as i64), (l.v258 as i64)])) || ((l.v256.wrapping_add((0_i64.wrapping_add(8_i64)))) != (l.mm as i64))) { 530 } else { 534 });
        }
        530 => {
            let _ = (0_i64, 36_i64);
            return Some(if ((36_i64.wrapping_mul(l.s2e)) == 0_i64) { 531 } else { 533 });
        }
        531 => {
            return Some(536);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(529);
        }
        534 => {
            return Some(553);
        }
        535 => {
            return Some(536);
        }
        536 => {
            let _ = (((0_i64 as u8) as i64), (((l.v1055 as i64).wrapping_add(0_i64)) & (if ((l.v258 as i64) == ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64)) { 1_i64 } else { 0_i64 })));
            return Some(if ((0_i64 != 1_i64) || ((((l.v1074 as i64).wrapping_add(0_i64)) != (l.v259 as i64)) || ((l.v1010 as i64) != (l.mm as i64)))) { 537 } else { 552 });
        }
        537 => {
            let _ = (0_i64, (l.a2.wrapping_add(11380_i64)));
            return Some(if ((l.a2.wrapping_add(11376_i64)) == 0_i64) { 538 } else { 539 });
        }
        538 => {
            let _ = (0_i64, 0_i64);
            return Some(539);
        }
        539 => {
            let _ = (0_i64, (l.a2.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 540 } else { 542 });
        }
        540 => {
            return Some(1064);
        }
        541 => {
            return Some(542);
        }
        542 => {
            l.mm = ((l.a2.wrapping_add(11256_i64)) as u64);
            return Some(if (((l.mm as i64).wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 543 } else { 545 });
        }
        543 => {
            return Some(592);
        }
        544 => {
            return Some(545);
        }
        545 => {
            l.v260 = (((296_i64.wrapping_mul(0_i64)).wrapping_add((l.mm as i64))) as u64);
            let _ = (0_i64, ((l.v260 as i64).wrapping_add(40_i64)));
            return Some(if (0_i64 <= (l.v258 as i64)) { 546 } else { 547 });
        }
        546 => {
            let _ = sub_172658(&[l.v257, 0_i64, 0_i64]);
            return Some(547);
        }
        547 => {
            l.mm = (((l.v260 as i64).wrapping_add(32_i64)) as u64);
            let _ = (0_i64, (432_i64.wrapping_mul((l.v258 as i64))));
            return Some(if (((l.mm as i64).wrapping_add(((432_i64.wrapping_mul((l.v258 as i64))).wrapping_add(405_i64)))) != 0_i64) { 548 } else { 551 });
        }
        548 => {
            l.v261 = ((0_i64.wrapping_add((l.mm as i64))) as u64);
            let _ = (((l.v261 as i64).wrapping_add(405_i64)), 0_i64);
            l.v262 = ((l.v1138 as i64) as u64);
            return Some(if ((l.v1138 as i64) == l.v1136) { 549 } else { 550 });
        }
        549 => {
            let _ = (((l.v1076 as i64).wrapping_add(0_i64)), (l.v248 as i64));
            let _ = ((((l.v1080.wrapping_add(0_i64)) as u32) as i64), (l.v249 as i64));
            let _ = (((l.v1085 as i64).wrapping_add(0_i64)), l.v255);
            l.v1053 = ((l.v1138 as i64) as u64);
            let _ = sub_1ba550(&[l.v1136, (l.v1138 as i64), 0_i64, (l.v261 as i64), 0_i64]);
            l.v262 = ((l.v1053 as i64) as u64);
            l.v255 = ((l.v1085 as i64).wrapping_add(0_i64));
            l.v249 = ((((((l.v249 as i64) >> 32) << 32) | (((l.v1080.wrapping_add(0_i64)) as u32) as i64))) as u64);
            l.v17 = l.v1028;
            let _ = (0_i64, (l.v998 as i64));
            l.v248 = (((l.v1076 as i64).wrapping_add(0_i64)) as f64);
            return Some(550);
        }
        550 => {
            l.mm = (l.v1137 as u64);
            let _ = (0_i64, (3_i64.wrapping_mul((l.v262 as i64))));
            let _ = ((l.v1137.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v258 as i64));
            let _ = (((l.mm as i64).wrapping_add(((4_i64.wrapping_mul(0_i64)).wrapping_add(4_i64)))), (l.v259 as i64));
            let _ = (0_i64, ((l.v262 as i64).wrapping_add(1_i64)));
            l.v1138 = (0_i64 as u64);
            return Some(551);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            return Some(558);
        }
        554 => {
            let _ = (0_i64, (l.v238.wrapping_add(284_i64)));
            let _ = (0_i64, (l.v238.wrapping_add(288_i64)));
            let _ = (0_i64, (l.v238.wrapping_add(292_i64)));
            l.mm = (((((l.v259 as i64) as u64) >> 32) as i64) as u64);
            return Some(if ((((l.v238.wrapping_add(272_i64)) != __PAIR64__(&[(l.v259 as i64), (l.v258 as i64)])) || ((l.v238.wrapping_add(280_i64)) != (((((l.v259 as i64) as u64) >> 32) as u16) as i64))) && ((0_i64 != (l.v258 as i64)) || ((0_i64 != (l.v259 as i64)) || (0_i64 != (((((l.v259 as i64) as u64) >> 32) as u16) as i64))))) { 555 } else { 557 });
        }
        555 => {
            return Some(527);
        }
        556 => {
            return Some(557);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v257 = (l.v257 as i64).wrapping_add(3_i64);
            return Some(if (l.v257 == l.v255) { 560 } else { 568 });
        }
        _ => None,
    }
}

// split-helper 15/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part14(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d2a3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v5 = l.v1005;
            l.v239 = l.srca;
            return Some(if ((l.v249 as i64) == 0_i64) { 561 } else { 562 });
        }
        561 => {
            let _ = free(&[(l.v248 as i64)]);
            l.v17 = l.v1028;
            let _ = (0_i64, (l.v998 as i64));
            return Some(562);
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v238 = (l.v238 as i64).wrapping_add(328_i64);
            l.v46 = ((0_i64.wrapping_add(4616_i64)) as u64);
            return Some(if (l.v238 == l.v239) { 564 } else { 566 });
        }
        564 => {
            return Some(476);
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(479);
        }
        567 => {
            return Some(568);
        }
        568 => {
            return Some(524);
        }
        569 => {
            return Some(479);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(572);
        }
        572 => {
            let _ = (0_i64, (l.v17.wrapping_sub(37_i64)));
            l.v230 = (l.v17.wrapping_sub(36_i64));
            let _ = ((l.v17.wrapping_sub(38_i64)), -1_i64);
            return Some(if ((l.mm as i64) == -1_i64) { 573 } else { 575 });
        }
        573 => {
            return Some(597);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(if (l.v230 != 0_i64) { 576 } else { 593 });
        }
        576 => {
            let _ = (0_i64, (12_i64.wrapping_mul(l.v230)));
            let _ = (0_i64, 0_i64);
            return Some(577);
        }
        577 => {
            return Some(if true { 578 } else { 591 });
        }
        578 => {
            l.v231 = ((l.v4.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 579 } else { 580 });
        }
        579 => {
            l.v231 = (0_i64 as u64);
            return Some(580);
        }
        580 => {
            l.v232 = ((l.v4.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v232 as i64) <= (l.v231 as i64)) { 581 } else { 582 });
        }
        581 => {
            let _ = sub_172658(&[(l.v231 as i64), (l.v232 as i64), 0_i64]);
            return Some(582);
        }
        582 => {
            l.v17 = (l.v4.wrapping_add(11256_i64));
            l.v233 = (296_i64.wrapping_mul((l.v231 as i64)));
            return Some(if ((l.v17.wrapping_add((296_i64.wrapping_mul((l.v231 as i64))))) == -1_i64) { 583 } else { 585 });
        }
        583 => {
            return Some(591);
        }
        584 => {
            return Some(585);
        }
        585 => {
            l.v234 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v235 = (l.v17.wrapping_add(l.v233));
            l.v236 = ((l.v235.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v236 as i64) <= (l.v234 as i64)) { 586 } else { 587 });
        }
        586 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(0_i64)), (l.v236 as i64), 0_i64]);
            return Some(587);
        }
        587 => {
            let _ = (0_i64, (l.v235.wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(((432_i64.wrapping_mul((l.v234 as i64))).wrapping_add(405_i64)))), 1_i64);
            let _ = (0_i64, 12_i64);
            return Some(if (0_i64 == 0_i64) { 588 } else { 590 });
        }
        588 => {
            return Some(594);
        }
        589 => {
            return Some(590);
        }
        590 => {
            return Some(577);
        }
        591 => {
            return Some(592);
        }
        592 => {
            let _ = sub_172730(&[0_i64, 5_i64, 0_i64, (l.mm as i64), 0_i64, l.v17]);
            return Some(593);
        }
        593 => {
            return Some(594);
        }
        594 => {
            let _ = (0_i64, (l.v998 as i64));
            return Some(if ((l.mm as i64) != 0_i64) { 595 } else { 596 });
        }
        595 => {
            let _ = free(&[0_i64]);
            let _ = (0_i64, (l.v998 as i64));
            return Some(596);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(if (0_i64 != 0_i64) { 598 } else { 1028 });
        }
        598 => {
            let _ = sub_18d2a3(&[0_i64, 0_i64, 0_i64, (l.mm as i64), 0_i64]);
            let _ = (0_i64, (l.v998 as i64));
            return Some(if (0_i64 == 0_i64) { 599 } else { 601 });
        }
        599 => {
            return Some(1032);
        }
        _ => None,
    }
}

// split-helper 16/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part15(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_185860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(if ((0_i64.wrapping_add(4546_i64)) != 0_i64) { 603 } else { 605 });
        }
        603 => {
            return Some(1032);
        }
        604 => {
            return Some(605);
        }
        605 => {
            return Some(if (((l.v5.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 606 } else { 608 });
        }
        606 => {
            return Some(607);
        }
        607 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(608);
        }
        608 => {
            l.v292 = ((0_i64.wrapping_add(4528_i64)) as u32);
            l.v293 = (sub_109d660(&[((l.v5.wrapping_add(82_i64)).wrapping_add(0_i64)), ((l.v5.wrapping_add(82_i64)).wrapping_add(1_i64)), (l.v292 as i64), (l.mm as i64)]) as u64);
            l.v295 = ((l.v5.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.mm = (((l.v5.wrapping_add(80_i64)).wrapping_add(1_i64)) as u64);
            l.v296 = (_mm_cvtsi32_si128(&[((l.v293 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v297 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v296 as i64), (l.v296 as i64)]), 0_i64]), 68_i64]) as i128);
            l.n = 0_i64;
            return Some(609);
        }
        609 => {
            return Some(if true { 610 } else { 619 });
        }
        610 => {
            l.v299 = (((l.mm as i64) & (l.v293 as i64)) as u64);
            l.v300 = (_mm_loadu_si128(&[(l.v295.wrapping_add((l.v299 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v300 as i64), (l.v297 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 612 } else { 614 });
        }
        611 => {
            l.n = (l.n as i64).wrapping_add(16_i64);
            return Some(609);
        }
        612 => {
            return Some(619);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(615);
        }
        615 => {
            let _ = (0_i64, (l.v998 as i64));
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v300 as i64), -1_i64])]) != 0_i64) { 616 } else { 618 });
        }
        616 => {
            return Some(1032);
        }
        617 => {
            return Some(618);
        }
        618 => {
            l.v293 = ((l.n.wrapping_add(((l.v299 as i64).wrapping_add(16_i64)))) as u64);
            return Some(609);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(if true { 621 } else { 628 });
        }
        621 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v302 = (-536_i64.wrapping_mul(((l.mm as i64) & ((l.v299 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v292 as i64) == (l.v295.wrapping_add((l.v302.wrapping_sub(536_i64))))) { 622 } else { 624 });
        }
        622 => {
            return Some(628);
        }
        623 => {
            return Some(624);
        }
        624 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 625 } else { 627 });
        }
        625 => {
            return Some(615);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(620);
        }
        628 => {
            l.v303 = (l.v302.wrapping_add(l.v295));
            l.v304 = (sub_109d660(&[((l.v5.wrapping_add(79_i64)).wrapping_add(0_i64)), ((l.v5.wrapping_add(79_i64)).wrapping_add(1_i64)), (l.v292 as i64), (l.mm as i64)]) as u64);
            l.v306 = (((l.v304 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v307 = ((l.v5.wrapping_add(77_i64)).wrapping_add(0_i64));
            l.v308 = ((l.v5.wrapping_add(77_i64)).wrapping_add(1_i64));
            l.v309 = (_mm_cvtsi32_si128(&[((l.v304 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v310 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v309 as i64), (l.v309 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v311 = 0_i64;
            l.v312 = (l.v304 as i64);
            return Some(629);
        }
        629 => {
            return Some(if true { 630 } else { 647 });
        }
        630 => {
            l.v313 = (l.v308 & l.v312);
            l.v314 = (_mm_loadu_si128(&[(l.v307.wrapping_add(l.v313))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v314 as i64), (l.v310 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 631 } else { 633 });
        }
        631 => {
            return Some(647);
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v314 as i64), -1_i64])]) != 0_i64) { 635 } else { 646 });
        }
        635 => {
            l.v319 = ((l.v998 as i64) as u64);
            return Some(if (((l.v5.wrapping_add(78_i64)).wrapping_add(0_i64)) == 0_i64) { 636 } else { 637 });
        }
        636 => {
            l.v765 = ((l.v304 as i64) as u64);
            let _ = sub_185860(&[(l.v5.wrapping_add(77_i64)), (l.v5.wrapping_add(79_i64)), l.v308, l.v307, (l.v998 as i64)]);
            l.v319 = ((l.v998 as i64) as u64);
            l.v304 = ((l.v765 as i64) as u64);
            l.v307 = ((l.v5.wrapping_add(77_i64)).wrapping_add(0_i64));
            l.v308 = ((l.v5.wrapping_add(77_i64)).wrapping_add(1_i64));
            return Some(637);
        }
        637 => {
            l.v320 = ((l.v308 & (l.v304 as i64)) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v307.wrapping_add((l.v320 as i64)))])]));
            return Some(if (0_i64 != 0_i64) { 638 } else { 639 });
        }
        638 => {
            l.v318 = ((l.v1072 as i64) as f64);
            return Some(642);
        }
        639 => {
            l.v764 = 16_i64;
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part16(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v320 = ((l.v308 & (l.v764.wrapping_add((l.v320 as i64)))) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v307.wrapping_add((l.v320 as i64)))])]));
            l.v318 = ((l.v1072 as i64) as f64);
            l.v764 = (l.v764 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 640 } else { 641 });
        }
        641 => {
            return Some(642);
        }
        642 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v308 & ((l.v320 as i64).wrapping_add(0_i64))));
            l.v323 = ((l.v307.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v323 as i64) >= 0_i64) { 643 } else { 644 });
        }
        643 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v307])]));
            l.v318 = ((l.v1072 as i64) as f64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v323 = ((l.v307.wrapping_add(0_i64)) as i8);
            return Some(644);
        }
        644 => {
            let _ = ((l.v307.wrapping_add(0_i64)), (l.v306 as i64));
            let _ = (((l.v307.wrapping_add(1_i64)).wrapping_add((l.v308 & (0_i64.wrapping_sub(16_i64))))), (l.v306 as i64));
            l.v317 = (l.v307.wrapping_add((-3_i64.wrapping_mul(0_i64))));
            let _ = (((l.v317.wrapping_add(-3_i64)).wrapping_add(0_i64)), (l.v292 as i64));
            let _ = (((l.v317.wrapping_add(-3_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v317.wrapping_add(-2_i64)).wrapping_add(0_i64)), 8_i64);
            let _ = (((l.v317.wrapping_add(-2_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v317.wrapping_add(-1_i64)), (l.v318 as i64));
            let _ = (((l.v317.wrapping_add(-1_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v5.wrapping_add(78_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v5.wrapping_add(78_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v323 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            return Some(657);
        }
        645 => {
            return Some(646);
        }
        646 => {
            l.v312 = (l.v311.wrapping_add((l.v313.wrapping_add(16_i64))));
            l.v311 = (l.v311 as i64).wrapping_add(16_i64);
            return Some(629);
        }
        647 => {
            return Some(648);
        }
        648 => {
            return Some(if true { 649 } else { 656 });
        }
        649 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v316 = (-3_i64.wrapping_mul((l.v308 & (l.v313.wrapping_add(0_i64)))));
            return Some(if (((l.v307.wrapping_add((l.v316.wrapping_sub(3_i64)))).wrapping_add(0_i64)) == (l.v292 as i64)) { 650 } else { 652 });
        }
        650 => {
            return Some(656);
        }
        651 => {
            return Some(652);
        }
        652 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 653 } else { 655 });
        }
        653 => {
            return Some(634);
        }
        654 => {
            return Some(655);
        }
        655 => {
            return Some(648);
        }
        656 => {
            l.v317 = (l.v307.wrapping_add(l.v316));
            l.v318 = ((l.v1072 as i64) as f64);
            l.v319 = ((l.v998 as i64) as u64);
            return Some(657);
        }
        657 => {
            l.v1090 = (((l.v318 as i64).wrapping_sub((l.v317.wrapping_add(-1_i64)))) as f64);
            l.v324 = ((l.v319 as i64).wrapping_add(4528_i64));
            l.v1054 = l.v317;
            return Some(if (((l.v317.wrapping_add(-1_i64)).wrapping_add(8_i64)) == 0_i64) { 658 } else { 665 });
        }
        658 => {
            let _ = (((l.v317.wrapping_add(-1_i64)).wrapping_add(8_i64)), 1_i64);
            return Some(if (0_i64 > 2_i64) { 659 } else { 664 });
        }
        659 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), ((l.v319 as i64).wrapping_add(4528_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1090 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v1115 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v1115 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1116 = 21_i64;
            l.v1118 = 0_i64;
            l.v1119 = l.ptr;
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(1_i64)), 33_i64);
            l.v1117 = 8345121456129_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 660 } else { 661 });
        }
        660 => {
            let _ = (0_i64, 0_i64);
            return Some(661);
        }
        661 => {
            l.v326 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 662 } else { 663 });
        }
        662 => {
            l.v326 = 0_i64;
            return Some(663);
        }
        663 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v326, l.dest]); 0_i64 });
            l.v317 = l.v1054;
            l.v319 = ((l.v998 as i64) as u64);
            return Some(664);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(if ((((l.v319 as i64).wrapping_add(4607_i64)) != 0_i64) && (((l.v317.wrapping_add(-1_i64)).wrapping_add(9_i64)) == 0_i64)) { 666 } else { 673 });
        }
        666 => {
            let _ = (((l.v317.wrapping_add(-1_i64)).wrapping_add(9_i64)), 1_i64);
            return Some(if (0_i64 >= 3_i64) { 667 } else { 672 });
        }
        667 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v324);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1090 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v1115 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v1115 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1116 = 21_i64;
            l.v1118 = 0_i64;
            l.v1119 = l.ptr;
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(1_i64)), 33_i64);
            l.v1117 = 8362301325313_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 668 } else { 669 });
        }
        668 => {
            let _ = (0_i64, 0_i64);
            return Some(669);
        }
        669 => {
            l.v328 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 670 } else { 671 });
        }
        670 => {
            l.v328 = 0_i64;
            return Some(671);
        }
        671 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v328, l.dest]); 0_i64 });
            return Some(672);
        }
        672 => {
            return Some(673);
        }
        673 => {
            l.v329 = malloc(&[32_i64]);
            return Some(if (l.v329 == 0_i64) { 674 } else { 675 });
        }
        674 => {
            let _ = sub_16c986(&[8_i64, 32_i64]);
            return Some(675);
        }
        675 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v303.wrapping_sub(40_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v303.wrapping_sub(48_i64)));
            let _ = (l.v329, 0_i64);
            let _ = ((l.v329.wrapping_add(1_i64)), 3_i64);
            let _ = ((l.v329.wrapping_add(6_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.v329.wrapping_add(2_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v1057 = 1_i64;
            l.v1058 = l.v329;
            l.v1059 = 1_i64;
            l.v333 = 1_i64;
            l.v334 = l.v1054;
            return Some(if ((l.v303.wrapping_sub(384_i64)) != 0_i64) { 676 } else { 683 });
        }
        676 => {
            l.v339 = (l.v303.wrapping_sub(392_i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v339.wrapping_add(8_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v339);
            let _ = sub_18d1d0(&[l.v1057, l.v331, l.v330, ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), l.v332, l.v1054]);
            l.v334 = l.v1054;
            l.v329 = l.v1058;
            let _ = ((l.v1058.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v329.wrapping_add(5_i64)), 4_i64);
            let _ = ((l.v329.wrapping_add(6_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            let _ = ((l.v329.wrapping_add(14_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v1059 = 2_i64;
            l.v333 = 2_i64;
            return Some(if ((l.v303.wrapping_sub(336_i64)) == 0_i64) { 677 } else { 679 });
        }
        677 => {
            return Some(687);
        }
        678 => {
            return Some(679);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part17(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v335 = (l.v303.wrapping_sub(344_i64));
            l.v336 = (l.v335.wrapping_add(8_i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v335.wrapping_add(8_i64)));
            l.v337 = (l.v335 as u64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v337 as i64));
            let _ = (0_i64, (l.v998 as i64));
            return Some(if (l.v333 == l.v1057) { 681 } else { 682 });
        }
        681 => {
            let _ = sub_18d1d0(&[l.v1057, l.v331, l.v336, (l.v337 as i64), (l.v998 as i64), l.v334]);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            l.v329 = l.v1058;
            return Some(682);
        }
        682 => {
            l.v338 = (32_i64.wrapping_mul(l.v333));
            let _ = ((l.v329.wrapping_add(l.v338)), 0_i64);
            let _ = ((l.v329.wrapping_add((l.v338.wrapping_add(8_i64)))), 4_i64);
            let _ = ((l.v329.wrapping_add((l.v338.wrapping_add(16_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v330 = ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64));
            let _ = ((l.v329.wrapping_add((l.v338.wrapping_add(24_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v1059 = 0_i64;
            return Some(688);
        }
        683 => {
            return Some(if ((l.v303.wrapping_sub(336_i64)) != 0_i64) { 684 } else { 686 });
        }
        684 => {
            return Some(680);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(687);
        }
        687 => {
            let _ = (0_i64, (l.v998 as i64));
            return Some(688);
        }
        688 => {
            l.v340 = ((l.v303.wrapping_sub(168_i64)) as i32);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v303.wrapping_sub(156_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v303.wrapping_sub(164_i64)));
            l.v341 = ((l.v303.wrapping_sub(152_i64)) as i32);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v303.wrapping_sub(140_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v303.wrapping_sub(148_i64)));
            l.v342 = ((l.v303.wrapping_sub(136_i64)) as i32);
            let _ = (DWORD2(&[(l.v1077 as i64)]), (l.v303.wrapping_sub(124_i64)));
            l.mm = ((l.v303.wrapping_sub(132_i64)) as u64);
            let _ = ((l.v1077 as i64), (l.mm as i64));
            return Some(if ((l.v340 as i64) == 2_i64) { 689 } else { 691 });
        }
        689 => {
            return Some(704);
        }
        690 => {
            return Some(691);
        }
        691 => {
            return Some(if (((l.v340 as i64) & 1_i64) != 0_i64) { 692 } else { 695 });
        }
        692 => {
            return Some(if (l.v333 == l.v1057) { 693 } else { 694 });
        }
        693 => {
            let _ = sub_18d1d0(&[l.v1057, l.v331, l.v330, (l.mm as i64), 0_i64, l.v334]);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(694);
        }
        694 => {
            l.v343 = l.v1058;
            l.mm = ((32_i64.wrapping_mul(l.v333)) as u64);
            let _ = ((l.v1058.wrapping_add((l.mm as i64))), 0_i64);
            let _ = ((l.v343.wrapping_add(((l.mm as i64).wrapping_add(8_i64)))), 3_i64);
            let _ = ((l.v343.wrapping_add(((l.mm as i64).wrapping_add(16_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v330 = ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64));
            let _ = ((l.v343.wrapping_add(((l.mm as i64).wrapping_add(24_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v1059 = 0_i64;
            return Some(695);
        }
        695 => {
            return Some(if ((l.v341 as i64) == 2_i64) { 696 } else { 698 });
        }
        696 => {
            return Some(704);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(if (((l.v341 as i64) & 1_i64) != 0_i64) { 699 } else { 702 });
        }
        699 => {
            return Some(if (l.v333 == l.v1057) { 700 } else { 701 });
        }
        700 => {
            let _ = sub_18d1d0(&[l.v1057, l.v331, l.v330, (l.mm as i64), 0_i64, l.v334]);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(701);
        }
        701 => {
            l.v344 = l.v1058;
            l.mm = ((32_i64.wrapping_mul(l.v333)) as u64);
            let _ = ((l.v1058.wrapping_add((l.mm as i64))), 0_i64);
            let _ = ((l.v344.wrapping_add(((l.mm as i64).wrapping_add(8_i64)))), 9_i64);
            let _ = ((l.v344.wrapping_add(((l.mm as i64).wrapping_add(16_i64)))), ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v330 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64));
            let _ = ((l.v344.wrapping_add(((l.mm as i64).wrapping_add(24_i64)))), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v1059 = 0_i64;
            return Some(702);
        }
        702 => {
            return Some(if (((l.v342 as i64) & 1_i64) == 0_i64) { 703 } else { 705 });
        }
        703 => {
            return Some(704);
        }
        704 => {
            l.v5 = l.v1005;
            return Some(708);
        }
        705 => {
            l.v5 = l.v1005;
            return Some(if (l.v333 == l.v1057) { 706 } else { 707 });
        }
        706 => {
            let _ = sub_18d1d0(&[l.v1057, l.v331, l.v330, (l.mm as i64), 0_i64, l.v334]);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(707);
        }
        707 => {
            l.v345 = l.v1058;
            l.mm = ((32_i64.wrapping_mul(l.v333)) as u64);
            let _ = ((l.v1058.wrapping_add((l.mm as i64))), 0_i64);
            let _ = ((l.v345.wrapping_add(((l.mm as i64).wrapping_add(8_i64)))), 4_i64);
            let _ = ((l.v345.wrapping_add(((l.mm as i64).wrapping_add(16_i64)))), (l.v1077 as i64));
            l.v330 = DWORD2(&[(l.v1077 as i64)]);
            let _ = ((l.v345.wrapping_add(((l.mm as i64).wrapping_add(24_i64)))), DWORD2(&[(l.v1077 as i64)]));
            l.v1059 = 0_i64;
            return Some(708);
        }
        708 => {
            l.v346 = (l.v303.wrapping_sub(312_i64));
            return Some(if (l.v346 != 0_i64) { 709 } else { 726 });
        }
        709 => {
            l.v347 = (l.v303.wrapping_sub(320_i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v347.wrapping_add(320_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v347.wrapping_add(312_i64)));
            return Some(if (l.v333 == l.v1057) { 710 } else { 711 });
        }
        710 => {
            let _ = sub_18d1d0(&[l.v1057, l.v331, l.v330, (l.mm as i64), 0_i64, l.v334]);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(711);
        }
        711 => {
            l.v348 = l.v1058;
            l.mm = ((32_i64.wrapping_mul(l.v333)) as u64);
            let _ = ((l.v1058.wrapping_add((l.mm as i64))), 0_i64);
            let _ = ((l.v348.wrapping_add(((l.mm as i64).wrapping_add(8_i64)))), 2_i64);
            let _ = ((l.v348.wrapping_add(((l.mm as i64).wrapping_add(16_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v349 = ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64));
            let _ = ((l.v348.wrapping_add(((l.mm as i64).wrapping_add(24_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v350 = (l.v333.wrapping_add(1_i64));
            l.v1059 = (l.v333.wrapping_add(1_i64));
            return Some(if (l.v346 != 1_i64) { 712 } else { 725 });
        }
        712 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v347.wrapping_add(648_i64)));
            l.v351 = ((l.v347.wrapping_add(640_i64)) as u64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v351 as i64));
            return Some(if (l.v350 == l.v1057) { 713 } else { 714 });
        }
        713 => {
            let _ = sub_18d1d0(&[l.v1057, l.v350, l.v349, (l.v351 as i64), 0_i64, l.v334]);
            l.v350 = (((((l.v350 as i64) >> 32) << 32) | (((l.v333.wrapping_add(1_i64)) as u32) as i64)));
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            l.v348 = l.v1058;
            return Some(714);
        }
        714 => {
            l.v352 = (32_i64.wrapping_mul(l.v350));
            let _ = ((l.v348.wrapping_add(l.v352)), 0_i64);
            let _ = ((l.v348.wrapping_add((l.v352.wrapping_add(8_i64)))), 2_i64);
            let _ = ((l.v348.wrapping_add((l.v352.wrapping_add(16_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.mm = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)) as u64);
            let _ = ((l.v348.wrapping_add((l.v352.wrapping_add(24_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v350 = (l.v333.wrapping_add(2_i64));
            l.v1059 = (l.v333.wrapping_add(2_i64));
            return Some(if (l.v346 != 2_i64) { 715 } else { 724 });
        }
        715 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v347.wrapping_add(976_i64)));
            l.v353 = ((l.v347.wrapping_add(968_i64)) as u64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v353 as i64));
            return Some(if (l.v350 == l.v1057) { 716 } else { 717 });
        }
        716 => {
            let _ = sub_18d1d0(&[l.v1057, l.v350, l.v349, (l.v353 as i64), 0_i64, l.v334]);
            l.v350 = (((((l.v350 as i64) >> 32) << 32) | (((l.v333.wrapping_add(2_i64)) as u32) as i64)));
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            l.v348 = l.v1058;
            return Some(717);
        }
        717 => {
            l.v354 = (32_i64.wrapping_mul(l.v350));
            let _ = ((l.v348.wrapping_add(l.v354)), 0_i64);
            let _ = ((l.v348.wrapping_add((l.v354.wrapping_add(8_i64)))), 2_i64);
            let _ = ((l.v348.wrapping_add((l.v354.wrapping_add(16_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.mm = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)) as u64);
            let _ = ((l.v348.wrapping_add((l.v354.wrapping_add(24_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v350 = (l.v333.wrapping_add(3_i64));
            l.v1059 = (l.v333.wrapping_add(3_i64));
            return Some(if (l.v346 != 3_i64) { 718 } else { 723 });
        }
        718 => {
            l.v355 = l.v1057;
            l.v356 = ((32_i64.wrapping_mul(l.v333)).wrapping_add(112_i64));
            l.v357 = (l.v347.wrapping_add(1296_i64));
            l.v358 = ((328_i64.wrapping_mul(l.v346)).wrapping_sub(984_i64));
            l.v359 = 0_i64;
            return Some(719);
        }
        719 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v357.wrapping_add((l.v359.wrapping_add(8_i64)))));
            l.v360 = ((l.v357.wrapping_add(l.v359)) as u64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v360 as i64));
            return Some(if (l.v350 == l.v355) { 720 } else { 721 });
        }
        _ => None,
    }
}

// split-helper 19/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part18(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v1029 = l.v350;
            let _ = sub_18d1d0(&[l.v1057, l.v350, l.v349, (l.v360 as i64), 0_i64, l.v334]);
            l.v350 = l.v1029;
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            l.v355 = l.v1057;
            return Some(721);
        }
        721 => {
            l.mm = (l.v1058 as u64);
            let _ = ((l.v1058.wrapping_add((l.v356.wrapping_sub(16_i64)))), 0_i64);
            let _ = (((l.mm as i64).wrapping_add((l.v356.wrapping_sub(8_i64)))), 2_i64);
            let _ = (((l.mm as i64).wrapping_add(l.v356)), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v349 = ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64));
            let _ = (((l.mm as i64).wrapping_add((l.v356.wrapping_add(8_i64)))), ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)));
            l.v1059 = 0_i64;
            l.v356 = (l.v356 as i64).wrapping_add(32_i64);
            l.v359 = (l.v359 as i64).wrapping_add(328_i64);
            return Some(if (l.v358 != l.v359) { 719 } else { 722 });
        }
        722 => {
            return Some(723);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(725);
        }
        725 => {
            return Some(727);
        }
        726 => {
            l.v350 = l.v333;
            return Some(727);
        }
        727 => {
            l.v1103 = l.v1058;
            l.v46 = ((0_i64.wrapping_add(4616_i64)) as u64);
            return Some(if ((l.v334.wrapping_sub(24_i64)) != l.v350) { 728 } else { 745 });
        }
        728 => {
            return Some(if (l.v350 != 0_i64) { 729 } else { 741 });
        }
        729 => {
            l.v361 = (24_i64.wrapping_mul(l.v350));
            l.v362 = l.v350;
            l.v363 = sub_308640(&[(24_i64.wrapping_mul(l.v350)), 8_i64]);
            return Some(if (l.v363 == 0_i64) { 730 } else { 732 });
        }
        730 => {
            let _ = sub_16c973(&[8_i64, l.v361]);
            return Some(1411);
        }
        731 => {
            return Some(732);
        }
        732 => {
            l.v364 = l.v363;
            let _ = (0_i64, (l.v998 as i64));
            l.v334 = l.v1054;
            l.v350 = l.v362;
            return Some(if (l.v362 == 1_i64) { 733 } else { 735 });
        }
        733 => {
            l.v365 = 0_i64;
            return Some(739);
        }
        734 => {
            return Some(735);
        }
        735 => {
            l.mm = ((l.v1163 & l.v362) as u64);
            l.v366 = (l.v1103.wrapping_add(40_i64));
            l.v367 = (l.v363.wrapping_add(40_i64));
            l.v365 = 0_i64;
            return Some(736);
        }
        736 => {
            let _ = ((l.v367.wrapping_sub(10_i64)), (l.v366.wrapping_sub(40_i64)));
            let _ = ((l.v367.wrapping_sub(6_i64)), 0_i64);
            let _ = ((l.v367.wrapping_sub(1_i64)), (l.v366.wrapping_sub(8_i64)));
            let _ = (l.v367, 0_i64);
            l.v365 = (l.v365 as i64).wrapping_add(2_i64);
            l.v366 = (l.v366 as i64).wrapping_add(64_i64);
            l.v367 = (l.v367 as i64).wrapping_add(12_i64);
            return Some(if ((l.mm as i64) != l.v365) { 736 } else { 737 });
        }
        737 => {
            l.v350 = l.v362;
            return Some(if ((l.v362 & 1_i64) != 0_i64) { 738 } else { 740 });
        }
        738 => {
            return Some(739);
        }
        739 => {
            l.mm = ((3_i64.wrapping_mul(l.v365)) as u64);
            let _ = ((l.v364.wrapping_add((8_i64.wrapping_mul((l.mm as i64))))), (l.v1103.wrapping_add((2_i64.wrapping_mul(l.v365)))));
            let _ = ((l.v364.wrapping_add(((8_i64.wrapping_mul((l.mm as i64))).wrapping_add(16_i64)))), 0_i64);
            return Some(740);
        }
        740 => {
            return Some(742);
        }
        741 => {
            l.v364 = 8_i64;
            return Some(742);
        }
        742 => {
            return Some(if ((l.v334.wrapping_sub(40_i64)) != 0_i64) { 743 } else { 744 });
        }
        743 => {
            l.v368 = l.v350;
            let _ = free(&[(l.v334.wrapping_sub(32_i64))]);
            l.v350 = l.v368;
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(744);
        }
        744 => {
            let _ = ((l.v334.wrapping_sub(40_i64)), l.v350);
            let _ = ((l.v334.wrapping_sub(32_i64)), l.v364);
            let _ = ((l.v334.wrapping_sub(24_i64)), l.v350);
            return Some(745);
        }
        745 => {
            return Some(if (l.v350 != 0_i64) { 746 } else { 1023 });
        }
        746 => {
            l.v369 = l.v1103;
            l.v370 = (0_i64 as u64);
            l.v1030 = (l.v1103.wrapping_add((32_i64.wrapping_mul(l.v350))));
            return Some(747);
        }
        747 => {
            return Some(if true { 748 } else { 1017 });
        }
        748 => {
            l.v1096 = (l.v369 as u64);
            l.v371 = ((l.v4.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 749 } else { 750 });
        }
        749 => {
            l.v371 = (0_i64 as u64);
            return Some(750);
        }
        750 => {
            l.v372 = ((l.v4.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v372 as i64) <= (l.v371 as i64)) { 751 } else { 753 });
        }
        751 => {
            return Some(752);
        }
        752 => {
            let _ = sub_172658(&[(l.v371 as i64), (l.v372 as i64), 0_i64]);
            return Some(753);
        }
        753 => {
            l.v373 = (l.v4.wrapping_add(11256_i64));
            return Some(if ((l.v373.wrapping_add((296_i64.wrapping_mul((l.v371 as i64))))) == -1_i64) { 754 } else { 756 });
        }
        754 => {
            return Some(755);
        }
        755 => {
            let _ = sub_172730(&[0_i64, 5_i64, 0_i64, l.v373, 0_i64, l.v334]);
            return Some(756);
        }
        756 => {
            l.v374 = ((l.v369.wrapping_add(4_i64)) as u64);
            l.v375 = ((296_i64.wrapping_mul((l.v371 as i64))).wrapping_add(l.v373));
            l.v376 = (1_i64 != 0_i64);
            l.s2f = ((l.v375.wrapping_add(8_i64)) as u64);
            let _ = (((l.v1075 as i64).wrapping_add(0_i64)), l.v369);
            return Some(if ((l.s2f as i64) <= (l.v374 as i64)) { 757 } else { 759 });
        }
        757 => {
            return Some(1017);
        }
        758 => {
            return Some(759);
        }
        759 => {
            let _ = (((l.v1074 as i64).wrapping_add(0_i64)), (l.v370 as i64));
            return Some(if (((l.v375.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v374 as i64))))) != (l.v369.wrapping_add(5_i64))) { 760 } else { 765 });
        }
        _ => None,
    }
}

// split-helper 20/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part19(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        760 => {
            l.v379 = (1_i64 as i8);
            l.v380 = (1_i64 as i8);
            l.v381 = (1_i64 as i8);
            l.v370 = (((l.v1074 as i64).wrapping_add(0_i64)) as u64);
            l.v451 = ((l.v334.wrapping_sub(24_i64)) as u64);
            return Some(if (((l.v1074 as i64).wrapping_add(0_i64)) < (l.v451 as i64)) { 761 } else { 763 });
        }
        761 => {
            return Some(981);
        }
        762 => {
            return Some(763);
        }
        763 => {
            return Some(1022);
        }
        764 => {
            return Some(765);
        }
        765 => {
            l.v377 = ((l.v375.wrapping_add(5_i64)) as u64);
            l.v370 = (((l.v1074 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v377 as i64) <= (l.v374 as i64)) { 766 } else { 767 });
        }
        766 => {
            let _ = sub_172658(&[(l.v374 as i64), (l.v375.wrapping_add(5_i64)), 0_i64]);
            return Some(767);
        }
        767 => {
            l.v378 = (l.v375.wrapping_add(4_i64));
            l.v379 = (1_i64 as i8);
            l.v380 = (1_i64 as i8);
            l.v381 = (1_i64 as i8);
            return Some(if ((l.v378.wrapping_add(((432_i64.wrapping_mul((l.v374 as i64))).wrapping_add(416_i64)))) != 1_i64) { 768 } else { 770 });
        }
        768 => {
            return Some(1018);
        }
        769 => {
            return Some(770);
        }
        770 => {
            l.v382 = malloc(&[4_i64]);
            return Some(if (l.v382 == 0_i64) { 771 } else { 773 });
        }
        771 => {
            return Some(1534);
        }
        772 => {
            return Some(773);
        }
        773 => {
            l.v383 = l.v382;
            let _ = (l.v382, (l.v374 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v382);
            l.v384 = 1_i64;
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), 0_i64);
            l.v1146 = 0_i64;
            l.v1142 = 0_i64;
            l.v1141 = 0_i64;
            return Some(774);
        }
        774 => {
            l.v385 = 0_i64;
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v384);
            l.v386 = ((l.v383.wrapping_add(((4_i64.wrapping_mul(l.v385)).wrapping_sub(4_i64)))) as u64);
            return Some(if ((l.s2f as i64) <= (l.v386 as i64)) { 775 } else { 777 });
        }
        775 => {
            return Some(776);
        }
        776 => {
            let _ = sub_172658(&[(l.v386 as i64), (l.s2f as i64), 0_i64]);
            return Some(777);
        }
        777 => {
            return Some(if ((l.v377 as i64) <= (l.v386 as i64)) { 778 } else { 779 });
        }
        778 => {
            let _ = sub_172658(&[(l.v386 as i64), (l.v377 as i64), 0_i64]);
            return Some(779);
        }
        779 => {
            l.v387 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v388 = (l.v378.wrapping_add((432_i64.wrapping_mul((l.v386 as i64)))));
            return Some(if ((l.v388.wrapping_add(208_i64)) == 1_i64) { 780 } else { 964 });
        }
        780 => {
            l.v389 = ((l.v388.wrapping_add(212_i64)) as u64);
            return Some(if (((l.a2.wrapping_add(6592_i64)) <= (l.v389 as i64)) || (((l.a2.wrapping_add(6584_i64)).wrapping_add((4_i64.wrapping_mul((l.v389 as i64))))) != (l.v388.wrapping_add(216_i64)))) { 781 } else { 783 });
        }
        781 => {
            return Some(962);
        }
        782 => {
            return Some(783);
        }
        783 => {
            l.v390 = ((l.a2.wrapping_add(6568_i64)) as u64);
            return Some(if ((l.v390 as i64) <= (l.v389 as i64)) { 784 } else { 785 });
        }
        784 => {
            let _ = sub_172658(&[(l.v389 as i64), (l.v390 as i64), 0_i64]);
            return Some(785);
        }
        785 => {
            l.v391 = (l.a2.wrapping_add(6560_i64));
            return Some(if (((l.v391.wrapping_add((280_i64.wrapping_mul((l.v389 as i64))))) != -1_i64) && ((({ l.v392 = ((280_i64.wrapping_mul((l.v389 as i64))).wrapping_add(l.v391)); (l.v392 as i64) }).wrapping_add(276_i64)) == 1_i64)) { 786 } else { 961 });
        }
        786 => {
            l.v393 = (l.v392.wrapping_add(136_i64));
            return Some(if ((l.v388.wrapping_add(224_i64)) == -1_i64) { 787 } else { 954 });
        }
        787 => {
            l.v1011 = l.v393;
            l.v1126 = l.v388;
            l.v398 = malloc(&[8_i64]);
            return Some(if (l.v398 == 0_i64) { 788 } else { 789 });
        }
        788 => {
            let _ = sub_16c986(&[4_i64, 8_i64]);
            return Some(789);
        }
        789 => {
            l.v396 = l.v398;
            let _ = (l.v398, (l.v1126.wrapping_add(232_i64)));
            l.v394 = 1_i64;
            return Some(790);
        }
        790 => {
            l.v399 = ((if (l.v1011 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v400 = (l.v396.wrapping_add((2_i64.wrapping_mul(l.v394))));
            l.v1130 = (((l.v399 as i64).wrapping_add(11_i64)) as i32);
            let _ = (0_i64, (if (l.v1011 != 0_i64) { 1_i64 } else { 0_i64 }));
            l.v1129 = (((l.v399 as i64).wrapping_add(9_i64)) as i32);
            l.v401 = l.v396;
            l.v1082 = l.v396;
            l.v1081 = l.v400;
            return Some(791);
        }
        791 => {
            return Some(792);
        }
        792 => {
            return Some(if (2_i64 != 0_i64) { 793 } else { 944 });
        }
        793 => {
            l.v415 = (l.v401 as u64);
            return Some(if ((l.a2.wrapping_add(6808_i64)) <= (l.v415 as i64)) { 794 } else { 796 });
        }
        794 => {
            return Some(936);
        }
        795 => {
            return Some(796);
        }
        796 => {
            l.v416 = ((l.v401.wrapping_add(1_i64)) as u32);
            return Some(if (((l.a2.wrapping_add(6800_i64)).wrapping_add((4_i64.wrapping_mul((l.v415 as i64))))) != (l.v416 as i64)) { 797 } else { 799 });
        }
        797 => {
            return Some(936);
        }
        798 => {
            return Some(799);
        }
        799 => {
            l.v417 = ((l.a2.wrapping_add(6784_i64)) as u64);
            return Some(if ((l.v417 as i64) <= (l.v415 as i64)) { 800 } else { 801 });
        }
        _ => None,
    }
}

// split-helper 21/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part20(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_cbebe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cbed10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            let _ = sub_172658(&[l.v401, (l.v417 as i64), 0_i64]);
            return Some(801);
        }
        801 => {
            l.v418 = (l.a2.wrapping_add(6776_i64));
            return Some(if ((l.v418.wrapping_add(((880_i64.wrapping_mul((l.v415 as i64))).wrapping_add(288_i64)))) == 2_i64) { 802 } else { 804 });
        }
        802 => {
            return Some(936);
        }
        803 => {
            return Some(804);
        }
        804 => {
            l.v1012 = l.v401;
            let _ = (((l.v1076 as i64).wrapping_add(0_i64)), ((880_i64.wrapping_mul((l.v415 as i64))).wrapping_add(l.v418)));
            l.srcc = ((l.v416 as i64) as u32);
            l.v419 = (if (sub_cbebe0(&[l.a2, (l.v415 as i64)]) != 1_i64) { 1_i64 } else { 0_i64 });
            l.v421 = ((((l.v1076 as i64).wrapping_add(0_i64)).wrapping_add(592_i64)) as i32);
            return Some(if (((((l.v1076 as i64).wrapping_add(0_i64)).wrapping_add(591_i64)) == 2_i64) || ((({ l.v420 = ((((l.v1076 as i64).wrapping_add(0_i64)).wrapping_add(588_i64)) as i32); (l.v420 as i64) }) == 0_i64) || ({ let _ = ({ l.v422 = (0_i64 as i32); (l.v422 as i64) }); ({ let _ = ({ l.v423 = ((l.v1130 as i64) as i32); (l.v423 as i64) }); (((l.v421 as i64).wrapping_sub(7_i64)) >= 253_i64) }) }))) { 805 } else { 816 });
        }
        805 => {
            l.v422 = (0_i64 as i32);
            return Some(match (l.v421 as i64) {
                4_i64 => 807, /* unrecovered variant at 0x713380 */
                5_i64 => 809, /* unrecovered variant at 0x713380 */
                6_i64 => 811, /* unrecovered variant at 0x713380 */
                _ => 813, /* unrecovered default arm at 0x713380 */
            });
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v423 = (2_i64 as i32);
            return Some(815);
        }
        808 => {
            return Some(809);
        }
        809 => {
            l.v422 = (((((l.v1076 as i64).wrapping_add(0_i64)).wrapping_add(593_i64)).wrapping_shl((8_i64 as u32))) as i32);
            l.v423 = (3_i64 as i32);
            return Some(815);
        }
        810 => {
            return Some(811);
        }
        811 => {
            l.v420 = ((((l.v1076 as i64).wrapping_add(0_i64)).wrapping_add(594_i64)) as i32);
            l.v423 = ((l.v1129 as i64) as i32);
            return Some(815);
        }
        812 => {
            return Some(813);
        }
        813 => {
            l.v423 = (0_i64 as i32);
            return Some(815);
        }
        814 => {
            return Some(815);
        }
        815 => {
            return Some(816);
        }
        816 => {
            l.v1146 = (l.v1146 as i64).wrapping_add(l.v419);
            let _ = sub_cbed10(&[l.dest, l.a2, (l.v415 as i64), (l.srcc as i64), ((l.v423 as i64) | ((l.v422 as i64) | ((l.v420 as i64).wrapping_shl((16_i64 as u32)))))]);
            l.srcd = (((l.dest.wrapping_add(1_i64)).wrapping_add(9_i64)) as u64);
            return Some(if (((l.dest.wrapping_add(1_i64)).wrapping_add(9_i64)) == 2_i64) { 817 } else { 819 });
        }
        817 => {
            return Some(935);
        }
        818 => {
            return Some(819);
        }
        819 => {
            let _ = (((l.v1076 as i64).wrapping_add(0_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            let _ = ((l.v1080.wrapping_add(0_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)));
            l.v1071 = (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) as i8);
            l.v1107 = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64));
            let _ = (((l.v1085 as i64).wrapping_add(0_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(13_i64)));
            l.v1110 = ((l.dest.wrapping_add(0_i64)).wrapping_add(14_i64));
            l.v1069 = (((l.dest.wrapping_add(0_i64)).wrapping_add(15_i64)) as i8);
            l.v1086 = ((l.dest.wrapping_add(0_i64)).wrapping_add(15_i64));
            l.v1068 = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)) as i8);
            l.v1111 = ((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v1067 = (((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64)) as i8);
            l.v1112 = ((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v412 = (((l.dest.wrapping_add(1_i64)).wrapping_add(5_i64)) as u8);
            l.v1063 = ((l.a2.wrapping_add(1874_i64)) as u8);
            l.v1066 = (((l.dest.wrapping_add(1_i64)).wrapping_add(2_i64)) as i8);
            l.v1108 = ((l.dest.wrapping_add(1_i64)).wrapping_add(2_i64));
            l.v1065 = (((l.dest.wrapping_add(1_i64)).wrapping_add(3_i64)) as i8);
            l.v1109 = ((l.dest.wrapping_add(1_i64)).wrapping_add(3_i64));
            l.v1064 = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)) as i8);
            l.v1113 = ((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64));
            l.v1061 = (((l.dest.wrapping_add(1_i64)).wrapping_add(6_i64)) as i8);
            l.v406 = ((l.dest.wrapping_add(1_i64)).wrapping_add(6_i64));
            l.v411 = (((l.dest.wrapping_add(1_i64)).wrapping_add(7_i64)) as i32);
            l.v1062 = (((l.dest.wrapping_add(1_i64)).wrapping_add(8_i64)) as i8);
            l.v1087 = ((l.dest.wrapping_add(1_i64)).wrapping_add(8_i64));
            l.v405 = l.v1012;
            l.v1070 = (((l.dest.wrapping_add(0_i64)).wrapping_add(14_i64)) as i8);
            return Some(if (((l.v1063 as i64) & ((if (((l.dest.wrapping_add(0_i64)).wrapping_add(13_i64)) == 255_i64) { 1_i64 } else { 0_i64 }) & (if ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) == 4294967295_i64) && (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) == 4294967295_i64)) { 1_i64 } else { 0_i64 }))) == 1_i64) { 820 } else { 827 });
        }
        820 => {
            return Some(if ((((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)).wrapping_sub(2_i64)) < 2_i64) { 821 } else { 823 });
        }
        821 => {
            return Some(825);
        }
        822 => {
            return Some(823);
        }
        823 => {
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)) <= 1_i64) { 824 } else { 826 });
        }
        824 => {
            l.v412 = (1_i64 as u8);
            return Some(825);
        }
        825 => {
            l.v411 = (0_i64 as i32);
            return Some(826);
        }
        826 => {
            return Some(827);
        }
        827 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), __PAIR64__(&[(l.v1080.wrapping_add(0_i64)), ((((l.v1076 as i64).wrapping_add(0_i64)) as u32) as i64)]));
            let _ = (((l.v1156 as i64).wrapping_add(0_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(8_i64)));
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)), l.v1107);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(13_i64)), ((l.v1085 as i64).wrapping_add(0_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(14_i64)), l.v1110);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(15_i64)), l.v1086);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1111);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1112);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(2_i64)), l.v1108);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(3_i64)), l.v1109);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v1113);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(5_i64)), (l.v412 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v411 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(8_i64)), l.v1087);
            l.v413 = (l.a2.wrapping_add(1488_i64));
            l.v407 = ((l.v1107.wrapping_shr((8_i64 as u32))) as u32);
            l.v1106 = ((((l.v1107 as u64) >> 24) as u8) as i64);
            l.v1104 = (l.v412 as i64);
            l.v1105 = (l.v411 as i64);
            l.v1125 = ((l.dest.wrapping_add(1_i64)).wrapping_add(6_i64));
            return Some(if (l.v413 != 0_i64) { 828 } else { 861 });
        }
        828 => {
            l.v424 = (5871781006564002453_i64.wrapping_mul((((l.v1156 as i64).wrapping_add(0_i64)) ^ 9102791416354202809_i64)));
            return Some(match ((l.v1156 as i64).wrapping_add(0_i64)) {
                3_i64 => 830, /* unrecovered variant at 0x713380 */
                9_i64 => 832, /* unrecovered variant at 0x713380 */
                10_i64 => 833, /* unrecovered variant at 0x713380 */
                11_i64 => 834, /* unrecovered variant at 0x713380 */
                12_i64 => 835, /* unrecovered variant at 0x713380 */
                _ => 838, /* unrecovered default arm at 0x713380 */
            });
        }
        829 => {
            return Some(830);
        }
        830 => {
            l.v425 = (l.v1107 as u32);
            return Some(836);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(834);
        }
        834 => {
            return Some(835);
        }
        835 => {
            l.v425 = ((l.v407 as i64) as u32);
            return Some(836);
        }
        836 => {
            l.v424 = (5871781006564002453_i64.wrapping_mul(((l.v425 as i64) ^ ((l.v424 as u64).rotate_left(5_i64 as u32) as i64))));
            return Some(840);
        }
        837 => {
            return Some(838);
        }
        838 => {
            return Some(840);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part21(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ba5f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            l.v1124 = l.v413;
            l.v1017 = ((l.v412 as i64) as u8);
            l.v1083 = ((l.v411 as i64) as i32);
            l.v414 = ((5871781006564002453_i64.wrapping_mul((((l.dest.wrapping_add(1_i64)).wrapping_add(9_i64)) ^ (((5871781006564002453_i64.wrapping_mul((l.v1087 ^ (((5871781006564002453_i64.wrapping_mul((l.v1105 ^ (((5871781006564002453_i64.wrapping_mul(((l.v1080.wrapping_add(0_i64)) ^ (((5871781006564002453_i64.wrapping_mul((((l.v1076 as i64).wrapping_add(0_i64)) ^ (((5871781006564002453_i64.wrapping_mul((((l.v1085 as i64).wrapping_add(0_i64)) ^ (((5871781006564002453_i64.wrapping_mul((((l.dest.wrapping_add(1_i64)).wrapping_add(6_i64)) ^ (((5871781006564002453_i64.wrapping_mul((l.v1104 ^ (((5871781006564002453_i64.wrapping_mul((l.v1113 ^ (((5871781006564002453_i64.wrapping_mul((l.v1086 ^ (((5871781006564002453_i64.wrapping_mul((l.v1106 ^ (((5871781006564002453_i64.wrapping_mul((l.v1109 ^ (((5871781006564002453_i64.wrapping_mul((l.v1108 ^ (((5871781006564002453_i64.wrapping_mul((l.v1112 ^ (((5871781006564002453_i64.wrapping_mul((l.v1111 ^ (((5871781006564002453_i64.wrapping_mul((l.v1110 ^ ((l.v424 as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64);
            l.v408 = (l.a2.wrapping_add(1464_i64));
            l.v409 = (l.a2.wrapping_add(1472_i64));
            l.v426 = (_mm_cvtsi32_si128(&[((l.v414 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v410 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v426 as i64), (l.v426 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (((l.v1154 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(841);
        }
        841 => {
            return Some(if true { 842 } else { 851 });
        }
        842 => {
            l.v402 = ((l.v409 & (l.v414 as i64)) as u64);
            l.v403 = (_mm_loadu_si128(&[(l.v408.wrapping_add((l.v402 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v403 as i64), (l.v410 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 844 } else { 846 });
        }
        843 => {
            let _ = (((l.v1154 as i64).wrapping_add(0_i64)), 16_i64);
            return Some(841);
        }
        844 => {
            return Some(851);
        }
        845 => {
            return Some(846);
        }
        846 => {
            return Some(847);
        }
        847 => {
            l.v411 = ((l.v1083 as i64) as i32);
            l.v412 = ((l.v1017 as i64) as u8);
            l.v413 = l.v1124;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v403 as i64), -1_i64])]) != 0_i64) { 848 } else { 850 });
        }
        848 => {
            return Some(862);
        }
        849 => {
            return Some(850);
        }
        850 => {
            l.v414 = ((((l.v1154 as i64).wrapping_add(0_i64)).wrapping_add(((l.v402 as i64).wrapping_add(16_i64)))) as u64);
            return Some(841);
        }
        851 => {
            l.v1122 = (((((l.v1122 as i64) >> 32) << 32) | (((l.v407 as i64) as u32) as i64)));
            l.v1170 = ((l.v410 as i64) as i128);
            l.v1169 = ((l.v403 as i64) as i128);
            l.v1161 = l.v408;
            l.v1160 = l.v409;
            return Some(852);
        }
        852 => {
            return Some(if true { 853 } else { 860 });
        }
        853 => {
            l.v1123 = 0_i64;
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (sub_ba5f00(&[l.dest, (l.v408.wrapping_sub(((40_i64.wrapping_mul((l.v409 & ((l.v402 as i64).wrapping_add(0_i64))))).wrapping_sub(40_i64))))]) != 0_i64) { 854 } else { 856 });
        }
        854 => {
            return Some(935);
        }
        855 => {
            return Some(856);
        }
        856 => {
            let _ = (0_i64, (l.v1123.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (l.v1123 & (l.v1123.wrapping_sub(1_i64))));
            l.v405 = l.v1012;
            l.v406 = l.v1125;
            l.v407 = (l.v1122 as u32);
            l.v408 = l.v1161;
            l.v409 = l.v1160;
            l.v410 = (_mm_load_si128(&[(l.v1170 as i64)]) as i128);
            l.v403 = (_mm_load_si128(&[(l.v1169 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 857 } else { 859 });
        }
        857 => {
            return Some(847);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(852);
        }
        860 => {
            return Some(861);
        }
        861 => {
            return Some(862);
        }
        862 => {
            return Some(if ((l.a2.wrapping_add(1520_i64)) != 0_i64) { 863 } else { 896 });
        }
        863 => {
            l.v427 = (5871781006564002453_i64.wrapping_mul((((l.v1156 as i64).wrapping_add(0_i64)) ^ 9102791416354202809_i64)));
            return Some(match ((l.v1156 as i64).wrapping_add(0_i64)) {
                3_i64 => 865, /* unrecovered variant at 0x713380 */
                9_i64 => 867, /* unrecovered variant at 0x713380 */
                10_i64 => 868, /* unrecovered variant at 0x713380 */
                11_i64 => 869, /* unrecovered variant at 0x713380 */
                12_i64 => 870, /* unrecovered variant at 0x713380 */
                _ => 873, /* unrecovered default arm at 0x713380 */
            });
        }
        864 => {
            return Some(865);
        }
        865 => {
            l.v428 = (l.v1107 as u32);
            return Some(871);
        }
        866 => {
            return Some(867);
        }
        867 => {
            return Some(868);
        }
        868 => {
            return Some(869);
        }
        869 => {
            return Some(870);
        }
        870 => {
            l.v428 = ((l.v407 as i64) as u32);
            return Some(871);
        }
        871 => {
            l.v427 = (5871781006564002453_i64.wrapping_mul(((l.v428 as i64) ^ ((l.v427 as u64).rotate_left(5_i64 as u32) as i64))));
            return Some(875);
        }
        872 => {
            return Some(873);
        }
        873 => {
            return Some(875);
        }
        874 => {
            return Some(875);
        }
        875 => {
            l.v429 = ((5871781006564002453_i64.wrapping_mul(((l.srcd as i64) ^ (((5871781006564002453_i64.wrapping_mul((l.v1087 ^ (((5871781006564002453_i64.wrapping_mul((l.v1105 ^ (((5871781006564002453_i64.wrapping_mul(((l.v1080.wrapping_add(0_i64)) ^ (((5871781006564002453_i64.wrapping_mul((((l.v1076 as i64).wrapping_add(0_i64)) ^ (((5871781006564002453_i64.wrapping_mul((((l.v1085 as i64).wrapping_add(0_i64)) ^ (((5871781006564002453_i64.wrapping_mul((l.v406 ^ (((5871781006564002453_i64.wrapping_mul((l.v1104 ^ (((5871781006564002453_i64.wrapping_mul((l.v1113 ^ (((5871781006564002453_i64.wrapping_mul((l.v1086 ^ (((5871781006564002453_i64.wrapping_mul((l.v1106 ^ (((5871781006564002453_i64.wrapping_mul((l.v1109 ^ (((5871781006564002453_i64.wrapping_mul((l.v1108 ^ (((5871781006564002453_i64.wrapping_mul((l.v1112 ^ (((5871781006564002453_i64.wrapping_mul((l.v1111 ^ (((5871781006564002453_i64.wrapping_mul((l.v1110 ^ ((l.v427 as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64);
            l.v430 = (l.a2.wrapping_add(1496_i64));
            l.v431 = (l.a2.wrapping_add(1504_i64));
            l.v432 = (_mm_cvtsi32_si128(&[((l.v429 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v433 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v432 as i64), (l.v432 as i64)]), 0_i64]), 68_i64]) as i128);
            l.ii = 0_i64;
            return Some(876);
        }
        876 => {
            return Some(if true { 877 } else { 886 });
        }
        877 => {
            l.v435 = ((l.v431 & (l.v429 as i64)) as u64);
            l.v436 = (_mm_loadu_si128(&[(l.v430.wrapping_add((l.v435 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v436 as i64), (l.v433 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 879 } else { 881 });
        }
        878 => {
            l.ii = (l.ii as i64).wrapping_add(16_i64);
            return Some(876);
        }
        879 => {
            return Some(886);
        }
        _ => None,
    }
}

// split-helper 23/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part22(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ba5f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            return Some(882);
        }
        882 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v436 as i64), -1_i64])]) != 0_i64) { 883 } else { 885 });
        }
        883 => {
            return Some(897);
        }
        884 => {
            return Some(885);
        }
        885 => {
            l.v429 = ((l.ii.wrapping_add(((l.v435 as i64).wrapping_add(16_i64)))) as u64);
            return Some(876);
        }
        886 => {
            l.v1083 = ((l.v411 as i64) as i32);
            l.v1018 = ((l.v412 as i64) as u8);
            l.v1124 = l.v413;
            l.v1156 = ((l.v433 as i64) as i128);
            l.v1104 = l.ii;
            l.v1154 = ((l.v436 as i64) as i128);
            l.v1123 = l.v431;
            l.v1122 = l.v430;
            return Some(887);
        }
        887 => {
            return Some(if true { 888 } else { 895 });
        }
        888 => {
            l.v1105 = 0_i64;
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (sub_ba5f00(&[l.dest, ((-28_i64.wrapping_mul((l.v431 & ((l.v435 as i64).wrapping_add(0_i64))))).wrapping_add((l.v430.wrapping_sub(28_i64))))]) != 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(935);
        }
        890 => {
            return Some(891);
        }
        891 => {
            let _ = (0_i64, (l.v1105.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (l.v1105 & (l.v1105.wrapping_sub(1_i64))));
            l.v405 = l.v1012;
            l.v411 = ((l.v1083 as i64) as i32);
            l.v412 = ((l.v1018 as i64) as u8);
            l.v413 = l.v1124;
            l.v430 = l.v1122;
            l.v431 = l.v1123;
            l.v433 = (_mm_load_si128(&[(l.v1156 as i64)]) as i128);
            l.ii = l.v1104;
            l.v436 = (_mm_load_si128(&[(l.v1154 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 892 } else { 894 });
        }
        892 => {
            return Some(882);
        }
        893 => {
            return Some(894);
        }
        894 => {
            return Some(887);
        }
        895 => {
            return Some(896);
        }
        896 => {
            return Some(897);
        }
        897 => {
            l.v438 = ((l.v412 as i64) as u8);
            l.v1142 = (l.v1142 as i64).wrapping_add(1_i64) as i64;
            l.v1077 = ((((((l.v1077 as i64) >> 8) << 8) | (((l.v1071 as i64) as u8) as i64))) as i128);
            let _ = (((l.v1077 as i64).wrapping_add(1_i64)), l.v1107);
            l.v400 = l.v1081;
            return Some(if (((((l.v1080.wrapping_add(0_i64)) as u32) as i64) != -1_i64) || ((((((l.v1076 as i64).wrapping_add(0_i64)) as u32) as i64) != -1_i64) || (((l.v1085 as i64).wrapping_add(0_i64)) != -1_i64))) { 898 } else { 942 });
        }
        898 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v1077 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(12_i64)), l.v1106);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(13_i64)), -1_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(14_i64)), (l.v1070 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(15_i64)), (l.v1069 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1068 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v1067 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(2_i64)), (l.v1066 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(3_i64)), (l.v1065 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (l.v1064 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(5_i64)), (l.v438 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(6_i64)), (l.v1061 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v411 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(8_i64)), (l.v1062 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(9_i64)), (l.srcd as i64));
            return Some(if ((l.v1063 as i64) != 0_i64) { 899 } else { 906 });
        }
        899 => {
            return Some(if ((l.v1077 as i64) < 2_i64) { 900 } else { 901 });
        }
        900 => {
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(5_i64)), 1_i64);
            l.v438 = (1_i64 as u8);
            return Some(905);
        }
        901 => {
            l.v400 = l.v1081;
            return Some(if (((l.v1077 as i64).wrapping_sub(2_i64)) > 1_i64) { 902 } else { 904 });
        }
        902 => {
            return Some(907);
        }
        903 => {
            return Some(904);
        }
        904 => {
            return Some(905);
        }
        905 => {
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(7_i64)), 0_i64);
            l.v411 = ((((((l.v411 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            return Some(906);
        }
        906 => {
            return Some(907);
        }
        907 => {
            return Some(if (l.v413 != 0_i64) { 908 } else { 941 });
        }
        908 => {
            l.v439 = (5871781006564002453_i64.wrapping_mul(((l.v1077 as i64) ^ 9102791416354202809_i64)));
            return Some(if (((l.v1077 as i64).wrapping_sub(9_i64)) < 4_i64) { 909 } else { 911 });
        }
        909 => {
            l.v440 = ((((((l.v1077 as i64) as u64) >> 16) as u16) as i64) as u32);
            l.v441 = l.v1125;
            return Some(913);
        }
        910 => {
            return Some(911);
        }
        911 => {
            l.v441 = l.v1125;
            return Some(if ((l.v1077 as i64) == 3_i64) { 912 } else { 914 });
        }
        912 => {
            l.v440 = ((((((l.v1077 as i64) as u64) >> 8) as u8) as i64) as u32);
            return Some(913);
        }
        913 => {
            l.v439 = (5871781006564002453_i64.wrapping_mul(((l.v440 as i64) ^ ((l.v439 as u64).rotate_left(5_i64 as u32) as i64))));
            return Some(914);
        }
        914 => {
            l.v442 = ((5871781006564002453_i64.wrapping_mul(((l.srcd as i64) ^ (((5871781006564002453_i64.wrapping_mul((l.v1087 ^ (((5871781006564002453_i64.wrapping_mul(((l.v411 as i64) ^ (((5871781006564002453_i64.wrapping_mul(((((5871781006564002453_i64.wrapping_mul(((((5871781006564002453_i64.wrapping_mul(((((5871781006564002453_i64.wrapping_mul((l.v441 ^ (((5871781006564002453_i64.wrapping_mul(((l.v438 as i64) ^ (((5871781006564002453_i64.wrapping_mul((l.v1113 ^ (((5871781006564002453_i64.wrapping_mul((l.v1086 ^ (((5871781006564002453_i64.wrapping_mul((l.v1106 ^ (((5871781006564002453_i64.wrapping_mul((l.v1109 ^ (((5871781006564002453_i64.wrapping_mul((l.v1108 ^ (((5871781006564002453_i64.wrapping_mul((l.v1112 ^ (((5871781006564002453_i64.wrapping_mul((l.v1111 ^ (((5871781006564002453_i64.wrapping_mul((l.v1110 ^ ((l.v439 as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64) ^ 255_i64))) as u64).rotate_left(5_i64 as u32) as i64) ^ 4294967295_i64))) as u64).rotate_left(5_i64 as u32) as i64) ^ 4294967295_i64))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64).rotate_left(5_i64 as u32) as i64)))) as u64);
            l.v443 = (l.a2.wrapping_add(1464_i64));
            l.v444 = (l.a2.wrapping_add(1472_i64));
            l.v445 = (_mm_cvtsi32_si128(&[((l.v442 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v446 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v445 as i64), (l.v445 as i64)]), 0_i64]), 68_i64]) as i128);
            l.jj = 0_i64;
            return Some(915);
        }
        915 => {
            return Some(if true { 916 } else { 925 });
        }
        916 => {
            l.v448 = ((l.v444 & (l.v442 as i64)) as u64);
            l.v449 = (_mm_loadu_si128(&[(l.v443.wrapping_add((l.v448 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v449 as i64), (l.v446 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 918 } else { 920 });
        }
        917 => {
            l.jj = (l.jj as i64).wrapping_add(16_i64);
            return Some(915);
        }
        918 => {
            return Some(925);
        }
        919 => {
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part23(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_ba5f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            l.v400 = l.v1081;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v449 as i64), -1_i64])]) != 0_i64) { 922 } else { 924 });
        }
        922 => {
            return Some(945);
        }
        923 => {
            return Some(924);
        }
        924 => {
            l.v442 = ((l.jj.wrapping_add(((l.v448 as i64).wrapping_add(16_i64)))) as u64);
            return Some(915);
        }
        925 => {
            l.v1076 = ((l.v446 as i64) as i128);
            let _ = ((l.v1080.wrapping_add(0_i64)), l.jj);
            l.v1085 = ((l.v449 as i64) as i128);
            l.v1087 = l.v444;
            l.v1086 = l.v443;
            return Some(926);
        }
        926 => {
            return Some(if true { 927 } else { 934 });
        }
        927 => {
            l.srce = (0_i64 as i32);
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (sub_ba5f00(&[l.dest, (l.v443.wrapping_sub(((40_i64.wrapping_mul((l.v444 & ((l.v448 as i64).wrapping_add(0_i64))))).wrapping_sub(40_i64))))]) != 0_i64) { 928 } else { 930 });
        }
        928 => {
            return Some(934);
        }
        929 => {
            return Some(930);
        }
        930 => {
            let _ = (0_i64, ((l.srce as i64).wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), ((l.srce as i64) & ((l.srce as i64).wrapping_sub(1_i64))));
            l.v405 = l.v1012;
            l.v443 = l.v1086;
            l.v444 = l.v1087;
            l.v446 = (_mm_load_si128(&[(l.v1076 as i64)]) as i128);
            l.jj = (l.v1080.wrapping_add(0_i64));
            l.v449 = (_mm_load_si128(&[(l.v1085 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 931 } else { 933 });
        }
        931 => {
            return Some(921);
        }
        932 => {
            return Some(933);
        }
        933 => {
            return Some(926);
        }
        934 => {
            return Some(935);
        }
        935 => {
            l.v396 = l.v1082;
            l.v400 = l.v1081;
            l.v401 = l.v1012;
            return Some(936);
        }
        936 => {
            l.v401 = (l.v401 as i64).wrapping_add(2_i64);
            return Some(if (l.v401 == l.v400) { 937 } else { 939 });
        }
        937 => {
            return Some(947);
        }
        938 => {
            return Some(939);
        }
        939 => {
            return Some(792);
        }
        940 => {
            return Some(941);
        }
        941 => {
            return Some(942);
        }
        942 => {
            return Some(944);
        }
        943 => {
            return Some(792);
        }
        944 => {
            return Some(945);
        }
        945 => {
            l.v1141 = (l.v1141 as i64).wrapping_add(1_i64) as i64;
            l.v396 = l.v1082;
            l.v401 = (l.v405.wrapping_add(2_i64));
            return Some(if (l.v401 == l.v400) { 946 } else { 952 });
        }
        946 => {
            return Some(947);
        }
        947 => {
            let _ = free(&[l.v396]);
            l.v397 = ((l.v1126.wrapping_add(372_i64)) as u32);
            return Some(if ((l.v397 as i64) == -1_i64) { 948 } else { 950 });
        }
        948 => {
            return Some(774);
        }
        949 => {
            return Some(950);
        }
        950 => {
            return Some(969);
        }
        951 => {
            return Some(952);
        }
        952 => {
            return Some(791);
        }
        953 => {
            return Some(954);
        }
        954 => {
            l.v394 = (l.v388.wrapping_add(240_i64));
            return Some(if (l.v394 != 0_i64) { 955 } else { 960 });
        }
        955 => {
            l.v1011 = l.v393;
            l.v1126 = l.v388;
            l.srcb = (l.v388.wrapping_add(232_i64));
            let _ = (((l.v1076 as i64).wrapping_add(0_i64)), (8_i64.wrapping_mul(l.v394)));
            l.v395 = malloc(&[(8_i64.wrapping_mul(l.v394))]);
            return Some(if (l.v395 != 0_i64) { 956 } else { 958 });
        }
        956 => {
            l.v1082 = l.v395;
            let _ = memcpy(&[l.v395, l.srcb, (8_i64.wrapping_mul(l.v394))]);
            l.v396 = l.v1082;
            return Some(790);
        }
        957 => {
            return Some(958);
        }
        958 => {
            let _ = sub_16c973(&[4_i64, ((l.v1076 as i64).wrapping_add(0_i64))]);
            return Some(959);
        }
        959 => {
            let _ = sub_172658(&[(l.v619 as i64), (l.v620 as i64), 0_i64]);
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part24(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_178920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(963);
        }
        961 => {
            return Some(962);
        }
        962 => {
            let _ = (0_i64.wrapping_add(0_i64));
            return Some(963);
        }
        963 => {
            return Some(964);
        }
        964 => {
            l.v397 = ((l.v388.wrapping_add(372_i64)) as u32);
            return Some(if ((l.v397 as i64) == -1_i64) { 965 } else { 967 });
        }
        965 => {
            return Some(774);
        }
        966 => {
            return Some(967);
        }
        967 => {
            return Some(968);
        }
        968 => {
            return Some(969);
        }
        969 => {
            return Some(if (l.v384 == l.v387) { 970 } else { 971 });
        }
        970 => {
            let _ = sub_178920(&[l.ptr]);
            l.v383 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v387 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(971);
        }
        971 => {
            let _ = ((l.v383.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v397 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v384);
            return Some(if ((l.v377 as i64) <= (l.v397 as i64)) { 972 } else { 973 });
        }
        972 => {
            let _ = sub_172658(&[(l.v397 as i64), (l.v377 as i64), 0_i64]);
            return Some(973);
        }
        973 => {
            l.v397 = ((l.v378.wrapping_add(((432_i64.wrapping_mul((l.v397 as i64))).wrapping_add(380_i64)))) as u32);
            return Some(if ((l.v397 as i64) != -1_i64) { 968 } else { 974 });
        }
        974 => {
            return Some(if (l.v384 != 0_i64) { 774 } else { 975 });
        }
        975 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 976 } else { 977 });
        }
        976 => {
            let _ = free(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(977);
        }
        977 => {
            l.v277 = ((if ((((l.v1055 as i64).wrapping_add(0_i64)) | l.v1146) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1146 = ((l.v1146 as i64) | ((l.v1055 as i64).wrapping_add(0_i64)));
            l.v379 = ((l.v277 as i64) as i8);
            l.v277 = ((if ((((l.v1055 as i64).wrapping_add(0_i64)) | l.v1142) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1142 = ((l.v1142 as i64) | ((l.v1055 as i64).wrapping_add(0_i64)));
            l.v380 = ((l.v277 as i64) as i8);
            l.v376 = ((if (((l.v1055 as i64).wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v277 = ((if ((((l.v1055 as i64).wrapping_add(0_i64)) | l.v1141) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1141 = ((l.v1141 as i64) | ((l.v1055 as i64).wrapping_add(0_i64)));
            l.v381 = ((l.v277 as i64) as i8);
            let _ = (0_i64, (l.v998 as i64));
            l.v334 = l.v1054;
            l.v370 = (((l.v1074 as i64).wrapping_add(0_i64)) as u64);
            l.v451 = ((l.v1054.wrapping_sub(24_i64)) as u64);
            return Some(if (((l.v1074 as i64).wrapping_add(0_i64)) >= (l.v451 as i64)) { 978 } else { 980 });
        }
        978 => {
            return Some(1022);
        }
        979 => {
            return Some(980);
        }
        980 => {
            return Some(981);
        }
        981 => {
            l.v452 = ((l.v334.wrapping_sub(32_i64)).wrapping_add((24_i64.wrapping_mul((l.v370 as i64)))));
            l.mm = (("meshmiss_".as_ptr() as i64) as u64);
            let _ = ((l.v1077 as i64), ("meshmiss_".as_ptr() as i64));
            let _ = (((l.v1077 as i64).wrapping_add(1_i64)), 4_i64);
            l.v46 = ((0_i64.wrapping_add(4616_i64)) as u64);
            return Some(if (((l.v376 as i64) != 0_i64) && ((l.v452.wrapping_add(16_i64)) != 1_i64)) { 982 } else { 989 });
        }
        982 => {
            let _ = ((l.v452.wrapping_add(16_i64)), 1_i64);
            return Some(if (0_i64 >= 3_i64) { 983 } else { 988 });
        }
        983 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(4528_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1096 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1077 as i64));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 0_i64);
            l.v1092 = (l.v1090 as i64);
            let _ = (0_i64, 0_i64);
            let _ = (((l.v1115 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v1115 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1116 = 21_i64;
            l.v1118 = 0_i64;
            l.v1119 = l.ptr;
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(1_i64)), 33_i64);
            l.v1117 = 8491150344193_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 984 } else { 985 });
        }
        984 => {
            let _ = (0_i64, 0_i64);
            return Some(985);
        }
        985 => {
            l.v454 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 986 } else { 987 });
        }
        986 => {
            l.v454 = 0_i64;
            return Some(987);
        }
        987 => {
            l.v455 = ((l.v370 as i64) as u64);
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v454, l.dest]); 0_i64 });
            l.v370 = ((l.v455 as i64) as u64);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(988);
        }
        988 => {
            return Some(989);
        }
        989 => {
            let _ = ((l.v1077 as i64), 0_i64);
            let _ = (((l.v1077 as i64).wrapping_add(1_i64)), 3_i64);
            return Some(if (((l.v379 as i64) != 0_i64) && ((l.v452.wrapping_add(17_i64)) == 0_i64)) { 990 } else { 997 });
        }
        990 => {
            let _ = ((l.v452.wrapping_add(17_i64)), 1_i64);
            return Some(if (0_i64 >= 3_i64) { 991 } else { 996 });
        }
        991 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(4528_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1096 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1077 as i64));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 0_i64);
            l.v1092 = (l.v1090 as i64);
            let _ = (0_i64, 0_i64);
            let _ = (((l.v1115 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v1115 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1116 = 21_i64;
            l.v1118 = 0_i64;
            l.v1119 = l.ptr;
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(1_i64)), 33_i64);
            l.v1117 = 8491150344193_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 992 } else { 993 });
        }
        992 => {
            let _ = (0_i64, 0_i64);
            return Some(993);
        }
        993 => {
            l.v457 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 994 } else { 995 });
        }
        994 => {
            l.v457 = 0_i64;
            return Some(995);
        }
        995 => {
            l.v458 = ((l.v370 as i64) as u64);
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v457, l.dest]); 0_i64 });
            l.v370 = ((l.v458 as i64) as u64);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(996);
        }
        996 => {
            return Some(997);
        }
        997 => {
            let _ = ((l.v1077 as i64), 0_i64);
            let _ = (((l.v1077 as i64).wrapping_add(1_i64)), 4_i64);
            l.v4 = l.a2;
            return Some(if (((l.v380 as i64) != 0_i64) && ((l.v452.wrapping_add(18_i64)) == 0_i64)) { 998 } else { 1005 });
        }
        998 => {
            let _ = ((l.v452.wrapping_add(18_i64)), 1_i64);
            return Some(if (0_i64 >= 3_i64) { 999 } else { 1004 });
        }
        999 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(4528_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1096 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1077 as i64));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 0_i64);
            l.v1092 = (l.v1090 as i64);
            let _ = (0_i64, 0_i64);
            let _ = (((l.v1115 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v1115 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1116 = 21_i64;
            l.v1118 = 0_i64;
            l.v1119 = l.ptr;
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(1_i64)), 33_i64);
            l.v1117 = 8491150344193_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 1000 } else { 1001 });
        }
        _ => None,
    }
}

// split-helper 26/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part25(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        1000 => {
            let _ = (0_i64, 0_i64);
            return Some(1001);
        }
        1001 => {
            l.v460 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 1002 } else { 1003 });
        }
        1002 => {
            l.v460 = 0_i64;
            return Some(1003);
        }
        1003 => {
            l.v461 = ((l.v370 as i64) as u64);
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v460, l.dest]); 0_i64 });
            l.v370 = ((l.v461 as i64) as u64);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(1004);
        }
        1004 => {
            return Some(1005);
        }
        1005 => {
            let _ = ((l.v1077 as i64), 0_i64);
            let _ = (((l.v1077 as i64).wrapping_add(1_i64)), 8_i64);
            return Some(if (((l.v381 as i64) != 0_i64) && ((l.v452.wrapping_add(19_i64)) == 0_i64)) { 1006 } else { 1013 });
        }
        1006 => {
            let _ = ((l.v452.wrapping_add(19_i64)), 1_i64);
            return Some(if (0_i64 >= 3_i64) { 1007 } else { 1012 });
        }
        1007 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(4528_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1096 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1077 as i64));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 0_i64);
            l.v1092 = (l.v1090 as i64);
            let _ = (0_i64, 0_i64);
            let _ = (((l.v1115 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v1115 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1116 = 21_i64;
            l.v1118 = 0_i64;
            l.v1119 = l.ptr;
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(1_i64)), 33_i64);
            l.v1117 = 8491150344193_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 1008 } else { 1009 });
        }
        1008 => {
            let _ = (0_i64, 0_i64);
            return Some(1009);
        }
        1009 => {
            l.v463 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 1010 } else { 1011 });
        }
        1010 => {
            l.v463 = 0_i64;
            return Some(1011);
        }
        1011 => {
            l.v464 = ((l.v370 as i64) as u64);
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v463, l.dest]); 0_i64 });
            l.v370 = ((l.v464 as i64) as u64);
            l.v334 = l.v1054;
            let _ = (0_i64, (l.v998 as i64));
            return Some(1012);
        }
        1012 => {
            return Some(1013);
        }
        1013 => {
            l.v369 = (((l.v1075 as i64).wrapping_add(0_i64)).wrapping_add(32_i64));
            l.v370 = (l.v370 as i64).wrapping_add(1_i64) as u64;
            l.v5 = l.v1005;
            return Some(if ((((l.v1075 as i64).wrapping_add(0_i64)).wrapping_add(32_i64)) == l.v1030) { 1014 } else { 1016 });
        }
        1014 => {
            return Some(1024);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            return Some(747);
        }
        1017 => {
            l.v379 = (1_i64 as i8);
            l.v380 = (1_i64 as i8);
            l.v381 = (1_i64 as i8);
            return Some(1018);
        }
        1018 => {
            l.v451 = ((l.v334.wrapping_sub(24_i64)) as u64);
            return Some(if ((l.v370 as i64) < (l.v451 as i64)) { 1019 } else { 1021 });
        }
        1019 => {
            return Some(981);
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            let _ = sub_172658(&[(l.v370 as i64), (l.v451 as i64), 0_i64]);
            return Some(1023);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            return Some(if (l.v1057 != 0_i64) { 1025 } else { 1026 });
        }
        1025 => {
            let _ = free(&[l.v1103]);
            let _ = (0_i64, (l.v998 as i64));
            return Some(1026);
        }
        1026 => {
            return Some(1032);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            return Some(if (0_i64 != 0_i64) { 1029 } else { 1031 });
        }
        1029 => {
            return Some(602);
        }
        1030 => {
            return Some(1031);
        }
        1031 => {
            return Some(1032);
        }
        1032 => {
            return Some(if (((l.v5.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 1033 } else { 1035 });
        }
        1033 => {
            return Some(607);
        }
        1034 => {
            return Some(1035);
        }
        1035 => {
            l.v465 = ((0_i64.wrapping_add(4528_i64)) as u32);
            l.v466 = (sub_109d660(&[((l.v5.wrapping_add(82_i64)).wrapping_add(0_i64)), ((l.v5.wrapping_add(82_i64)).wrapping_add(1_i64)), (l.v465 as i64), (l.mm as i64)]) as u64);
            l.v468 = ((l.v5.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v469 = ((l.v5.wrapping_add(80_i64)).wrapping_add(1_i64));
            l.v470 = (_mm_cvtsi32_si128(&[((l.v466 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v471 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v470 as i64), (l.v470 as i64)]), 0_i64]), 68_i64]) as i128);
            l.kk = 0_i64;
            return Some(1036);
        }
        1036 => {
            return Some(if true { 1037 } else { 1046 });
        }
        1037 => {
            l.v473 = ((l.v469 & (l.v466 as i64)) as u64);
            l.v474 = (_mm_loadu_si128(&[(l.v468.wrapping_add((l.v473 as i64)))]) as i128);
            l.v475 = (_mm_cmpeq_epi8(&[(l.v474 as i64), (l.v471 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v475 as i64)]));
            l.v17 = (l.v998 as i64);
            return Some(if (0_i64 != 0_i64) { 1039 } else { 1041 });
        }
        1038 => {
            l.kk = (l.kk as i64).wrapping_add(16_i64);
            return Some(1036);
        }
        1039 => {
            return Some(1046);
        }
        _ => None,
    }
}

// split-helper 27/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part26(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sin = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        1040 => {
            return Some(1041);
        }
        1041 => {
            return Some(1042);
        }
        1042 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v474 as i64), -1_i64])]) != 0_i64) { 1043 } else { 1045 });
        }
        1043 => {
            return Some(607);
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            l.v466 = ((l.kk.wrapping_add(((l.v473 as i64).wrapping_add(16_i64)))) as u64);
            return Some(1036);
        }
        1046 => {
            return Some(1047);
        }
        1047 => {
            return Some(if true { 1048 } else { 1055 });
        }
        1048 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-536_i64.wrapping_mul((l.v469 & ((l.v473 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v465 as i64) == (l.v468.wrapping_sub(((536_i64.wrapping_mul((l.v469 & ((l.v473 as i64).wrapping_add(0_i64))))).wrapping_sub(536_i64))))) { 1049 } else { 1051 });
        }
        1049 => {
            return Some(1055);
        }
        1050 => {
            return Some(1051);
        }
        1051 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1052 } else { 1054 });
        }
        1052 => {
            return Some(1042);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            return Some(1047);
        }
        1055 => {
            return Some(if ((((l.v998 as i64).wrapping_add(4546_i64)) != 0_i64) || (((l.v998 as i64).wrapping_add(4607_i64)) == 1_i64)) { 1056 } else { 1059 });
        }
        1056 => {
            l.v477 = (1_i64 != 0_i64);
            return Some(if (((l.v5.wrapping_add(72_i64)).wrapping_add(8_i64)) != 0_i64) { 1057 } else { 1058 });
        }
        1057 => {
            l.v477 = ((if (((l.v5.wrapping_add(72_i64)).wrapping_add(3_i64)) != (l.v465 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1058);
        }
        1058 => {
            return Some(1060);
        }
        1059 => {
            l.v477 = (0_i64 != 0_i64);
            return Some(1060);
        }
        1060 => {
            let _ = (0_i64, (l.v4.wrapping_add(11380_i64)));
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 1061 } else { 1062 });
        }
        1061 => {
            let _ = (0_i64, 0_i64);
            return Some(1062);
        }
        1062 => {
            let _ = (0_i64, (l.v4.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1063 } else { 1065 });
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1065);
        }
        1065 => {
            l.mm = ((l.v4.wrapping_add(11256_i64)) as u64);
            return Some(if (((l.mm as i64).wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1066 } else { 1068 });
        }
        1066 => {
            return Some(592);
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            l.v478 = (0_i64.wrapping_add(l.v468));
            l.v479 = (((296_i64.wrapping_mul(0_i64)).wrapping_add((l.mm as i64))) as u64);
            let _ = (0_i64, (l.v478.wrapping_sub(48_i64)));
            l.v480 = (((l.v479 as i64).wrapping_add(40_i64)) as u64);
            return Some(if ((l.v480 as i64) <= 0_i64) { 1069 } else { 1070 });
        }
        1069 => {
            let _ = sub_172658(&[0_i64, (l.v480 as i64), 0_i64]);
            return Some(1070);
        }
        1070 => {
            let _ = (0_i64, (l.v478.wrapping_sub(48_i64)));
            l.mm = (((l.v479 as i64).wrapping_add(32_i64)) as u64);
            l.v481 = ((432_i64.wrapping_mul(0_i64)) as u64);
            let _ = (((l.mm as i64).wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(405_i64)))), (l.v477 as i64));
            return Some(if (!((l.v477 as i64) != 0_i64)) { 1071 } else { 1129 });
        }
        1071 => {
            return Some(if ((l.v478.wrapping_sub(6_i64)) != 0_i64) { 1072 } else { 1075 });
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            l.v568 = (l.v17.wrapping_add(4528_i64));
            return Some(1605);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            l.s2h = (l.v478.wrapping_sub(48_i64));
            l.v495 = ((sin(&[((l.v998 as i64).wrapping_add(4232_i64))]).wrapping_mul(((0.075_f64).to_bits() as i64))) as f64);
            l.v496 = ((l.v478.wrapping_sub(24_i64)) as i32);
            l.v497 = 0_i64;
            l.v1095 = ((l.v998 as i64).wrapping_add(4528_i64));
            return Some(if ((l.v496 as i64) != 0_i64) { 1076 } else { 1077 });
        }
        1076 => {
            l.v498 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1078);
        }
        1077 => {
            l.v498 = (fabs(&[((l.v495 as i64).wrapping_mul(((6.0_f64).to_bits() as i64)))]) as f64);
            return Some(1078);
        }
        1078 => {
            l.v512 = (((l.v495 as i64).wrapping_mul(((-2.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v496 as i64) != 2_i64) { 1079 } else { 1080 });
        }
        1079 => {
            l.v497 = (l.v512 as i64);
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part27(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c4b580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c62960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), l.v497);
            l.v513 = (((l.v998 as i64).wrapping_add(3472_i64)) as f32);
            l.v514 = (((l.v498 as i64).wrapping_add(((l.v998 as i64).wrapping_add(3480_i64)))) as f32);
            l.v515 = (((l.v998 as i64).wrapping_add(3488_i64)) as f32);
            let _ = sub_c62960(&[l.v4, (l.v478.wrapping_sub(48_i64)), (l.v513 as i64), (l.v514 as i64), (l.v515 as i64)]);
            return Some(if ((l.v478.wrapping_sub(3_i64)) == 0_i64) { 1081 } else { 1085 });
        }
        1081 => {
            return Some(if ((l.v496 as i64) != 1_i64) { 1082 } else { 1083 });
        }
        1082 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.s2h.wrapping_add(8_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), l.s2h);
            l.v567 = (((l.v1055 as i64).wrapping_add(((l.v998 as i64).wrapping_add(3544_i64)))) as f32);
            let _ = sub_c4b580(&[(l.v4.wrapping_add(11256_i64)), (l.v4.wrapping_add(11264_i64)), l.dest, 0_i64, 0_i64, (l.v567 as i64)]);
            return Some(1083);
        }
        1083 => {
            l.v17 = (l.v998 as i64);
            l.v568 = l.v1095;
            return Some(1605);
        }
        1084 => {
            return Some(1085);
        }
        1085 => {
            l.v17 = (l.v998 as i64);
            return Some(if (((l.v998 as i64).wrapping_add(4552_i64)) != 0_i64) { 1086 } else { 1087 });
        }
        1086 => {
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), ((l.v998 as i64).wrapping_add(3544_i64)));
            return Some(1091);
        }
        1087 => {
            return Some(if ((l.v998 as i64) != 0_i64) { 1088 } else { 1089 });
        }
        1088 => {
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), ((l.v998 as i64).wrapping_add(8_i64)));
            return Some(1090);
        }
        1089 => {
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(1090);
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            l.v568 = l.v1095;
            let _ = (0_i64, (l.v478.wrapping_sub(48_i64)));
            l.mm = ((l.v478.wrapping_sub(44_i64)) as u64);
            l.v481 = ((l.v478.wrapping_sub(40_i64)) as u64);
            l.v613 = (l.v4.wrapping_add(11256_i64));
            let _ = (0_i64, (l.v4.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= (l.v481 as i64)) { 1092 } else { 1096 });
        }
        1092 => {
            return Some(if (0_i64 == 0_i64) { 1093 } else { 1095 });
        }
        1093 => {
            return Some(1605);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            return Some(1121);
        }
        1096 => {
            return Some(if ((l.v613.wrapping_add((296_i64.wrapping_mul((l.v481 as i64))))) != -1_i64) { 1097 } else { 1120 });
        }
        1097 => {
            let _ = (0_i64, (l.v613.wrapping_add((296_i64.wrapping_mul((l.v481 as i64))))));
            return Some(if ((0_i64.wrapping_add(288_i64)) == (l.v481 as i64)) { 1098 } else { 1119 });
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            return Some(if ((l.v481 as i64) >= 0_i64) { 1100 } else { 1102 });
        }
        1100 => {
            return Some(1605);
        }
        1101 => {
            return Some(1102);
        }
        1102 => {
            l.v481 = ((l.v481 as i64).wrapping_mul(296_i64) as u64);
            return Some(if ((l.v613.wrapping_add((l.v481 as i64))) == -1_i64) { 1103 } else { 1105 });
        }
        1103 => {
            return Some(1605);
        }
        1104 => {
            return Some(1105);
        }
        1105 => {
            l.v616 = ((l.v481 as i64).wrapping_add(l.v613));
            return Some(if ((l.v616.wrapping_add(8_i64)) <= 0_i64) { 1106 } else { 1108 });
        }
        1106 => {
            return Some(1605);
        }
        1107 => {
            return Some(1108);
        }
        1108 => {
            l.v481 = ((l.v616.wrapping_add(7_i64)) as u64);
            return Some(if (((l.v481 as i64).wrapping_add((4_i64.wrapping_mul(0_i64)))) != (l.mm as i64)) { 1109 } else { 1111 });
        }
        1109 => {
            return Some(1605);
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            let _ = (0_i64, (l.v616.wrapping_add(5_i64)));
            return Some(if (0_i64 > 0_i64) { 1112 } else { 1117 });
        }
        1112 => {
            l.v617 = (l.v616.wrapping_add(4_i64));
            l.mm = ((432_i64.wrapping_mul(0_i64)) as u64);
            return Some(if ((l.v617.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(416_i64)))) == 1_i64) { 1113 } else { 1115 });
        }
        1113 => {
            let _ = ((l.v618 as i64), (l.v471 as i64));
            let _ = sub_bb7a10(&[((l.mm as i64).wrapping_add(l.v617)), ((l.mm as i64).wrapping_add((l.v617.wrapping_add(340_i64)))), (l.v618 as i64), ((l.mm as i64).wrapping_add((l.v617.wrapping_add(348_i64))))]);
            return Some(1114);
        }
        1114 => {
            l.v17 = (l.v998 as i64);
            return Some(1115);
        }
        1115 => {
            return Some(1605);
        }
        1116 => {
            return Some(1117);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1119);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part28(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_685c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            let _ = (0_i64, (296_i64.wrapping_mul(0_i64)));
            l.v614 = 0_i64;
            l.v615 = (0_i64 as u64);
            return Some(1122);
        }
        1122 => {
            return Some(if (((l.v613.wrapping_add(l.v614)) == -1_i64) || ((l.v613.wrapping_add((l.v614.wrapping_add(288_i64)))) != (l.v481 as i64))) { 1123 } else { 1127 });
        }
        1123 => {
            l.v615 = (l.v615 as i64).wrapping_add(1_i64) as u64;
            l.v614 = (l.v614 as i64).wrapping_add(296_i64);
            return Some(if (0_i64 == l.v614) { 1124 } else { 1126 });
        }
        1124 => {
            return Some(1114);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            return Some(1122);
        }
        1127 => {
            l.v481 = ((l.v615 as i64) as u64);
            l.v17 = (l.v998 as i64);
            return Some(1099);
        }
        1128 => {
            return Some(1129);
        }
        1129 => {
            let _ = ((l.s2g.wrapping_add(0_i64)), (l.v478.wrapping_sub(48_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_685c00(&[l.v4, (l.v478.wrapping_sub(528_i64)), (l.v998 as i64), (l.v1148 as i64), l.dest]);
            l.mm = ((l.v478.wrapping_sub(312_i64)) as u64);
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), ((l.v1155 as i64).wrapping_add(0_i64)));
            return Some(if ((l.mm as i64) != 0_i64) { 1130 } else { 1145 });
        }
        1130 => {
            l.v482 = (l.v478.wrapping_sub(320_i64));
            l.mm = ((l.mm as i64).wrapping_mul(328_i64) as u64);
            l.v481 = (0_i64 as u64);
            let _ = (0_i64, 0_i64);
            return Some(1131);
        }
        1131 => {
            l.v483 = ((l.v998 as i64).wrapping_add(3944_i64));
            l.v17 = (((((l.v17 as i64) >> 8) << 8) | (((if (0_i64 == l.v483) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if ((l.v478.wrapping_sub(528_i64)) != 0_i64) { 1132 } else { 1133 });
        }
        1132 => {
            l.v17 = (((((l.v17 as i64) >> 8) << 8) | (((if ((0_i64 == l.v483) && (0_i64 != (l.v478.wrapping_sub(520_i64)))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(1133);
        }
        1133 => {
            let _ = (0_i64, (l.v4.wrapping_add(11380_i64)));
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 1134 } else { 1135 });
        }
        1134 => {
            let _ = (0_i64, 0_i64);
            return Some(1135);
        }
        1135 => {
            let _ = (0_i64, (l.v4.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1136 } else { 1138 });
        }
        1136 => {
            return Some(1064);
        }
        1137 => {
            return Some(1138);
        }
        1138 => {
            l.v484 = (l.v4.wrapping_add(11256_i64));
            return Some(if ((l.v484.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1139 } else { 1141 });
        }
        1139 => {
            return Some(592);
        }
        1140 => {
            return Some(1141);
        }
        1141 => {
            l.v485 = ((296_i64.wrapping_mul(0_i64)).wrapping_add(l.v484));
            l.v486 = ((l.v482.wrapping_add(((l.v481 as i64).wrapping_add(312_i64)))) as u64);
            l.v487 = ((l.v485.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v487 as i64) <= (l.v486 as i64)) { 1142 } else { 1143 });
        }
        1142 => {
            let _ = sub_172658(&[(l.v486 as i64), (l.v487 as i64), 0_i64]);
            return Some(1143);
        }
        1143 => {
            let _ = (0_i64, (l.v485.wrapping_add(32_i64)));
            let _ = (0_i64, (432_i64.wrapping_mul((l.v486 as i64))));
            let _ = ((0_i64.wrapping_add((0_i64.wrapping_add(405_i64)))), l.v17);
            l.v481 = ((l.v481 as i64).wrapping_add(328_i64) as u64);
            // ++_R8;
            return Some(if ((l.mm as i64) != (l.v481 as i64)) { 1131 } else { 1144 });
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            l.v17 = (l.v998 as i64);
            return Some(if (l.v1079 != 2_i64) { 1146 } else { 1386 });
        }
        1146 => {
            l.v499 = l.v1089;
            return Some(if (l.v1089 != 0_i64) { 1147 } else { 1185 });
        }
        1147 => {
            l.v500 = ((l.v998 as i64).wrapping_add(4528_i64));
            l.v501 = (l.v1157 as i64);
            return Some(1148);
        }
        1148 => {
            let _ = (0_i64, (8_i64.wrapping_mul((l.v499.wrapping_add(450_i64)))));
            l.v502 = -1_i64;
            return Some(1149);
        }
        1149 => {
            return Some(if (0_i64 == 0_i64) { 1150 } else { 1156 });
        }
        1150 => {
            l.v502 = (l.v499.wrapping_add(450_i64));
            return Some(1151);
        }
        1151 => {
            l.v101 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v17 = (l.v998 as i64);
            return Some(if ((l.v101 as i64) != 0_i64) { 1152 } else { 1154 });
        }
        1152 => {
            return Some(1186);
        }
        1153 => {
            return Some(1154);
        }
        1154 => {
            l.v499 = (l.v499.wrapping_add(((8_i64.wrapping_mul(l.v502)).wrapping_add(456_i64))));
            return Some(1148);
        }
        1155 => {
            return Some(1156);
        }
        1156 => {
            l.v503 = (((if (l.v500 > (l.v499.wrapping_add(((8_i64.wrapping_mul(l.v502)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v500 < (l.v499.wrapping_add(((8_i64.wrapping_mul(l.v502)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v502 = (l.v502 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, 8_i64);
            return Some(if ((l.v503 as i64) == 1_i64) { 1149 } else { 1157 });
        }
        1157 => {
            return Some(if ((l.v503 as i64) != 0_i64) { 1158 } else { 1160 });
        }
        1158 => {
            return Some(1151);
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part29(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_c7d3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(if (l.v1166 != 0_i64) { 1161 } else { 1183 });
        }
        1161 => {
            l.v504 = ((l.v499.wrapping_add(((32_i64.wrapping_mul(l.v502)).wrapping_add(24_i64)))) as u32);
            l.v505 = (sub_109d660(&[l.v1165, l.v1164, (l.v504 as i64), l.v500]) as u64);
            l.v507 = (_mm_cvtsi32_si128(&[((l.v505 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v508 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v507 as i64), (l.v507 as i64)]), 0_i64]), 68_i64]) as i128);
            l.mm = (0_i64 as u64);
            return Some(1162);
        }
        1162 => {
            return Some(if true { 1163 } else { 1172 });
        }
        1163 => {
            l.v509 = ((l.v1144 & (l.v505 as i64)) as u64);
            l.v474 = (_mm_loadu_si128(&[(l.v1143.wrapping_add((l.v509 as i64)))]) as i128);
            l.v475 = (_mm_cmpeq_epi8(&[(l.v474 as i64), (l.v508 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v475 as i64)]));
            return Some(if (0_i64 != 0_i64) { 1165 } else { 1167 });
        }
        1164 => {
            l.mm = ((l.mm as i64).wrapping_add(16_i64) as u64);
            return Some(1162);
        }
        1165 => {
            return Some(1172);
        }
        1166 => {
            return Some(1167);
        }
        1167 => {
            return Some(1168);
        }
        1168 => {
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), -1_i64);
            l.v474 = (_mm_cmpeq_epi8(&[(l.v474 as i64), -1_i64]) as i128);
            l.v17 = (l.v998 as i64);
            return Some(if (_mm_movemask_epi8(&[(l.v474 as i64)]) != 0_i64) { 1169 } else { 1171 });
        }
        1169 => {
            l.mm = (0_i64 as u64);
            return Some(1182);
        }
        1170 => {
            return Some(1171);
        }
        1171 => {
            l.v505 = (((l.mm as i64).wrapping_add(((l.v509 as i64).wrapping_add(16_i64)))) as u64);
            return Some(1162);
        }
        1172 => {
            return Some(1173);
        }
        1173 => {
            return Some(if true { 1174 } else { 1181 });
        }
        1174 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v511 = (-80_i64.wrapping_mul((l.v1144 & ((l.v509 as i64).wrapping_add(0_i64)))));
            l.v17 = (l.v998 as i64);
            return Some(if ((l.v504 as i64) == (l.v1143.wrapping_add((l.v511.wrapping_sub(80_i64))))) { 1175 } else { 1177 });
        }
        1175 => {
            return Some(1181);
        }
        1176 => {
            return Some(1177);
        }
        1177 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1178 } else { 1180 });
        }
        1178 => {
            return Some(1168);
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            return Some(1173);
        }
        1181 => {
            l.v570 = ((l.v1143.wrapping_add((l.v511.wrapping_sub(48_i64)))) as f32);
            let _ = ((l.v1085 as i64), (l.v570 as i64));
            l.mm = ((((((l.mm as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(1182);
        }
        1182 => {
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), ((l.v1155 as i64).wrapping_add(0_i64)));
            return Some(1184);
        }
        1183 => {
            l.mm = (0_i64 as u64);
            l.v17 = (l.v998 as i64);
            return Some(1184);
        }
        1184 => {
            return Some(1187);
        }
        1185 => {
            return Some(1186);
        }
        1186 => {
            l.mm = (0_i64 as u64);
            return Some(1187);
        }
        1187 => {
            let _ = (0_i64, (l.v4.wrapping_add(11380_i64)));
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 1188 } else { 1189 });
        }
        1188 => {
            let _ = (0_i64, 0_i64);
            return Some(1189);
        }
        1189 => {
            let _ = (0_i64, (l.v4.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1190 } else { 1192 });
        }
        1190 => {
            return Some(1064);
        }
        1191 => {
            return Some(1192);
        }
        1192 => {
            l.v587 = (l.v4.wrapping_add(11256_i64));
            return Some(if ((l.v587.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1193 } else { 1195 });
        }
        1193 => {
            return Some(592);
        }
        1194 => {
            return Some(1195);
        }
        1195 => {
            l.v481 = ((l.v17.wrapping_add(493_i64)) as u64);
            l.v588 = ((296_i64.wrapping_mul(0_i64)).wrapping_add(l.v587));
            return Some(if ((l.v478.wrapping_sub(5_i64)) != 0_i64) { 1196 } else { 1207 });
        }
        1196 => {
            return Some(if (((l.v481 as i64) < (l.v478.wrapping_sub(312_i64))) && (((l.v478.wrapping_sub(336_i64)) != 0_i64) && (((l.v1084 as i64) & 1_i64) != 0_i64))) { 1197 } else { 1205 });
        }
        1197 => {
            l.v589 = (l.v478.wrapping_sub(320_i64));
            let _ = (l.s2g, (l.v589.wrapping_add(((328_i64.wrapping_mul((l.v481 as i64))).wrapping_add(312_i64)))));
            l.v590 = ((l.v589.wrapping_add(((328_i64.wrapping_mul((l.v481 as i64))).wrapping_add(320_i64)))) as i16);
            l.v591 = (l.v478.wrapping_sub(344_i64));
            l.v592 = (l.v591 as u64);
            let _ = sub_c7d3c0(&[l.dest, l.v588, (l.v592 as i64), (l.v591.wrapping_add(1_i64)), 0_i64]);
            return Some(if ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) && (({ let _ = ({ l.v471 = (_mm_shuffle_epi32(&[_mm_cmpeq_epi32(&[_mm_loadl_epi64(&[((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64))]), l.s2g]), 80_i64]) as i128); (l.v471 as i64) }); ((({ l.v593 = (_mm_movemask_pd(&[(l.v471 as i64)]) as u8); (l.v593 as i64) }) & 1_i64) != 0_i64) }) && ((((l.v593 as i64).wrapping_shr((1_i64 as u32))) != 0_i64) && (((l.dest.wrapping_add(0_i64)).wrapping_add(6_i64)) == (l.v590 as i64))))) { 1198 } else { 1203 });
        }
        1198 => {
            l.v594 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v594 as i64) <= (l.v592 as i64)) { 1199 } else { 1200 });
        }
        1199 => {
            let _ = sub_172658(&[(l.v592 as i64), (l.v594 as i64), 0_i64]);
            return Some(1200);
        }
        _ => None,
    }
}

// split-helper 31/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part30(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            l.v595 = (l.v588.wrapping_add(32_i64));
            l.v596 = (432_i64.wrapping_mul((l.v592 as i64)));
            let _ = ((l.v597 as i64), (l.v595.wrapping_add(((432_i64.wrapping_mul((l.v592 as i64))).wrapping_add(340_i64)))));
            let _ = ((l.v598 as i64), (l.v595.wrapping_add(((432_i64.wrapping_mul((l.v592 as i64))).wrapping_add(344_i64)))));
            let _ = ((l.v599 as i64), (l.v595.wrapping_add(((432_i64.wrapping_mul((l.v592 as i64))).wrapping_add(348_i64)))));
            l.v600 = (((l.v595.wrapping_add(((432_i64.wrapping_mul((l.v592 as i64))).wrapping_add(336_i64)))).wrapping_add(((0.5_f64).to_bits() as i64))) as f32);
            let _ = _mm_storel_ps(&[(l.v595.wrapping_add(((432_i64.wrapping_mul((l.v592 as i64))).wrapping_add(328_i64)))), _mm_add_ps(&[(l.v595.wrapping_add(((432_i64.wrapping_mul((l.v592 as i64))).wrapping_add(328_i64)))), 0_i64])]);
            let _ = ((l.v595.wrapping_add((l.v596.wrapping_add(336_i64)))), (l.v600 as i64));
            let _ = ((l.v595.wrapping_add((l.v596.wrapping_add(412_i64)))), 1_i64);
            l.v601 = ((l.v588.wrapping_add(40_i64)) as u64);
            l.v5 = l.v1005;
            return Some(if ((l.v601 as i64) <= (l.v592 as i64)) { 1201 } else { 1202 });
        }
        1201 => {
            let _ = sub_172658(&[(l.v592 as i64), (l.v601 as i64), 0_i64]);
            return Some(1202);
        }
        1202 => {
            let _ = ((l.v597 as i64), ((l.v597 as i64).wrapping_add(((0.0_f64).to_bits() as i64))));
            let _ = ((l.v598 as i64), ((l.v598 as i64).wrapping_add(((0.0_f64).to_bits() as i64))));
            let _ = ((l.v599 as i64), ((l.v599 as i64).wrapping_add(((0.0_f64).to_bits() as i64))));
            let _ = sub_bb7a10(&[((l.v588.wrapping_add(32_i64)).wrapping_add(l.v596)), (l.v597 as i64), (l.v598 as i64), (l.v599 as i64)]);
            return Some(1204);
        }
        1203 => {
            l.v5 = l.v1005;
            return Some(1204);
        }
        1204 => {
            l.v17 = (l.v998 as i64);
            return Some(1205);
        }
        1205 => {
            return Some(1387);
        }
        1206 => {
            return Some(1207);
        }
        1207 => {
            let _ = ((((l.v1080.wrapping_add(0_i64)) as u32) as i64), (l.mm as i64));
            l.v602 = ((l.v478.wrapping_sub(36_i64)) as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v603 as i64) <= (l.v602 as i64)) { 1208 } else { 1210 });
        }
        1208 => {
            return Some(1525);
        }
        1209 => {
            return Some(1210);
        }
        1210 => {
            let _ = (((l.v1076 as i64).wrapping_add(0_i64)), (l.v481 as i64));
            l.v604 = (l.v588.wrapping_add(32_i64));
            l.v605 = (432_i64.wrapping_mul((l.v602 as i64)));
            let _ = ((l.v471 as i64), (l.v471 as i64));
            let _ = ((l.v604.wrapping_add((l.v605.wrapping_add(332_i64)))), ((l.v471 as i64).wrapping_add(0_i64)));
            let _ = ((l.v604.wrapping_add((l.v605.wrapping_add(412_i64)))), 1_i64);
            let _ = (((l.v1074 as i64).wrapping_add(0_i64)), l.v478);
            l.v606 = (l.v478.wrapping_sub(384_i64));
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v606 == 0_i64) { 1211 } else { 1213 });
        }
        1211 => {
            return Some(1306);
        }
        1212 => {
            return Some(1213);
        }
        1213 => {
            let _ = (0_i64, (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(392_i64)));
            l.v607 = (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(368_i64));
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(360_i64)));
            return Some(if (((l.v1007 as i64) & 1_i64) != 0_i64) { 1214 } else { 1216 });
        }
        1214 => {
            l.v608 = ((if (((l.v1006 as i64) & 253_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v609 = (0_i64 as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(1220);
        }
        1215 => {
            return Some(1216);
        }
        1216 => {
            l.v609 = (0_i64 as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v603 as i64) <= (l.v609 as i64)) { 1217 } else { 1219 });
        }
        1217 => {
            return Some(1304);
        }
        1218 => {
            return Some(1219);
        }
        1219 => {
            l.v608 = (((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(405_i64)))) as i8);
            return Some(1220);
        }
        1220 => {
            return Some(if ((l.v603 as i64) <= (l.v609 as i64)) { 1221 } else { 1223 });
        }
        1221 => {
            return Some(1302);
        }
        1222 => {
            return Some(1223);
        }
        1223 => {
            let _ = ((l.v474 as i64), (l.v1121 as i64));
            let _ = (((l.v471 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v471 as i64), (l.v1121 as i64));
            let _ = (((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(405_i64)))), (l.v608 as i64));
            l.srcg = (((l.v471 as i64).wrapping_add(0_i64)) as i32);
            return Some(if ((l.v1079 & 1_i64) == 0_i64) { 1224 } else { 1225 });
        }
        1224 => {
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(1225);
        }
        1225 => {
            l.v610 = ((l.v1079 | (if ((l.v1049 as i64) == 0_i64) { 1_i64 } else { 0_i64 })) as i8);
            l.v1014 = (0_i64 as u64);
            l.v1033 = ((l.v610 as i64) as i8);
            let _ = (((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64), ((l.v471 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v1079 & 1_i64) | (if ((l.v1049 as i64) == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1226 } else { 1231 });
        }
        1226 => {
            l.v611 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v611 as i64) > (l.v609 as i64)) { 1227 } else { 1229 });
        }
        1227 => {
            let _ = sub_bb7a10(&[((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v609 as i64))))), (l.v471 as i64), ((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(344_i64)))), _mm_cvtsi32_si128(&[((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(348_i64))))])]);
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, (l.v1014 as i64));
            l.v610 = ((l.v1033 as i64) as i8);
            return Some(1232);
        }
        1228 => {
            return Some(1229);
        }
        1229 => {
            return Some(1230);
        }
        1230 => {
            let _ = sub_172658(&[(l.v609 as i64), (l.v611 as i64), 0_i64]);
            return Some(1231);
        }
        1231 => {
            return Some(1232);
        }
        1232 => {
            return Some(if (((l.v1055 as i64).wrapping_add(0_i64)) != 0_i64) { 1233 } else { 1243 });
        }
        1233 => {
            l.v612 = ((if (((l.v608 as i64) != 0_i64) && (((l.v607.wrapping_add(3_i64)) & 1_i64) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v619 = (l.v607 as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v603 as i64) > (l.v619 as i64)) { 1234 } else { 1241 });
        }
        1234 => {
            l.v481 = ((l.v588.wrapping_add(32_i64)) as u64);
            let _ = (((l.v481 as i64).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(405_i64)))), (l.v612 as i64));
            return Some(if (((l.v610 as i64) & 1_i64) != 0_i64) { 1235 } else { 1239 });
        }
        1235 => {
            l.v620 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v620 as i64) <= (l.v619 as i64)) { 1236 } else { 1238 });
        }
        1236 => {
            return Some(959);
        }
        1237 => {
            return Some(1238);
        }
        1238 => {
            let _ = sub_bb7a10(&[((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v619 as i64))))), (l.v471 as i64), ((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(344_i64)))), _mm_cvtsi32_si128(&[((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(348_i64))))])]);
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, (l.v1014 as i64));
            l.v610 = ((l.v1033 as i64) as i8);
            return Some(1239);
        }
        1239 => {
            return Some(1244);
        }
        _ => None,
    }
}

// split-helper 32/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part31(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            return Some(1241);
        }
        1241 => {
            return Some(1242);
        }
        1242 => {
            let _ = sub_172658(&[(l.v619 as i64), (l.v603 as i64), 0_i64]);
            return Some(1243);
        }
        1243 => {
            return Some(1244);
        }
        1244 => {
            return Some(if (l.v606 != 1_i64) { 1245 } else { 1305 });
        }
        1245 => {
            return Some(if (((l.v1007 as i64) & 1_i64) != 0_i64) { 1246 } else { 1248 });
        }
        1246 => {
            l.v621 = ((if (((l.v1006 as i64) & 253_i64) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v609 = ((0_i64.wrapping_add(12_i64)) as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(1250);
        }
        1247 => {
            return Some(1248);
        }
        1248 => {
            l.v609 = ((0_i64.wrapping_add(12_i64)) as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v603 as i64) > (l.v609 as i64)) { 1249 } else { 1303 });
        }
        1249 => {
            l.v621 = (((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(405_i64)))) as i8);
            return Some(1250);
        }
        1250 => {
            return Some(if ((l.v603 as i64) > (l.v609 as i64)) { 1251 } else { 1301 });
        }
        1251 => {
            let _ = (((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(405_i64)))), (l.v621 as i64));
            return Some(if (((l.v610 as i64) & 1_i64) != 0_i64) { 1252 } else { 1256 });
        }
        1252 => {
            l.v611 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v611 as i64) <= (l.v609 as i64)) { 1253 } else { 1255 });
        }
        1253 => {
            return Some(1230);
        }
        1254 => {
            return Some(1255);
        }
        1255 => {
            let _ = sub_bb7a10(&[((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v609 as i64))))), (l.v471 as i64), ((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(344_i64)))), _mm_cvtsi32_si128(&[((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(348_i64))))])]);
            let _ = (((l.v471 as i64).wrapping_add(0_i64)), ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, (l.v1014 as i64));
            l.v610 = ((l.v1033 as i64) as i8);
            return Some(1256);
        }
        1256 => {
            return Some(if (((l.v1055 as i64).wrapping_add(0_i64)) >= 0_i64) { 1257 } else { 1266 });
        }
        1257 => {
            l.v635 = ((if (((l.v621 as i64) != 0_i64) && (((l.v607.wrapping_add(7_i64)) & 1_i64) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v619 = ((l.v607.wrapping_add(4_i64)) as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v603 as i64) <= (l.v619 as i64)) { 1258 } else { 1260 });
        }
        1258 => {
            return Some(1242);
        }
        1259 => {
            return Some(1260);
        }
        1260 => {
            l.v481 = ((l.v588.wrapping_add(32_i64)) as u64);
            let _ = (((l.v481 as i64).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(405_i64)))), (l.v635 as i64));
            return Some(if (((l.v610 as i64) & 1_i64) != 0_i64) { 1261 } else { 1265 });
        }
        1261 => {
            l.v620 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v620 as i64) <= (l.v619 as i64)) { 1262 } else { 1264 });
        }
        1262 => {
            return Some(959);
        }
        1263 => {
            return Some(1264);
        }
        1264 => {
            let _ = sub_bb7a10(&[((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v619 as i64))))), (l.v471 as i64), ((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(344_i64)))), _mm_cvtsi32_si128(&[((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(348_i64))))])]);
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, (l.v1014 as i64));
            l.v610 = ((l.v1033 as i64) as i8);
            return Some(1265);
        }
        1265 => {
            return Some(1266);
        }
        1266 => {
            return Some(if (l.v606 == 2_i64) { 1267 } else { 1269 });
        }
        1267 => {
            return Some(1306);
        }
        1268 => {
            return Some(1269);
        }
        1269 => {
            return Some(if ((l.v1079 & 1_i64) == 0_i64) { 1270 } else { 1271 });
        }
        1270 => {
            let _ = (((l.v474 as i64).wrapping_add(0_i64)), 3206125978_i64);
            l.srcg = (-1088841318_i64 as i32);
            return Some(1271);
        }
        1271 => {
            let _ = (((l.v1075 as i64).wrapping_add(0_i64)), (12_i64.wrapping_mul(l.v606)));
            l.v704 = (l.v607.wrapping_add(11_i64));
            l.v705 = (2_i64 as u64);
            l.v706 = 24_i64;
            return Some(1272);
        }
        1272 => {
            return Some(if true { 1273 } else { 1300 });
        }
        1273 => {
            l.v609 = ((0_i64.wrapping_add(l.v706)) as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            l.v707 = ((if ((l.v1006 as i64) == 2_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if (((l.v1007 as i64) & 1_i64) == 0_i64) { 1274 } else { 1278 });
        }
        1274 => {
            return Some(if ((l.v603 as i64) <= (l.v609 as i64)) { 1275 } else { 1277 });
        }
        1275 => {
            return Some(1304);
        }
        1276 => {
            return Some(1277);
        }
        1277 => {
            l.v707 = (((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(405_i64)))) as i8);
            return Some(1278);
        }
        1278 => {
            return Some(if ((l.v603 as i64) <= (l.v609 as i64)) { 1279 } else { 1281 });
        }
        1279 => {
            return Some(1300);
        }
        _ => None,
    }
}

// split-helper 33/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part32(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            return Some(1281);
        }
        1281 => {
            let _ = (((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(405_i64)))), (l.v707 as i64));
            return Some(if (((l.v610 as i64) & 1_i64) != 0_i64) { 1282 } else { 1286 });
        }
        1282 => {
            l.v611 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v611 as i64) <= (l.v609 as i64)) { 1283 } else { 1285 });
        }
        1283 => {
            return Some(1230);
        }
        1284 => {
            return Some(1285);
        }
        1285 => {
            let _ = sub_bb7a10(&[((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v609 as i64))))), (l.srcg as i64), ((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(344_i64)))), _mm_cvtsi32_si128(&[((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v609 as i64))).wrapping_add(348_i64))))])]);
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, (l.v1014 as i64));
            l.v610 = ((l.v1033 as i64) as i8);
            return Some(1286);
        }
        1286 => {
            return Some(if ((l.v705 as i64) < ((l.v1055 as i64).wrapping_add(0_i64))) { 1287 } else { 1296 });
        }
        1287 => {
            l.v708 = ((if (((l.v707 as i64) != 0_i64) && ((l.v704 & 1_i64) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v619 = ((l.v704.wrapping_sub(3_i64)) as u64);
            l.v603 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v603 as i64) <= (l.v619 as i64)) { 1288 } else { 1290 });
        }
        1288 => {
            return Some(1242);
        }
        1289 => {
            return Some(1290);
        }
        1290 => {
            l.v481 = ((l.v588.wrapping_add(32_i64)) as u64);
            let _ = (((l.v481 as i64).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(405_i64)))), (l.v708 as i64));
            return Some(if (((l.v610 as i64) & 1_i64) != 0_i64) { 1291 } else { 1295 });
        }
        1291 => {
            l.v620 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v620 as i64) <= (l.v619 as i64)) { 1292 } else { 1294 });
        }
        1292 => {
            return Some(959);
        }
        1293 => {
            return Some(1294);
        }
        1294 => {
            let _ = sub_bb7a10(&[((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v619 as i64))))), (l.srcg as i64), ((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(344_i64)))), _mm_cvtsi32_si128(&[((l.v588.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v619 as i64))).wrapping_add(348_i64))))])]);
            let _ = (((l.v475 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, (l.v1014 as i64));
            l.v610 = ((l.v1033 as i64) as i8);
            return Some(1295);
        }
        1295 => {
            return Some(1296);
        }
        1296 => {
            l.v706 = (l.v706 as i64).wrapping_add(12_i64);
            l.v704 = (l.v704 as i64).wrapping_add(16_i64);
            l.v705 = (l.v705 as i64).wrapping_add(1_i64) as u64;
            return Some(if (((l.v1075 as i64).wrapping_add(0_i64)) == l.v706) { 1297 } else { 1299 });
        }
        1297 => {
            return Some(1306);
        }
        1298 => {
            return Some(1299);
        }
        1299 => {
            return Some(1272);
        }
        1300 => {
            return Some(1301);
        }
        1301 => {
            return Some(1302);
        }
        1302 => {
            let _ = sub_172658(&[(l.v609 as i64), (l.v603 as i64), 0_i64]);
            return Some(1303);
        }
        1303 => {
            return Some(1304);
        }
        1304 => {
            let _ = sub_172658(&[(l.v609 as i64), (l.v603 as i64), 0_i64]);
            return Some(1305);
        }
        1305 => {
            return Some(1306);
        }
        1306 => {
            l.v638 = ((l.v1074 as i64).wrapping_add(0_i64));
            l.v4 = l.a2;
            return Some(if ((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(200_i64)) == 1_i64) { 1307 } else { 1312 });
        }
        1307 => {
            let _ = (((l.v474 as i64).wrapping_add(0_i64)), ((l.v1158 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v1158 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1308 } else { 1311 });
        }
        1308 => {
            l.v639 = ((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(196_i64)) as u64);
            l.v640 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v640 as i64) <= (l.v639 as i64)) { 1309 } else { 1310 });
        }
        1309 => {
            let _ = sub_172658(&[(l.v639 as i64), (l.v640 as i64), 0_i64]);
            return Some(1310);
        }
        1310 => {
            l.v641 = ((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v639 as i64)))));
            l.v642 = ((((l.v642 as u32) as i64) | ((((((l.v1158 as i64).wrapping_add(0_i64)) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            l.v643 = (((l.v1158 as i64).wrapping_add(0_i64)) as f32);
            let _ = ((l.v642 as i64), ((l.v643 as i64).wrapping_add((l.v641.wrapping_add(340_i64)))));
            let _ = sub_bb7a10(&[l.v641, (l.v642 as i64), _mm_cvtsi32_si128(&[(l.v641.wrapping_add(344_i64))]), (l.v641.wrapping_add(348_i64))]);
            return Some(1311);
        }
        1311 => {
            return Some(1312);
        }
        1312 => {
            l.v644 = (l.v638.wrapping_sub(336_i64));
            l.v5 = l.v1005;
            return Some(if (l.v644 != 0_i64) { 1313 } else { 1328 });
        }
        1313 => {
            l.v645 = (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(344_i64));
            return Some(if (l.v1120 == 1_i64) { 1314 } else { 1319 });
        }
        1314 => {
            l.v646 = (l.v645 as u64);
            l.v647 = ((l.v588.wrapping_add(40_i64)) as u64);
            l.v648 = ((((l.v648 as u32) as i64) | (((((l.v1094 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            return Some(if ((l.v647 as i64) > (l.v646 as i64)) { 1315 } else { 1317 });
        }
        1315 => {
            l.v649 = ((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v646 as i64)))));
            l.v650 = (((l.v1139 as i64).wrapping_add(0_i64)) as f32);
            l.v651 = (_mm_movehl_ps(&[(l.v1139 as i64), (l.v1139 as i64)]) as f64);
            let _ = ((l.v651 as i64), (l.v651 as i64));
            let _ = ((l.v651 as i64), ((l.v651 as i64).wrapping_add((l.v649.wrapping_add(86_i64)))));
            let _ = ((l.v648 as i64), (l.v1094 as i64));
            let _ = ((l.v648 as i64), ((l.v648 as i64).wrapping_add((l.v649.wrapping_add(87_i64)))));
            let _ = sub_bb7a10(&[l.v649, ((((l.v650 as i64).wrapping_add((l.v649.wrapping_add(85_i64)))) as u32) as i64), (l.v651 as i64), (l.v648 as i64)]);
            return Some(1320);
        }
        1316 => {
            return Some(1317);
        }
        1317 => {
            return Some(1318);
        }
        1318 => {
            let _ = sub_172658(&[(l.v646 as i64), (l.v647 as i64), 0_i64]);
            return Some(1319);
        }
        1319 => {
            return Some(1320);
        }
        _ => None,
    }
}

// split-helper 34/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part33(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_3f82e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c49b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cc4360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            return Some(if ((l.v644 != 1_i64) && (l.v1102 == 1_i64)) { 1321 } else { 1327 });
        }
        1321 => {
            l.v652 = ((l.v1152 as i64) as f32);
            let _ = ((l.v1055 as i64), (l.v652 as i64));
            l.v653 = (_mm_movehl_ps(&[(l.v1152 as i64), (l.v1152 as i64)]) as f32);
            let _ = ((l.v1075 as i64), (l.v653 as i64));
            l.v654 = (36_i64.wrapping_mul(l.v644));
            l.v655 = ((l.v1153 as i64) as f32);
            l.v1015 = ((l.v655 as i64) as f32);
            l.v656 = 36_i64;
            return Some(1322);
        }
        1322 => {
            l.v646 = ((l.v645.wrapping_add(({ let _d = 4_i64; if _d == 0 { 0_i64 } else { l.v656.wrapping_div(_d) } }))) as u64);
            l.v647 = ((l.v588.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v647 as i64) <= (l.v646 as i64)) { 1323 } else { 1325 });
        }
        1323 => {
            return Some(1318);
        }
        1324 => {
            return Some(1325);
        }
        1325 => {
            l.v657 = ((l.v588.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v646 as i64)))));
            let _ = ((l.v658 as i64), (l.v657.wrapping_add(85_i64)));
            let _ = ((l.v658 as i64), ((l.v658 as i64).wrapping_add((l.v1055 as i64))));
            let _ = ((l.v659 as i64), (l.v657.wrapping_add(86_i64)));
            let _ = ((l.v659 as i64), ((l.v659 as i64).wrapping_add((l.v1075 as i64))));
            let _ = ((l.v660 as i64), (l.v657.wrapping_add(87_i64)));
            let _ = ((l.v660 as i64), ((l.v660 as i64).wrapping_add((l.v1015 as i64))));
            let _ = sub_bb7a10(&[l.v657, (l.v658 as i64), (l.v659 as i64), (l.v660 as i64)]);
            l.v656 = (l.v656 as i64).wrapping_add(36_i64);
            return Some(if (l.v654 != l.v656) { 1322 } else { 1326 });
        }
        1326 => {
            return Some(1327);
        }
        1327 => {
            return Some(1328);
        }
        1328 => {
            l.v17 = (l.v998 as i64);
            l.v46 = (((l.v998 as i64).wrapping_add(4616_i64)) as u64);
            return Some(if (((l.v1076 as i64).wrapping_add(0_i64)) < (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(312_i64))) { 1329 } else { 1372 });
        }
        1329 => {
            l.v661 = (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(320_i64));
            l.v662 = (328_i64.wrapping_mul(((l.v1076 as i64).wrapping_add(0_i64))));
            l.v663 = sub_cc4360(&[l.a2, (l.v603 as i64), (l.v481 as i64), ((l.v1076 as i64).wrapping_add(0_i64)), 0_i64, (l.v471 as i64), (l.v474 as i64), (l.v475 as i64)]);
            l.v664 = ((l.v661.wrapping_add((l.v662.wrapping_add(312_i64)))) as u64);
            l.v665 = ((l.v663.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v665 as i64) <= (l.v664 as i64)) { 1330 } else { 1331 });
        }
        1330 => {
            let _ = sub_172658(&[(l.v664 as i64), (l.v665 as i64), 0_i64]);
            return Some(1331);
        }
        1331 => {
            l.v666 = (l.v662.wrapping_add(l.v661));
            l.v667 = (l.v663.wrapping_add(32_i64));
            let _ = (((l.v471 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v471 as i64), (((0.60000002_f64).to_bits() as i64).wrapping_sub((l.v667.wrapping_add(((432_i64.wrapping_mul((l.v664 as i64))).wrapping_add(336_i64)))))));
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), ((l.v471 as i64).wrapping_add(0_i64)));
            let _ = (0_i64, (l.v666.wrapping_add(30_i64)));
            l.v668 = ((l.v666.wrapping_add(31_i64)) as u64);
            l.v17 = (l.v998 as i64);
            return Some(if ((l.v666.wrapping_add(74_i64)) == 2_i64) { 1332 } else { 1343 });
        }
        1332 => {
            return Some(if ((0_i64 & 1_i64) == 0_i64) { 1333 } else { 1335 });
        }
        1333 => {
            return Some(1373);
        }
        1334 => {
            return Some(1335);
        }
        1335 => {
            return Some(1336);
        }
        1336 => {
            return Some(if ((l.v665 as i64) <= (l.v668 as i64)) { 1337 } else { 1338 });
        }
        1337 => {
            let _ = sub_172658(&[(l.v668 as i64), (l.v665 as i64), 0_i64]);
            return Some(1338);
        }
        1338 => {
            l.v710 = (432_i64.wrapping_mul((l.v668 as i64)));
            l.v702 = ((l.v663.wrapping_add(32_i64)).wrapping_add(l.v710));
            let _ = ((l.v702.wrapping_add(336_i64)), 0_i64);
            let _ = ((l.v702.wrapping_add(328_i64)), 0_i64);
            let _ = ((l.v702.wrapping_add(412_i64)), 1_i64);
            let _ = sub_c49b00(&[l.v702, (l.v665 as i64), l.v667, l.v710, 0_i64, (l.v998 as i64), ((0.0_f64).to_bits() as i64)]);
            l.v703 = ((if (l.v1102 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1339);
        }
        1339 => {
            l.v17 = (l.v998 as i64);
            return Some(if ((l.v703 as i64) != 0_i64) { 1340 } else { 1341 });
        }
        1340 => {
            l.v711 = ((l.v1152 as i64) as f32);
            l.v712 = (_mm_movehl_ps(&[(l.v1152 as i64), (l.v1152 as i64)]) as f32);
            l.v713 = ((l.v1153 as i64) as f32);
            let _ = sub_3f82e0(&[l.dest, 4_i64, (l.v711 as i64), (l.v712 as i64), (l.v713 as i64)]);
            l.v714 = ((l.dest.wrapping_add(0_i64)) as i128);
            l.v715 = ((l.v702.wrapping_add(336_i64)) as i128);
            l.v716 = ((l.v702.wrapping_add(328_i64)) as i128);
            let _ = (((l.v715 as i64).wrapping_add(0_i64)), (((l.v715 as i64).wrapping_add(0_i64)).wrapping_sub((l.v1055 as i64))));
            l.v717 = (_mm_shuffle_ps(&[(l.v716 as i64), _mm_shuffle_ps(&[(l.v715 as i64), (l.v716 as i64), 48_i64]), 132_i64]) as i128);
            l.v718 = (_mm_mul_ps(&[(l.dest.wrapping_add(0_i64)), (l.dest.wrapping_add(0_i64))]) as i128);
            l.v719 = (_mm_mul_ps(&[_mm_sub_ps(&[_mm_shuffle_ps(&[(l.v718 as i64), (l.v718 as i64), 255_i64]), _mm_add_ps(&[_mm_add_ps(&[_mm_shuffle_ps(&[(l.v718 as i64), (l.v718 as i64), 85_i64]), _mm_shuffle_ps(&[(l.v718 as i64), (l.v718 as i64), 0_i64])]), _mm_shuffle_ps(&[(l.v718 as i64), (l.v718 as i64), 170_i64])])]), _mm_shuffle_ps(&[(l.v716 as i64), (l.v715 as i64), 4_i64])]) as i128);
            l.v720 = (_mm_mul_ps(&[(l.dest.wrapping_add(0_i64)), (l.v717 as i64)]) as i128);
            let _ = (((l.v716 as i64).wrapping_add(0_i64)), ((_mm_shuffle_ps(&[(l.v720 as i64), (l.v720 as i64), 85_i64]).wrapping_add(0_i64)).wrapping_add(((l.v720 as i64).wrapping_add(0_i64)))));
            l.v721 = (_mm_movehl_ps(&[(l.v720 as i64), (l.v720 as i64)]) as i128);
            let _ = (((l.v721 as i64).wrapping_add(0_i64)), ((((l.v721 as i64).wrapping_add(0_i64)).wrapping_add(((l.v716 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v721 as i64).wrapping_add(0_i64)).wrapping_add(((l.v716 as i64).wrapping_add(0_i64)))))));
            l.v722 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v721 as i64), (l.v721 as i64), 0_i64]), (l.dest.wrapping_add(0_i64))]), (l.v719 as i64)]) as i128);
            l.v723 = (_mm_sub_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.dest.wrapping_add(0_i64)), (l.dest.wrapping_add(0_i64)), 210_i64]), (l.v717 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v717 as i64), (l.v717 as i64), 210_i64]), (l.dest.wrapping_add(0_i64))])]) as i128);
            l.v724 = (_mm_add_ps(&[(l.dest.wrapping_add(0_i64)), (l.dest.wrapping_add(0_i64))]) as i128);
            l.v725 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v724 as i64), (l.v724 as i64), 255_i64]), _mm_shuffle_ps(&[(l.v723 as i64), (l.v723 as i64), 210_i64])]), (l.v722 as i64)]) as i128);
            let _ = (((l.v722 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v725 as i64), (l.v725 as i64)]).wrapping_add((l.v1055 as i64))));
            let _ = _mm_storel_ps(&[(l.v702.wrapping_add(328_i64)), _mm_add_ps(&[(l.v725 as i64), 0_i64])]);
            let _ = ((l.v702.wrapping_add(336_i64)), ((l.v722 as i64).wrapping_add(0_i64)));
            let _ = ((l.v702.wrapping_add(412_i64)), 1_i64);
            l.v726 = ((l.v702.wrapping_add(176_i64)) as i128);
            let _ = sub_c49b00(&[l.v702, l.v729, l.v727, l.v728, l.v730, l.v731, _mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v726 as i64), (l.v726 as i64), 177_i64]), _mm_shuffle_ps(&[(l.v714 as i64), (l.v714 as i64), 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v726 as i64), (l.v726 as i64), 78_i64]), _mm_shuffle_ps(&[(l.v714 as i64), (l.v714 as i64), 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v726 as i64), (l.v726 as i64), 27_i64]), _mm_shuffle_ps(&[(l.v714 as i64), (l.v714 as i64), 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v714 as i64), (l.v714 as i64), 255_i64]), (l.v726 as i64)])])])]);
            l.v17 = (l.v998 as i64);
            return Some(1341);
        }
        1341 => {
            return Some(1373);
        }
        1342 => {
            return Some(1343);
        }
        1343 => {
            l.v669 = ((l.v666.wrapping_add(68_i64)) as u64);
            l.v670 = ((l.v666.wrapping_add(71_i64)) as u64);
            return Some(if ((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(8_i64)) != 0_i64) { 1344 } else { 1362 });
        }
        1344 => {
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 1345 } else { 1348 });
        }
        1345 => {
            return Some(if ((l.v665 as i64) <= (l.v668 as i64)) { 1346 } else { 1347 });
        }
        1346 => {
            let _ = sub_172658(&[(l.v666.wrapping_add(31_i64)), (l.v665 as i64), 0_i64]);
            return Some(1347);
        }
        1347 => {
            let _ = ((l.v667.wrapping_add(((432_i64.wrapping_mul((l.v668 as i64))).wrapping_add(405_i64)))), 0_i64);
            l.v665 = ((l.v663.wrapping_add(40_i64)) as u64);
            return Some(1348);
        }
        1348 => {
            return Some(if ((l.v665 as i64) > (l.v669 as i64)) { 1349 } else { 1361 });
        }
        1349 => {
            l.v671 = (l.v663.wrapping_add(32_i64));
            l.v672 = (432_i64.wrapping_mul((l.v669 as i64)));
            let _ = ((l.v671.wrapping_add(((432_i64.wrapping_mul((l.v669 as i64))).wrapping_add(405_i64)))), 1_i64);
            l.v673 = ((l.v663.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v673 as i64) <= (l.v669 as i64)) { 1350 } else { 1352 });
        }
        1350 => {
            return Some(1359);
        }
        1351 => {
            return Some(1352);
        }
        1352 => {
            l.v674 = l.v663;
            l.v675 = ((l.v663.wrapping_add(32_i64)).wrapping_add(l.v672));
            let _ = ((l.v675.wrapping_add(336_i64)), 0_i64);
            let _ = ((l.v675.wrapping_add(328_i64)), 0_i64);
            let _ = ((l.v675.wrapping_add(412_i64)), 1_i64);
            let _ = sub_c49b00(&[l.v675, (l.v673 as i64), l.v671, l.v672, 0_i64, (l.v998 as i64), ((0.0_f64).to_bits() as i64)]);
            return Some(if (l.v1120 == 1_i64) { 1353 } else { 1354 });
        }
        1353 => {
            l.v679 = (((l.v1139 as i64).wrapping_add(0_i64)) as f32);
            l.v680 = (_mm_movehl_ps(&[(l.v1139 as i64), (l.v1139 as i64)]) as f32);
            l.v681 = ((l.v1094 as i64) as f32);
            let _ = sub_3f82e0(&[l.dest, 4_i64, (l.v679 as i64), (l.v680 as i64), (l.v681 as i64)]);
            l.v682 = ((l.dest.wrapping_add(0_i64)) as i128);
            l.v683 = ((l.v675.wrapping_add(336_i64)) as i128);
            l.v684 = ((l.v675.wrapping_add(328_i64)) as i128);
            let _ = (((l.v683 as i64).wrapping_add(0_i64)), (((l.v683 as i64).wrapping_add(0_i64)).wrapping_sub((l.v1055 as i64))));
            l.v685 = (_mm_shuffle_ps(&[(l.v684 as i64), _mm_shuffle_ps(&[(l.v683 as i64), (l.v684 as i64), 48_i64]), 132_i64]) as i128);
            l.v686 = (_mm_mul_ps(&[(l.dest.wrapping_add(0_i64)), (l.dest.wrapping_add(0_i64))]) as i128);
            l.v687 = (_mm_mul_ps(&[_mm_sub_ps(&[_mm_shuffle_ps(&[(l.v686 as i64), (l.v686 as i64), 255_i64]), _mm_add_ps(&[_mm_add_ps(&[_mm_shuffle_ps(&[(l.v686 as i64), (l.v686 as i64), 85_i64]), _mm_shuffle_ps(&[(l.v686 as i64), (l.v686 as i64), 0_i64])]), _mm_shuffle_ps(&[(l.v686 as i64), (l.v686 as i64), 170_i64])])]), _mm_shuffle_ps(&[(l.v684 as i64), (l.v683 as i64), 4_i64])]) as i128);
            l.v688 = (_mm_mul_ps(&[(l.dest.wrapping_add(0_i64)), (l.v685 as i64)]) as i128);
            let _ = (((l.v684 as i64).wrapping_add(0_i64)), ((_mm_shuffle_ps(&[(l.v688 as i64), (l.v688 as i64), 85_i64]).wrapping_add(0_i64)).wrapping_add(((l.v688 as i64).wrapping_add(0_i64)))));
            l.v689 = (_mm_movehl_ps(&[(l.v688 as i64), (l.v688 as i64)]) as i128);
            let _ = (((l.v689 as i64).wrapping_add(0_i64)), ((((l.v689 as i64).wrapping_add(0_i64)).wrapping_add(((l.v684 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v689 as i64).wrapping_add(0_i64)).wrapping_add(((l.v684 as i64).wrapping_add(0_i64)))))));
            l.v690 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v689 as i64), (l.v689 as i64), 0_i64]), (l.dest.wrapping_add(0_i64))]), (l.v687 as i64)]) as i128);
            l.v691 = (_mm_sub_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.dest.wrapping_add(0_i64)), (l.dest.wrapping_add(0_i64)), 210_i64]), (l.v685 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v685 as i64), (l.v685 as i64), 210_i64]), (l.dest.wrapping_add(0_i64))])]) as i128);
            l.v692 = (_mm_add_ps(&[(l.dest.wrapping_add(0_i64)), (l.dest.wrapping_add(0_i64))]) as i128);
            l.v693 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v692 as i64), (l.v692 as i64), 255_i64]), _mm_shuffle_ps(&[(l.v691 as i64), (l.v691 as i64), 210_i64])]), (l.v690 as i64)]) as i128);
            let _ = (((l.v690 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v693 as i64), (l.v693 as i64)]).wrapping_add((l.v1055 as i64))));
            let _ = _mm_storel_ps(&[(l.v675.wrapping_add(328_i64)), _mm_add_ps(&[(l.v693 as i64), 0_i64])]);
            let _ = ((l.v675.wrapping_add(336_i64)), ((l.v690 as i64).wrapping_add(0_i64)));
            let _ = ((l.v675.wrapping_add(412_i64)), 1_i64);
            l.v694 = ((l.v675.wrapping_add(176_i64)) as i128);
            let _ = sub_c49b00(&[l.v675, l.v697, l.v695, l.v696, l.v698, l.v699, _mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v694 as i64), (l.v694 as i64), 177_i64]), _mm_shuffle_ps(&[(l.v682 as i64), (l.v682 as i64), 170_i64])]), 0_i64]), _mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v694 as i64), (l.v694 as i64), 78_i64]), _mm_shuffle_ps(&[(l.v682 as i64), (l.v682 as i64), 85_i64])]), 0_i64])]), _mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v694 as i64), (l.v694 as i64), 27_i64]), _mm_shuffle_ps(&[(l.v682 as i64), (l.v682 as i64), 0_i64])]), 0_i64]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v682 as i64), (l.v682 as i64), 255_i64]), (l.v694 as i64)])])])]);
            return Some(1354);
        }
        1354 => {
            l.v665 = ((l.v674.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v665 as i64) > (l.v670 as i64)) { 1355 } else { 1360 });
        }
        1355 => {
            l.v700 = (432_i64.wrapping_mul((l.v670 as i64)));
            let _ = (((l.v674.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v670 as i64))).wrapping_add(405_i64)))), 1_i64);
            l.v673 = ((l.v674.wrapping_add(40_i64)) as u64);
            l.v669 = ((l.v670 as i64) as u64);
            return Some(if ((l.v673 as i64) > (l.v670 as i64)) { 1356 } else { 1358 });
        }
        1356 => {
            l.v701 = (l.v674.wrapping_add(32_i64));
            l.v702 = (l.v701.wrapping_add(l.v700));
            let _ = ((l.v701.wrapping_add((l.v700.wrapping_add(336_i64)))), 0_i64);
            let _ = ((l.v701.wrapping_add((l.v700.wrapping_add(328_i64)))), 0_i64);
            let _ = ((l.v701.wrapping_add((l.v700.wrapping_add(412_i64)))), 1_i64);
            let _ = sub_c49b00(&[(l.v701.wrapping_add(l.v700)), (l.v673 as i64), l.v676, l.v701, l.v677, l.v678, ((0.0_f64).to_bits() as i64)]);
            l.v703 = ((if (l.v1102 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1339);
        }
        1357 => {
            return Some(1358);
        }
        1358 => {
            return Some(1359);
        }
        1359 => {
            let _ = sub_172658(&[(l.v669 as i64), (l.v673 as i64), 0_i64]);
            return Some(1360);
        }
        _ => None,
    }
}

// split-helper 35/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part34(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c8b940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            l.v669 = ((l.v670 as i64) as u64);
            return Some(1361);
        }
        1361 => {
            let _ = sub_172658(&[(l.v669 as i64), (l.v665 as i64), 0_i64]);
            return Some(1362);
        }
        1362 => {
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 1363 } else { 1371 });
        }
        1363 => {
            return Some(if ((l.v665 as i64) > (l.v669 as i64)) { 1364 } else { 1370 });
        }
        1364 => {
            let _ = ((l.v667.wrapping_add(((432_i64.wrapping_mul((l.v669 as i64))).wrapping_add(405_i64)))), 0_i64);
            l.v665 = ((l.v663.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v665 as i64) > (l.v670 as i64)) { 1365 } else { 1369 });
        }
        1365 => {
            let _ = (((l.v663.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v670 as i64))).wrapping_add(405_i64)))), 0_i64);
            l.v709 = ((l.v663.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v709 as i64) <= (l.v668 as i64)) { 1366 } else { 1367 });
        }
        1366 => {
            let _ = sub_172658(&[(l.v668 as i64), (l.v709 as i64), 0_i64]);
            return Some(1367);
        }
        1367 => {
            l.v667 = (l.v663.wrapping_add(32_i64));
            let _ = ((l.v667.wrapping_add(((432_i64.wrapping_mul((l.v668 as i64))).wrapping_add(405_i64)))), 1_i64);
            l.v665 = ((l.v663.wrapping_add(40_i64)) as u64);
            return Some(1336);
        }
        1368 => {
            return Some(1369);
        }
        1369 => {
            l.v669 = ((l.v670 as i64) as u64);
            return Some(1370);
        }
        1370 => {
            let _ = sub_172658(&[(l.v669 as i64), (l.v665 as i64), 0_i64]);
            return Some(1371);
        }
        1371 => {
            return Some(1372);
        }
        1372 => {
            return Some(1373);
        }
        1373 => {
            let _ = (0_i64, (l.a2.wrapping_add(11380_i64)));
            return Some(if ((l.a2.wrapping_add(11376_i64)) == 0_i64) { 1374 } else { 1375 });
        }
        1374 => {
            let _ = (0_i64, 0_i64);
            return Some(1375);
        }
        1375 => {
            let _ = (0_i64, (l.a2.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1376 } else { 1378 });
        }
        1376 => {
            return Some(1064);
        }
        1377 => {
            return Some(1378);
        }
        1378 => {
            l.v732 = (l.a2.wrapping_add(11256_i64));
            l.mm = ((296_i64.wrapping_mul(0_i64)) as u64);
            return Some(if ((l.v732.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1379 } else { 1381 });
        }
        1379 => {
            return Some(592);
        }
        1380 => {
            return Some(1381);
        }
        1381 => {
            l.v481 = ((((l.v1080.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v478 = ((l.v1074 as i64).wrapping_add(0_i64));
            return Some(if (((l.v1080.wrapping_add(0_i64)) & (l.v1050 as i64)) != 0_i64) { 1382 } else { 1385 });
        }
        1382 => {
            l.v733 = ((l.mm as i64).wrapping_add(l.v732));
            l.v734 = ((l.s2g.wrapping_add(0_i64)) as u64);
            l.v735 = ((l.v733.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v735 as i64) <= (l.v734 as i64)) { 1383 } else { 1384 });
        }
        1383 => {
            let _ = sub_172658(&[(l.v734 as i64), (l.v735 as i64), 0_i64]);
            return Some(1384);
        }
        1384 => {
            let _ = sub_bb7a10(&[((l.v733.wrapping_add(32_i64)).wrapping_add((432_i64.wrapping_mul((l.v734 as i64))))), ((l.v733.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v734 as i64))).wrapping_add(340_i64)))), _mm_cvtsi32_si128(&[((l.v1085 as i64).wrapping_add(0_i64))]), _mm_cvtsi32_si128(&[((l.v733.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v734 as i64))).wrapping_add(348_i64))))])]);
            l.v17 = (l.v998 as i64);
            return Some(1385);
        }
        1385 => {
            return Some(1386);
        }
        1386 => {
            return Some(1387);
        }
        1387 => {
            return Some(if ((l.v478.wrapping_sub(104_i64)) != 1_i64) { 1388 } else { 1390 });
        }
        1388 => {
            return Some(1556);
        }
        1389 => {
            return Some(1390);
        }
        1390 => {
            l.v488 = ((l.v17.wrapping_add(493_i64)) as u64);
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), (l.v478.wrapping_sub(100_i64)));
            let _ = (((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v478.wrapping_sub(96_i64)));
            l.v489 = ((l.v478.wrapping_sub(92_i64)) as i32);
            l.v490 = l.v478;
            l.v491 = ((l.v478.wrapping_sub(312_i64)) as u64);
            let _ = (((l.v1074 as i64).wrapping_add(0_i64)), l.v490);
            l.v1031 = ((l.v489 as i64) as i32);
            return Some(if ((l.v488 as i64) >= (l.v491 as i64)) { 1391 } else { 1396 });
        }
        1391 => {
            l.v494 = (0_i64 != 0_i64);
            l.mm = (((l.v1074 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(336_i64)) != 0_i64) { 1392 } else { 1394 });
        }
        1392 => {
            return Some(1416);
        }
        1393 => {
            return Some(1394);
        }
        1394 => {
            return Some(1405);
        }
        1395 => {
            return Some(1396);
        }
        1396 => {
            l.v492 = (l.v490.wrapping_sub(320_i64));
            l.v46 = ((l.v492.wrapping_add(((328_i64.wrapping_mul((l.v488 as i64))).wrapping_add(272_i64)))) as u64);
            let _ = ((l.s2g.wrapping_add(0_i64)), (l.v492.wrapping_add(((328_i64.wrapping_mul((l.v488 as i64))).wrapping_add(276_i64)))));
            l.v493 = ((l.v492.wrapping_add(((328_i64.wrapping_mul((l.v488 as i64))).wrapping_add(296_i64)))) as i32);
            l.v481 = ((l.v492.wrapping_add(((328_i64.wrapping_mul((l.v488 as i64))).wrapping_add(308_i64)))) as u64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v492.wrapping_add(((328_i64.wrapping_mul((l.v488 as i64))).wrapping_add(308_i64)))));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v492.wrapping_add(((328_i64.wrapping_mul((l.v488 as i64))).wrapping_add(300_i64)))));
            return Some(if ((l.v493 as i64) != 2_i64) { 1397 } else { 1412 });
        }
        1397 => {
            l.v569 = sub_c8b940(&[l.v4, 0_i64, (l.v481 as i64), (328_i64.wrapping_mul((l.v488 as i64))), 0_i64, (l.v471 as i64)]);
            let _ = (0_i64, (l.v569.wrapping_add(40_i64)));
            return Some(if (0_i64 > (l.v46 as i64)) { 1398 } else { 1410 });
        }
        1398 => {
            return Some(if (((l.v569.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v46 as i64))).wrapping_add(405_i64)))) == 1_i64) { 1399 } else { 1400 });
        }
        1399 => {
            l.v1097 = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)) as i32);
            l.v1096 = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            l.v494 = ((if ((l.v493 as i64) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1401);
        }
        _ => None,
    }
}

// split-helper 36/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part35(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        1400 => {
            l.v494 = (0_i64 != 0_i64);
            return Some(1401);
        }
        1401 => {
            l.v5 = l.v1005;
            l.v17 = (l.v998 as i64);
            l.v489 = ((l.v1031 as i64) as i32);
            l.mm = (((l.v1074 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(336_i64)) != 0_i64) { 1402 } else { 1404 });
        }
        1402 => {
            return Some(1416);
        }
        1403 => {
            return Some(1404);
        }
        1404 => {
            return Some(1405);
        }
        1405 => {
            return Some(if ((l.v494 as i64) != 0_i64) { 1406 } else { 1408 });
        }
        1406 => {
            return Some(1418);
        }
        1407 => {
            return Some(1408);
        }
        1408 => {
            return Some(1424);
        }
        1409 => {
            return Some(1410);
        }
        1410 => {
            return Some(1411);
        }
        1411 => {
            let _ = sub_172658(&[(l.v46 as i64), 0_i64, 0_i64]);
            return Some(1412);
        }
        1412 => {
            l.v494 = (0_i64 != 0_i64);
            l.v5 = l.v1005;
            l.mm = (((l.v1074 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(336_i64)) == 0_i64) { 1413 } else { 1415 });
        }
        1413 => {
            return Some(1405);
        }
        1414 => {
            return Some(1415);
        }
        1415 => {
            return Some(1416);
        }
        1416 => {
            return Some(if ((l.v494 as i64) != 0_i64) { 1417 } else { 1420 });
        }
        1417 => {
            return Some(1418);
        }
        1418 => {
            l.v1058 = (((((l.v1058 as i64) >> 32) << 32) | (((l.v1097 as i64) as u32) as i64)));
            l.v1057 = (l.v1096 as i64);
            l.v17 = (l.s2g.wrapping_add(0_i64));
            return Some(1429);
        }
        1419 => {
            return Some(1420);
        }
        1420 => {
            return Some(if (((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(120_i64)) & 1_i64) != 0_i64) { 1421 } else { 1423 });
        }
        1421 => {
            l.v516 = (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(344_i64));
            l.v1058 = (((((l.v1058 as i64) >> 32) << 32) | ((((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(116_i64)).wrapping_add(8_i64)) as u32) as i64)));
            l.mm = ((((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(116_i64)) as u64);
            l.v1057 = (l.mm as i64);
            l.v46 = (l.v516 as u64);
            l.v17 = (l.v516.wrapping_add(1_i64));
            return Some(1429);
        }
        1422 => {
            return Some(1423);
        }
        1423 => {
            return Some(1424);
        }
        1424 => {
            return Some(if ((l.v488 as i64) >= (l.v491 as i64)) { 1425 } else { 1427 });
        }
        1425 => {
            l.v46 = ((l.v17.wrapping_add(4616_i64)) as u64);
            return Some(1553);
        }
        1426 => {
            return Some(1427);
        }
        1427 => {
            l.v478 = ((l.v1074 as i64).wrapping_add(0_i64));
            l.v517 = (((l.v1074 as i64).wrapping_add(0_i64)).wrapping_sub(320_i64));
            l.mm = ((328_i64.wrapping_mul((l.v488 as i64))) as u64);
            return Some(if ((((l.v517.wrapping_add(((328_i64.wrapping_mul((l.v488 as i64))).wrapping_add(120_i64)))) & 1_i64) != 0_i64) && (((({ l.v518 = ((l.mm as i64).wrapping_add(l.v517)); (l.v518 as i64) }).wrapping_add(136_i64)) & 1_i64) != 0_i64)) { 1428 } else { 1554 });
        }
        1428 => {
            l.v1058 = (((((l.v1058 as i64) >> 32) << 32) | (((l.v518.wrapping_add(148_i64)) as u32) as i64)));
            l.mm = ((l.v518.wrapping_add(140_i64)) as u64);
            l.v1057 = (l.mm as i64);
            l.v46 = ((l.v518.wrapping_add(124_i64)) as u64);
            l.v17 = (l.v518.wrapping_add(128_i64));
            return Some(1429);
        }
        1429 => {
            l.v1077 = ((((((l.v1077 as i64) >> 32) << 32) | (((l.v46 as i64) as u32) as i64))) as i128);
            let _ = (((l.v1077 as i64).wrapping_add(4_i64)), l.v17);
            let _ = (0_i64, (l.v4.wrapping_add(11380_i64)));
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 1430 } else { 1431 });
        }
        1430 => {
            let _ = (0_i64, 0_i64);
            return Some(1431);
        }
        1431 => {
            let _ = (0_i64, (l.v4.wrapping_add(11264_i64)));
            l.v519 = (((l.v1055 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (0_i64 <= 0_i64) { 1432 } else { 1434 });
        }
        1432 => {
            return Some(1064);
        }
        1433 => {
            return Some(1434);
        }
        1434 => {
            l.v520 = (l.v4.wrapping_add(11256_i64));
            l.v521 = ((l.v1127 as i64) as i32);
            l.v522 = ((l.v1128 as i64) as i32);
            return Some(if ((l.v520.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1435 } else { 1437 });
        }
        1435 => {
            return Some(592);
        }
        1436 => {
            return Some(1437);
        }
        1437 => {
            l.v523 = ((296_i64.wrapping_mul(0_i64)).wrapping_add(l.v520));
            let _ = (0_i64, (l.v523.wrapping_add(64_i64)));
            l.v1013 = l.v523;
            return Some(if (0_i64 <= ((l.v1055 as i64).wrapping_add(0_i64))) { 1438 } else { 1440 });
        }
        1438 => {
            return Some(1451);
        }
        1439 => {
            return Some(1440);
        }
        _ => None,
    }
}

// split-helper 37/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part36(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_bc5da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c14380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c7d460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            l.v524 = (l.v523.wrapping_add(56_i64));
            return Some(if ((l.v524.wrapping_add((4_i64.wrapping_mul(((l.v1055 as i64).wrapping_add(0_i64)))))) != ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64)) { 1441 } else { 1443 });
        }
        1441 => {
            return Some(1451);
        }
        1442 => {
            return Some(1443);
        }
        1443 => {
            l.v525 = ((l.v523.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v525 as i64) <= ((l.v1055 as i64).wrapping_add(0_i64))) { 1444 } else { 1445 });
        }
        1444 => {
            let _ = sub_172658(&[((l.v1055 as i64).wrapping_add(0_i64)), (l.v525 as i64), 0_i64]);
            return Some(1445);
        }
        1445 => {
            l.v526 = (l.v523.wrapping_add(32_i64));
            return Some(if (((l.v526.wrapping_add(((432_i64.wrapping_mul(((l.v1055 as i64).wrapping_add(0_i64)))).wrapping_add(416_i64)))) == 1_i64) && (({ let _ = 0_i64; ((432_i64.wrapping_mul(((l.v1055 as i64).wrapping_add(0_i64)))).wrapping_add((l.v526.wrapping_add(364_i64)))) }) != 4294967295_i64)) { 1446 } else { 1450 });
        }
        1446 => {
            return Some(if (0_i64 <= 0_i64) { 1447 } else { 1449 });
        }
        1447 => {
            return Some(1448);
        }
        1448 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1449);
        }
        1449 => {
            l.v521 = ((l.v524.wrapping_add((4_i64.wrapping_mul(0_i64)))) as i32);
            l.v527 = (l.v523.wrapping_add(288_i64));
            l.v528 = (1_i64 as i8);
            l.v522 = (0_i64 as i32);
            return Some(1452);
        }
        1450 => {
            return Some(1451);
        }
        1451 => {
            l.v528 = (0_i64 as i8);
            l.v527 = (l.v1056 as i64);
            return Some(1452);
        }
        1452 => {
            l.v1056 = (l.v527 as u16);
            l.v1128 = ((l.v522 as i64) as i32);
            return Some(if (((l.v528 as i64) == 0_i64) || (((l.v522 as i64) != (l.v46 as i64)) || (((l.v521 as i64) != l.v17) || (l.v527 != ((((l.v17 as u64) >> 32) as u16) as i64))))) { 1453 } else { 1454 });
        }
        1453 => {
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), __PAIR64__(&[((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64), ((l.v1055 as i64).wrapping_add(0_i64))]));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v489 as i64));
            l.v529 = l.v17;
            let _ = sub_bc5da0(&[l.v523, (l.v1077 as i64), l.dest, l.v527, 0_i64, (l.v471 as i64)]);
            l.v17 = l.v529;
            return Some(1454);
        }
        1454 => {
            l.s2i = l.v17;
            l.v530 = ((l.v1013.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v530 as i64) <= (l.v46 as i64)) { 1455 } else { 1456 });
        }
        1455 => {
            let _ = sub_172658(&[(l.v46 as i64), (l.v530 as i64), 0_i64]);
            return Some(1456);
        }
        1456 => {
            let _ = (((l.v1076 as i64).wrapping_add(0_i64)), (l.v46 as i64));
            return Some(if ((l.v530 as i64) <= (l.v519 as i64)) { 1457 } else { 1458 });
        }
        1457 => {
            let _ = sub_172658(&[(l.v519 as i64), (l.v530 as i64), 0_i64]);
            return Some(1458);
        }
        1458 => {
            l.v531 = (l.v1013.wrapping_add(4_i64));
            l.v532 = ((l.v531.wrapping_add(((432_i64.wrapping_mul((l.v46 as i64))).wrapping_add(176_i64)))) as i128);
            l.v533 = (432_i64.wrapping_mul((l.v519 as i64)));
            let _ = ((l.v531.wrapping_add((l.v533.wrapping_add(336_i64)))), l.v1058);
            let _ = ((l.v531.wrapping_add((l.v533.wrapping_add(328_i64)))), l.v1057);
            let _ = ((l.v531.wrapping_add((l.v533.wrapping_add(412_i64)))), 1_i64);
            l.v534 = ((l.v1013.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v534 as i64) <= (l.v519 as i64)) { 1459 } else { 1460 });
        }
        1459 => {
            let _ = sub_172658(&[((l.v1055 as i64).wrapping_add(0_i64)), (l.v534 as i64), 0_i64]);
            return Some(1460);
        }
        1460 => {
            l.v1127 = ((l.v521 as i64) as i32);
            l.v535 = (l.v1013.wrapping_add(4_i64));
            l.v536 = (_mm_xor_pd(&[(l.v532 as i64), 0_i64]) as i128);
            let _ = ((l.v535.wrapping_add((l.v533.wrapping_add(176_i64)))), (l.v536 as i64));
            l.v537 = (l.v535.wrapping_add((l.v533.wrapping_add(404_i64))));
            let _ = (((l.v538 as i64).wrapping_add(1_i64)), ((l.v536 as i64).wrapping_add(1_i64)));
            let _ = ((l.v538 as i64), 1065353216_i64);
            let _ = (((l.v539 as i64).wrapping_add(1_i64)), ((l.v536 as i64).wrapping_add(1_i64)));
            let _ = ((l.v539 as i64), 2147483648_i64);
            l.v540 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v536 as i64), (l.v539 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v536 as i64), (l.v538 as i64), 36_i64])]) as i128);
            l.v541 = (_mm_mul_ps(&[(l.v540 as i64), (l.v536 as i64)]) as i128);
            let _ = (((l.v539 as i64).wrapping_add(0_i64)), _mm_unpackhi_pd(&[(l.v541 as i64), (l.v541 as i64)]));
            l.v542 = (_mm_shuffle_epi32(&[(l.v536 as i64), 0_i64]) as i128);
            l.v543 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v536 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v536 as i64), 212_i64]), 47_i64]), (l.v540 as i64)]) as i128);
            l.v544 = ((_mm_shuffle_epi32(&[(l.v532 as i64), 255_i64]).wrapping_mul(_mm_unpackhi_pd(&[(l.v540 as i64), (l.v540 as i64)]))) as f32);
            l.v545 = ((_mm_shuffle_ps(&[(l.v541 as i64), (l.v541 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v546 = ((l.v541 as i64) as i128);
            let _ = (((l.v546 as i64).wrapping_add(0_i64)), (((l.v541 as i64).wrapping_add(0_i64)).wrapping_add((l.v545 as i64))));
            l.v547 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v545 as i64).wrapping_add(((l.v539 as i64).wrapping_add(0_i64)))))) as f32);
            l.v548 = ((((1.0_f64).to_bits() as i64).wrapping_sub((((l.v539 as i64).wrapping_add(0_i64)).wrapping_add(((l.v541 as i64).wrapping_add(0_i64)))))) as f32);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v547 as i64));
            l.v549 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v540 as i64), (l.v540 as i64), 233_i64]), (l.v542 as i64)]) as i128);
            let _ = (((l.v541 as i64).wrapping_add(0_i64)), (((l.v549 as i64).wrapping_add(0_i64)).wrapping_add((l.v544 as i64))));
            l.v550 = ((l.v543 as i64) as i128);
            let _ = (((l.v550 as i64).wrapping_add(0_i64)), (l.v544 as i64));
            l.v551 = (_mm_shuffle_ps(&[(l.v549 as i64), (l.v543 as i64), 33_i64]) as i128);
            l.v552 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v551 as i64), (l.v543 as i64), 194_i64]), (l.v543 as i64)]) as f64);
            let _ = (((l.v543 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v543 as i64), _mm_shuffle_ps(&[(l.v551 as i64), _mm_movelh_ps(&[(l.v546 as i64), (l.v543 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v543 as i64), (l.v552 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v541 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v549 as i64), (l.v549 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v550 as i64), (l.v550 as i64), 225_i64])])]);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v548 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(4_i64)), (l.v543 as i64));
            l.srcf = (432_i64.wrapping_mul((l.v519 as i64)));
            let _ = sub_c14380(&[l.ptr, l.dest, l.v537]);
            let _ = (0_i64, l.srcf);
            let _ = ((l.v535.wrapping_add((l.srcf.wrapping_add(348_i64)))), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.v535.wrapping_add((l.srcf.wrapping_add(340_i64)))), ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)));
            let _ = ((l.v535.wrapping_add((l.srcf.wrapping_add(412_i64)))), 1_i64);
            let _ = (0_i64, (l.v1013.wrapping_add(5_i64)));
            return Some(if (0_i64 <= (l.v46 as i64)) { 1461 } else { 1462 });
        }
        1461 => {
            let _ = sub_172658(&[(l.v46 as i64), 0_i64, 0_i64]);
            return Some(1462);
        }
        1462 => {
            let _ = (0_i64, l.v1013);
            l.v554 = (((l.v1013.wrapping_add(4_i64)).wrapping_add(((432_i64.wrapping_mul((l.v46 as i64))).wrapping_add(320_i64)))) as i32);
            l.v17 = (l.v998 as i64);
            return Some(if ((l.v554 as i64) == 1_i64) { 1463 } else { 1526 });
        }
        1463 => {
            l.v555 = sub_c7d460(&[l.v1013, ((l.v1076 as i64).wrapping_add(0_i64)), l.s2i, l.v553, l.srcf, (l.v998 as i64)]);
            l.v556 = ((l.v481 as i64) as u32);
            return Some(1464);
        }
        1464 => {
            return Some(if ((l.v556 as i64) == -1_i64) { 1465 } else { 1467 });
        }
        1465 => {
            l.v554 = (1_i64 as i32);
            l.v4 = l.a2;
            l.v17 = (l.v998 as i64);
            let _ = (0_i64, l.v1013);
            return Some(1521);
        }
        1466 => {
            return Some(1467);
        }
        1467 => {
            l.v557 = ((l.v556 as i64) as u32);
            let _ = (0_i64, (l.v556 as i64));
            l.v558 = ((l.v555.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v558 as i64) <= (l.v556 as i64)) { 1468 } else { 1470 });
        }
        1468 => {
            return Some(1469);
        }
        1469 => {
            let _ = sub_172658(&[0_i64, (l.v558 as i64), 0_i64]);
            return Some(1470);
        }
        1470 => {
            let _ = (0_i64, (l.v555.wrapping_add(64_i64)));
            return Some(if (0_i64 <= (l.v556 as i64)) { 1471 } else { 1473 });
        }
        1471 => {
            return Some(1448);
        }
        1472 => {
            return Some(1473);
        }
        1473 => {
            l.v481 = ((l.v555.wrapping_add(56_i64)) as u64);
            l.v556 = (((l.v555.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v556 as i64))).wrapping_add(376_i64)))) as u32);
            l.v559 = (((l.v481 as i64).wrapping_add((4_i64.wrapping_mul(0_i64)))) as i32);
            l.v560 = ((l.v555.wrapping_add(288_i64)) as i16);
            return Some(if (((l.v557 as i64) == ((l.v1055 as i64).wrapping_add(0_i64))) && (((l.v559 as i64) == ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64)) && ((l.v560 as i64) == (l.v1031 as i64)))) { 1464 } else { 1474 });
        }
        1474 => {
            l.v561 = malloc(&[48_i64]);
            return Some(if (l.v561 != 0_i64) { 1475 } else { 1523 });
        }
        1475 => {
            let _ = (l.v561, (l.v557 as i64));
            let _ = ((l.v561.wrapping_add(1_i64)), (l.v559 as i64));
            let _ = ((l.v561.wrapping_add(4_i64)), (l.v560 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v561);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 1_i64);
            l.v562 = 1_i64;
            return Some(1476);
        }
        1476 => {
            return Some(if ((l.v556 as i64) != -1_i64) { 1477 } else { 1488 });
        }
        1477 => {
            l.v563 = ((l.v556 as i64) as u32);
            let _ = (0_i64, (l.v556 as i64));
            l.v558 = ((l.v555.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v558 as i64) <= (l.v556 as i64)) { 1478 } else { 1480 });
        }
        1478 => {
            return Some(1469);
        }
        1479 => {
            return Some(1480);
        }
        _ => None,
    }
}

// split-helper 38/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part37(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_178920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            let _ = (0_i64, (l.v555.wrapping_add(64_i64)));
            return Some(if (0_i64 <= (l.v556 as i64)) { 1481 } else { 1483 });
        }
        1481 => {
            return Some(1448);
        }
        1482 => {
            return Some(1483);
        }
        1483 => {
            let _ = (0_i64, (l.v555.wrapping_add(56_i64)));
            l.v556 = (((l.v555.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v556 as i64))).wrapping_add(376_i64)))) as u32);
            l.v564 = ((0_i64.wrapping_add((4_i64.wrapping_mul(0_i64)))) as i32);
            l.v565 = ((l.v555.wrapping_add(288_i64)) as i16);
            return Some(if (((l.v563 as i64) != ((l.v1055 as i64).wrapping_add(0_i64))) || (((l.v564 as i64) != ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64)) || ((l.v565 as i64) != (l.v1031 as i64)))) { 1484 } else { 1487 });
        }
        1484 => {
            return Some(if (l.v562 == ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64))) { 1485 } else { 1486 });
        }
        1485 => {
            l.s2m = l.v562;
            let _ = sub_18ae00(&[l.dest, l.v562, 1_i64, 4_i64, 12_i64]);
            l.v562 = l.s2m;
            l.v561 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(1486);
        }
        1486 => {
            l.v566 = (3_i64.wrapping_mul(l.v562));
            let _ = ((l.v561.wrapping_add(l.v566)), (l.v563 as i64));
            let _ = ((l.v561.wrapping_add((l.v566.wrapping_add(1_i64)))), (l.v564 as i64));
            let _ = ((((l.v561.wrapping_add((l.v566.wrapping_add(2_i64)))) as u16) as i64), (l.v565 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(1487);
        }
        1487 => {
            return Some(1476);
        }
        1488 => {
            l.v571 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = (((l.v1076 as i64).wrapping_add(0_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v481 = ((((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((12_i64.wrapping_mul(l.v562)))) as u64);
            let _ = (0_i64, l.v1013);
            l.s2f = ((l.v1013.wrapping_add(8_i64)) as u64);
            l.v554 = (1_i64 as i32);
            let _ = ((l.v1080.wrapping_add(0_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)));
            l.v4 = l.a2;
            l.v1032 = ((l.v481 as i64) as u64);
            return Some(1489);
        }
        1489 => {
            l.v572 = (l.v571 as u64);
            return Some(if (((l.s2f as i64) > (l.v572 as i64)) && (((0_i64.wrapping_add(56_i64)).wrapping_add((4_i64.wrapping_mul((l.v572 as i64))))) == (l.v571.wrapping_add(1_i64)))) { 1490 } else { 1517 });
        }
        1490 => {
            l.v573 = ((0_i64.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v573 as i64) <= (l.v572 as i64)) { 1491 } else { 1492 });
        }
        1491 => {
            let _ = sub_172658(&[l.v571, (l.v573 as i64), 0_i64]);
            return Some(1492);
        }
        1492 => {
            l.v574 = (0_i64.wrapping_add(32_i64));
            return Some(if ((l.v574.wrapping_add(((432_i64.wrapping_mul((l.v572 as i64))).wrapping_add(416_i64)))) == 1_i64) { 1493 } else { 1516 });
        }
        1493 => {
            l.v575 = malloc(&[4_i64]);
            return Some(if (l.v575 == 0_i64) { 1494 } else { 1496 });
        }
        1494 => {
            return Some(1534);
        }
        1495 => {
            return Some(1496);
        }
        1496 => {
            let _ = (l.v575, (l.v572 as i64));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v575);
            l.v576 = (1_i64 as u64);
            return Some(1497);
        }
        1497 => {
            l.v577 = (0_i64 as u64);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v576 as i64));
            l.v386 = ((l.v575.wrapping_add(((l.v577 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(if ((l.s2f as i64) <= (l.v386 as i64)) { 1498 } else { 1500 });
        }
        1498 => {
            return Some(776);
        }
        1499 => {
            return Some(1500);
        }
        1500 => {
            return Some(if ((l.v573 as i64) <= (l.v386 as i64)) { 1501 } else { 1502 });
        }
        1501 => {
            let _ = sub_172658(&[(l.v386 as i64), (l.v573 as i64), 0_i64]);
            return Some(1502);
        }
        1502 => {
            l.v578 = ((l.v574.wrapping_add(((432_i64.wrapping_mul((l.v386 as i64))).wrapping_add(372_i64)))) as u32);
            return Some(if ((l.v574.wrapping_add(((432_i64.wrapping_mul((l.v386 as i64))).wrapping_add(320_i64)))) != 1_i64) { 1503 } else { 1504 });
        }
        1503 => {
            l.v554 = ((l.v574.wrapping_add(((432_i64.wrapping_mul((l.v386 as i64))).wrapping_add(320_i64)))) as i32);
            return Some(1504);
        }
        1504 => {
            return Some(if ((l.v578 as i64) != -1_i64) { 1505 } else { 1512 });
        }
        1505 => {
            l.v579 = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            return Some(1506);
        }
        1506 => {
            return Some(if ((l.v576 as i64) == (l.v579 as i64)) { 1507 } else { 1508 });
        }
        1507 => {
            let _ = sub_178920(&[l.dest]);
            l.v575 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v579 = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            return Some(1508);
        }
        1508 => {
            let _ = ((l.v575.wrapping_add(0_i64)), (l.v578 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v576 as i64));
            return Some(if ((l.v573 as i64) <= (l.v578 as i64)) { 1509 } else { 1510 });
        }
        1509 => {
            let _ = sub_172658(&[(l.v578 as i64), (l.v573 as i64), 0_i64]);
            return Some(1510);
        }
        1510 => {
            l.v578 = ((l.v574.wrapping_add(((432_i64.wrapping_mul((l.v578 as i64))).wrapping_add(380_i64)))) as u32);
            return Some(if ((l.v578 as i64) != -1_i64) { 1506 } else { 1511 });
        }
        1511 => {
            return Some(1512);
        }
        1512 => {
            return Some(if ((l.v576 as i64) != 0_i64) { 1497 } else { 1513 });
        }
        1513 => {
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1514 } else { 1515 });
        }
        1514 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(1515);
        }
        1515 => {
            return Some(1516);
        }
        1516 => {
            l.v4 = l.a2;
            let _ = (0_i64, l.v1013);
            l.v481 = ((l.v1032 as i64) as u64);
            return Some(1517);
        }
        1517 => {
            l.v571 = (l.v571 as i64).wrapping_add(3_i64);
            return Some(if (l.v571 != (l.v481 as i64)) { 1489 } else { 1518 });
        }
        1518 => {
            return Some(if (((l.v1076 as i64).wrapping_add(0_i64)) != 0_i64) { 1519 } else { 1520 });
        }
        1519 => {
            l.v580 = (0_i64 as u64);
            let _ = free(&[(l.v1080.wrapping_add(0_i64))]);
            let _ = (0_i64, (l.v580 as i64));
            return Some(1520);
        }
        _ => None,
    }
}

// split-helper 39/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part38(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_178920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            l.v17 = (l.v998 as i64);
            return Some(1521);
        }
        1521 => {
            let _ = (0_i64, l.srcf);
            return Some(1527);
        }
        1522 => {
            return Some(1523);
        }
        1523 => {
            return Some(1524);
        }
        1524 => {
            let _ = sub_16c973(&[4_i64, 48_i64]);
            return Some(1525);
        }
        1525 => {
            let _ = sub_172658(&[(l.v602 as i64), (l.v603 as i64), 0_i64]);
            return Some(1526);
        }
        1526 => {
            return Some(1527);
        }
        1527 => {
            l.mm = (((l.v1055 as i64).wrapping_add(0_i64)) as u64);
            l.v5 = l.v1005;
            l.v46 = ((l.v17.wrapping_add(4616_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(64_i64)) > ((l.v1055 as i64).wrapping_add(0_i64))) { 1528 } else { 1552 });
        }
        1528 => {
            l.v481 = (((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64) as u64);
            return Some(if (((0_i64.wrapping_add(56_i64)).wrapping_add((4_i64.wrapping_mul(((l.v1055 as i64).wrapping_add(0_i64)))))) == ((((l.v1075 as i64).wrapping_add(0_i64)) as u32) as i64)) { 1529 } else { 1551 });
        }
        1529 => {
            l.v581 = ((0_i64.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v581 as i64) <= ((l.v1055 as i64).wrapping_add(0_i64))) { 1530 } else { 1531 });
        }
        1530 => {
            let _ = sub_172658(&[((l.v1055 as i64).wrapping_add(0_i64)), (l.v581 as i64), 0_i64]);
            return Some(1531);
        }
        1531 => {
            l.v582 = (0_i64.wrapping_add(32_i64));
            return Some(if ((l.v582.wrapping_add((0_i64.wrapping_add(416_i64)))) == 1_i64) { 1532 } else { 1550 });
        }
        1532 => {
            l.v583 = malloc(&[4_i64]);
            return Some(if (l.v583 == 0_i64) { 1533 } else { 1535 });
        }
        1533 => {
            return Some(1534);
        }
        1534 => {
            let _ = sub_16c986(&[4_i64, 4_i64]);
            return Some(1535);
        }
        1535 => {
            let _ = (l.v583, ((l.v1055 as i64).wrapping_add(0_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v583);
            l.v584 = (1_i64 as u64);
            l.v17 = (l.v998 as i64);
            return Some(1536);
        }
        1536 => {
            l.v585 = (0_i64 as u64);
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v584 as i64));
            let _ = (0_i64, (l.v583.wrapping_add(((l.v585 as i64).wrapping_sub(1_i64)))));
            return Some(if ((l.v581 as i64) <= 0_i64) { 1537 } else { 1538 });
        }
        1537 => {
            let _ = sub_172658(&[0_i64, (l.v581 as i64), 0_i64]);
            return Some(1538);
        }
        1538 => {
            l.mm = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            l.v481 = ((432_i64.wrapping_mul(0_i64)) as u64);
            let _ = ((l.v582.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(320_i64)))), (l.v554 as i64));
            l.nn = ((l.v582.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(372_i64)))) as u32);
            return Some(1539);
        }
        1539 => {
            return Some(if ((l.nn as i64) != -1_i64) { 1540 } else { 1546 });
        }
        1540 => {
            return Some(if ((l.v584 as i64) == (l.mm as i64)) { 1542 } else { 1543 });
        }
        1541 => {
            l.nn = ((l.v582.wrapping_add(((l.v481 as i64).wrapping_add(380_i64)))) as u32);
            return Some(1539);
        }
        1542 => {
            let _ = sub_178920(&[l.dest]);
            l.v17 = (l.v998 as i64);
            l.v583 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.mm = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            return Some(1543);
        }
        1543 => {
            let _ = ((l.v583.wrapping_add(0_i64)), (l.nn as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v584 as i64));
            let _ = (0_i64, (l.nn as i64));
            return Some(if ((l.v581 as i64) <= (l.nn as i64)) { 1544 } else { 1545 });
        }
        1544 => {
            let _ = sub_172658(&[(l.nn as i64), (l.v581 as i64), 0_i64]);
            return Some(1545);
        }
        1545 => {
            l.v481 = ((432_i64.wrapping_mul((l.nn as i64))) as u64);
            return Some(1539);
        }
        1546 => {
            return Some(if ((l.v584 as i64) != 0_i64) { 1536 } else { 1547 });
        }
        1547 => {
            l.v46 = ((l.v17.wrapping_add(4616_i64)) as u64);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1548 } else { 1549 });
        }
        1548 => {
            let _ = free(&[((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            l.v17 = (l.v998 as i64);
            return Some(1549);
        }
        1549 => {
            l.v5 = l.v1005;
            return Some(1550);
        }
        1550 => {
            return Some(1551);
        }
        1551 => {
            return Some(1552);
        }
        1552 => {
            return Some(1553);
        }
        1553 => {
            l.v478 = ((l.v1074 as i64).wrapping_add(0_i64));
            return Some(1555);
        }
        1554 => {
            l.v46 = ((l.v17.wrapping_add(4616_i64)) as u64);
            return Some(1555);
        }
        1555 => {
            return Some(1556);
        }
        1556 => {
            return Some(if ((l.v17.wrapping_add(4546_i64)) == 0_i64) { 1557 } else { 1559 });
        }
        1557 => {
            return Some(1073);
        }
        1558 => {
            return Some(1559);
        }
        1559 => {
            l.mm = ((l.v17.wrapping_add(493_i64)) as u64);
            l.v622 = ((l.v4.wrapping_add(6478_i64)) as i8);
            return Some(if ((l.mm as i64) < (l.v478.wrapping_sub(312_i64))) { 1560 } else { 1565 });
        }
        _ => None,
    }
}

// split-helper 40/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part39(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_71bcd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cc4360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            l.v623 = (l.v478.wrapping_sub(320_i64));
            l.mm = ((l.mm as i64).wrapping_mul(328_i64) as u64);
            return Some(if (((l.v623.wrapping_add(((l.mm as i64).wrapping_add(120_i64)))) & 1_i64) != 0_i64) { 1561 } else { 1564 });
        }
        1561 => {
            l.v624 = (((l.mm as i64).wrapping_add((l.v623.wrapping_add(124_i64)))) as u64);
            l.v625 = sub_cc4360(&[l.v4, 0_i64, (l.v481 as i64), (l.mm as i64), 0_i64, (l.v471 as i64), (l.v474 as i64), (l.v475 as i64)]);
            let _ = (0_i64, (l.v625.wrapping_add(40_i64)));
            return Some(if (0_i64 <= (l.v624 as i64)) { 1562 } else { 1563 });
        }
        1562 => {
            let _ = sub_172658(&[(l.v624 as i64), 0_i64, 0_i64]);
            return Some(1563);
        }
        1563 => {
            l.mm = ((432_i64.wrapping_mul((l.v624 as i64))) as u64);
            let _ = (((l.v625.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v624 as i64))).wrapping_add(405_i64)))), (l.v622 as i64));
            l.v17 = (l.v998 as i64);
            return Some(1564);
        }
        1564 => {
            return Some(1565);
        }
        1565 => {
            l.v626 = (l.v478.wrapping_sub(336_i64));
            return Some(if (l.v626 != 0_i64) { 1566 } else { 1603 });
        }
        1566 => {
            let _ = (0_i64, (l.v4.wrapping_add(11380_i64)));
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 1567 } else { 1568 });
        }
        1567 => {
            let _ = (0_i64, 0_i64);
            return Some(1568);
        }
        1568 => {
            let _ = (0_i64, (l.v4.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1569 } else { 1571 });
        }
        1569 => {
            return Some(1064);
        }
        1570 => {
            return Some(1571);
        }
        1571 => {
            l.mm = ((l.v4.wrapping_add(11256_i64)) as u64);
            return Some(if (((l.mm as i64).wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1572 } else { 1574 });
        }
        1572 => {
            return Some(592);
        }
        1573 => {
            return Some(1574);
        }
        1574 => {
            l.v627 = l.v478;
            l.v628 = (l.v478.wrapping_sub(344_i64));
            l.v629 = (((296_i64.wrapping_mul(0_i64)).wrapping_add((l.mm as i64))) as u64);
            let _ = (0_i64, l.v628);
            let _ = (0_i64, ((l.v629 as i64).wrapping_add(40_i64)));
            l.v568 = (l.v17.wrapping_add(4528_i64));
            return Some(if (0_i64 <= 0_i64) { 1575 } else { 1576 });
        }
        1575 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1576);
        }
        1576 => {
            l.mm = (((l.v629 as i64).wrapping_add(32_i64)) as u64);
            l.v481 = ((432_i64.wrapping_mul(0_i64)) as u64);
            let _ = (((l.mm as i64).wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(405_i64)))), (l.v622 as i64));
            return Some(if ((l.v626 == 1_i64) || (({ l.v630 = (l.v627.wrapping_sub(280_i64)); (l.v630 as i64) }) == -2_i64)) { 1577 } else { 1579 });
        }
        1577 => {
            l.v5 = l.v1005;
            return Some(1602);
        }
        1578 => {
            return Some(1579);
        }
        1579 => {
            return Some(if ((l.v622 as i64) != 0_i64) { 1580 } else { 1590 });
        }
        1580 => {
            return Some(if (l.v630 != -1_i64) { 1581 } else { 1589 });
        }
        1581 => {
            l.v631 = (l.v627.wrapping_sub(264_i64));
            l.v5 = l.v1005;
            return Some(if (l.v631 != 0_i64) { 1582 } else { 1586 });
        }
        1582 => {
            l.v632 = (l.v627.wrapping_sub(272_i64));
            l.v633 = sub_308640(&[(8_i64.wrapping_mul(l.v631)), 4_i64]);
            return Some(if (l.v633 == 0_i64) { 1583 } else { 1585 });
        }
        1583 => {
            let _ = sub_16c973(&[4_i64, (8_i64.wrapping_mul(l.v631))]);
            let _ = sub_71bcd0(&[l.v996]);
            return None;
        }
        1584 => {
            return Some(1585);
        }
        1585 => {
            l.s2j = l.v633;
            let _ = memcpy(&[l.v633, l.v632, (8_i64.wrapping_mul(l.v631))]);
            l.v634 = l.a2;
            l.v46 = (((l.v998 as i64).wrapping_add(4616_i64)) as u64);
            l.v568 = ((l.v998 as i64).wrapping_add(4528_i64));
            return Some(1587);
        }
        1586 => {
            l.s2j = 0_i64;
            l.v631 = 0_i64;
            l.v634 = l.a2;
            return Some(1587);
        }
        1587 => {
            return Some(1592);
        }
        1588 => {
            return Some(1589);
        }
        1589 => {
            l.s2j = (l.v627.wrapping_sub(272_i64));
            l.v631 = -1_i64;
            l.v634 = l.a2;
            return Some(1591);
        }
        1590 => {
            l.v636 = (sub_bb7110(&[l.v4, 0_i64, (l.v481 as i64), (l.mm as i64), 0_i64, (l.v471 as i64)]) as u32);
            l.v481 = (((l.v636 as i64) | (l.v637.wrapping_shl((32_i64 as u32)))) as u64);
            l.s2j = (l.v481 as i64);
            l.v634 = l.v4;
            l.v631 = -1_i64;
            return Some(1591);
        }
        1591 => {
            l.v5 = l.v1005;
            return Some(1592);
        }
        1592 => {
            l.v736 = sub_cc4360(&[l.v634, 0_i64, (l.v481 as i64), (l.mm as i64), 0_i64, (l.v471 as i64), (l.v474 as i64), (l.v475 as i64)]);
            let _ = (0_i64, (l.v628.wrapping_add(9_i64)));
            let _ = (0_i64, (l.v736.wrapping_add(40_i64)));
            return Some(if (0_i64 <= 0_i64) { 1593 } else { 1594 });
        }
        1593 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1594);
        }
        1594 => {
            l.v737 = (l.v736.wrapping_add(32_i64));
            return Some(if ((l.v737.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(208_i64)))) == 1_i64) { 1595 } else { 1598 });
        }
        1595 => {
            l.v738 = ((432_i64.wrapping_mul(0_i64)).wrapping_add(l.v737));
            return Some(if ((l.v738.wrapping_add(224_i64)) > 0_i64) { 1596 } else { 1597 });
        }
        1596 => {
            let _ = free(&[(l.v738.wrapping_add(232_i64))]);
            return Some(1597);
        }
        1597 => {
            let _ = ((l.v738.wrapping_add(224_i64)), l.v631);
            let _ = ((l.v738.wrapping_add(232_i64)), l.s2j);
            let _ = ((l.v738.wrapping_add(240_i64)), l.v631);
            return Some(1601);
        }
        1598 => {
            let _ = (0_i64, l.s2j);
            return Some(if ((l.v631.wrapping_sub(1_i64)) <= -3_i64) { 1599 } else { 1600 });
        }
        1599 => {
            let _ = free(&[l.s2j]);
            return Some(1600);
        }
        _ => None,
    }
}

// split-helper 41/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part40(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18cd60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_24fc00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_68bf40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c29a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cc4360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            return Some(1601);
        }
        1601 => {
            l.v4 = l.a2;
            l.v17 = (l.v998 as i64);
            return Some(1602);
        }
        1602 => {
            l.v478 = l.v627;
            return Some(1604);
        }
        1603 => {
            l.v5 = l.v1005;
            l.v568 = (l.v17.wrapping_add(4528_i64));
            return Some(1604);
        }
        1604 => {
            return Some(1605);
        }
        1605 => {
            return Some(if ((l.v17.wrapping_add(10_i64)) != 0_i64) { 1606 } else { 1612 });
        }
        1606 => {
            l.v739 = ((l.v17.wrapping_add(493_i64)) as u64);
            return Some(if (((l.v739 as i64) < (l.v478.wrapping_sub(312_i64))) && (({ let _ = ({ l.v740 = (l.v478.wrapping_sub(320_i64)); (l.v740 as i64) }); ({ let _ = ({ l.v741 = (328_i64.wrapping_mul((l.v739 as i64))); (l.v741 as i64) }); ((l.v740.wrapping_add((l.v741.wrapping_add(16_i64)))) != 0_i64) }) }) && ((({ l.v742 = (l.v740.wrapping_add((l.v741.wrapping_add(8_i64)))); (l.v742 as i64) }) != 0_i64) && (({ let _ = ({ l.v743 = l.v742; (l.v743 as i64) }); (l.v742 < (l.v4.wrapping_add(9312_i64))) }) && ({ let _ = ({ l.v744 = (l.v4.wrapping_add(9304_i64)); (l.v744 as i64) }); ({ let _ = ({ l.v745 = (144_i64.wrapping_mul(l.v743)); (l.v745 as i64) }); (((l.v744.wrapping_add((l.v745.wrapping_add(16_i64)))) & 1_i64) != 0_i64) }) }))))) { 1607 } else { 1608 });
        }
        1607 => {
            l.v746 = (l.v745.wrapping_add(l.v744));
            l.v747 = ((l.v746.wrapping_add(20_i64)) as u32);
            l.v748 = ((l.v746.wrapping_add(24_i64)) as u32);
            l.v749 = sub_cc4360(&[l.v4, 0_i64, (l.v481 as i64), l.v745, 0_i64, (l.v471 as i64), (l.v474 as i64), (l.v475 as i64)]);
            l.v750 = (l.v748 as i64);
            l.v5 = l.v1005;
            let _ = sub_c29a20(&[l.dest, l.v749, (l.v747 as i64), l.v750]);
            l.v751 = ((l.v1115 as i64) as i128);
            l.v752 = (_mm_unpackhi_pd(&[(l.v1115 as i64), (l.v1115 as i64)]) as f32);
            return Some(1609);
        }
        1608 => {
            l.v753 = ((l.v17.wrapping_add(447_i64)) as i128);
            let _ = (((l.v753 as i64).wrapping_add(0_i64)), ((((l.v753 as i64).wrapping_add(0_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add((l.v17.wrapping_add(435_i64)))));
            l.v751 = (_mm_cvtpd_ps(&[_mm_unpacklo_pd(&[(l.v17.wrapping_add(434_i64)), (l.v753 as i64)])]) as i128);
            l.v752 = ((l.v17.wrapping_add(436_i64)) as f32);
            return Some(1609);
        }
        1609 => {
            l.v754 = l.v568;
            l.v755 = ((l.v5.wrapping_add(72_i64)).wrapping_add(0_i64));
            return Some(if (l.v755 == ((l.v5.wrapping_add(71_i64)).wrapping_add(0_i64))) { 1610 } else { 1611 });
        }
        1610 => {
            l.v999 = ((l.v751 as i64) as i128);
            l.s2n = ((l.v752 as i64) as f32);
            let _ = sub_18cd60(&[(l.v5.wrapping_add(71_i64))]);
            l.v752 = ((l.s2n as i64) as f32);
            l.v751 = ((l.v999 as i64) as i128);
            return Some(1611);
        }
        1611 => {
            l.v756 = ((l.v5.wrapping_add(71_i64)).wrapping_add(1_i64));
            l.mm = ((3_i64.wrapping_mul(l.v755)) as u64);
            let _ = ((l.v756.wrapping_add((8_i64.wrapping_mul((l.mm as i64))))), l.v754);
            let _ = _mm_storel_ps(&[(l.v756.wrapping_add(((24_i64.wrapping_mul(l.v755)).wrapping_add(8_i64)))), (l.v751 as i64)]);
            let _ = ((l.v756.wrapping_add(((8_i64.wrapping_mul((l.mm as i64))).wrapping_add(16_i64)))), (l.v752 as i64));
            let _ = (((l.v5.wrapping_add(72_i64)).wrapping_add(0_i64)), (l.v755.wrapping_add(1_i64)));
            return Some(1612);
        }
        1612 => {
            return Some(if ((l.v46 as i64) != (l.v1073 as i64)) { 68 } else { 1613 });
        }
        1613 => {
            return Some(1614);
        }
        1614 => {
            return Some(if (((l.v5.wrapping_add(73_i64)).wrapping_add(0_i64)) == 0_i64) { 1615 } else { 1620 });
        }
        1615 => {
            l.v787 = ((l.v1078 as i64) as u64);
            return Some(if (((l.v1078 as i64).wrapping_add(4224_i64)) == 0_i64) { 1616 } else { 1618 });
        }
        1616 => {
            return Some(1772);
        }
        1617 => {
            return Some(1618);
        }
        1618 => {
            return Some(1740);
        }
        1619 => {
            return Some(1620);
        }
        1620 => {
            return Some(if (((l.v1078 as i64).wrapping_add(4224_i64)) != 1_i64) { 1621 } else { 1623 });
        }
        1621 => {
            return Some(1772);
        }
        1622 => {
            return Some(1623);
        }
        1623 => {
            l.v767 = (((l.v1078 as i64).wrapping_add(4208_i64)).wrapping_sub(4616_i64));
            l.v768 = (4616_i64.wrapping_mul(((l.v1078 as i64).wrapping_add(4216_i64))));
            return Some(1624);
        }
        1624 => {
            return Some(if (l.v768 == 0_i64) { 1625 } else { 1627 });
        }
        1625 => {
            return Some(1739);
        }
        1626 => {
            return Some(1627);
        }
        1627 => {
            l.v769 = (l.v767.wrapping_add(4616_i64));
            l.v768 = (l.v768 as i64).wrapping_sub(4616_i64);
            l.v277 = ((if ((l.v767.wrapping_add(9144_i64)) == ((l.v1078 as i64).wrapping_add(4228_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v767 = (l.v767 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v277 as i64) != 0_i64)) { 1624 } else { 1628 });
        }
        1628 => {
            return Some(if ((l.v769.wrapping_add(4550_i64)) == 1_i64) { 1629 } else { 1738 });
        }
        1629 => {
            l.v770 = ((l.v1101 as i64) as u64);
            return Some(if ((l.v1101 as i64) == l.v1099) { 1630 } else { 1631 });
        }
        1630 => {
            let _ = sub_24fc00(&[l.v1099]);
            return Some(1631);
        }
        1631 => {
            let _ = ((l.v1100.wrapping_add((l.v770 as i64))), -2147418112_i64);
            l.v1101 = (((l.v770 as i64).wrapping_add(1_i64)) as u64);
            l.v771 = sub_68bf40(&[l.v769, 0_i64, 0_i64, (if (((l.v5.wrapping_add(89_i64)).wrapping_add(0_i64)) != 0_i64) { 1_i64 } else { 0_i64 })]);
            l.v773 = l.v771;
            return Some(if (((l.v5.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 1632 } else { 1634 });
        }
        1632 => {
            return Some(1656);
        }
        1633 => {
            return Some(1634);
        }
        1634 => {
            l.v1073 = (l.v771 as u64);
            l.v774 = ((l.v5.wrapping_add(82_i64)).wrapping_add(0_i64));
            l.v775 = ((l.v5.wrapping_add(82_i64)).wrapping_add(1_i64));
            l.v776 = (sub_109d660(&[l.v774, l.v775, 2147549184_i64, l.v772]) as u64);
            l.v777 = ((l.v5.wrapping_add(80_i64)).wrapping_add(0_i64));
            let _ = (0_i64, ((l.v5.wrapping_add(80_i64)).wrapping_add(1_i64)));
            l.v779 = (_mm_cvtsi32_si128(&[((l.v776 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v780 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v779 as i64), (l.v779 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i1 = 0_i64;
            return Some(1635);
        }
        1635 => {
            return Some(if true { 1636 } else { 1645 });
        }
        1636 => {
            l.v782 = ((0_i64 & (l.v776 as i64)) as u64);
            l.v783 = (_mm_loadu_si128(&[(l.v777.wrapping_add((l.v782 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v783 as i64), (l.v780 as i64)])]));
            l.v785 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 1638 } else { 1640 });
        }
        1637 => {
            l.i1 = (l.i1 as i64).wrapping_add(16_i64);
            return Some(1635);
        }
        1638 => {
            return Some(1645);
        }
        1639 => {
            return Some(1640);
        }
        _ => None,
    }
}

// split-helper 42/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1640..1680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part41(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_685370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_685ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_68c570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7111f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_713190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_71bcd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1640 => {
            return Some(1641);
        }
        1641 => {
            l.v773 = (l.v1073 as i64);
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v783 as i64), -1_i64])]) != 0_i64) { 1642 } else { 1644 });
        }
        1642 => {
            return Some(1656);
        }
        1643 => {
            return Some(1644);
        }
        1644 => {
            l.v776 = ((l.i1.wrapping_add(((l.v782 as i64).wrapping_add(16_i64)))) as u64);
            let _ = (0_i64, l.v785);
            return Some(1635);
        }
        1645 => {
            l.v1000 = 0_i64;
            return Some(1646);
        }
        1646 => {
            return Some(if true { 1647 } else { 1654 });
        }
        1647 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v786 = (-536_i64.wrapping_mul((l.v785 & ((l.v782 as i64).wrapping_add(0_i64)))));
            l.v773 = (l.v1073 as i64);
            return Some(if ((l.v777.wrapping_add((l.v786.wrapping_sub(536_i64)))) == -2147418112_i64) { 1648 } else { 1650 });
        }
        1648 => {
            return Some(1654);
        }
        1649 => {
            return Some(1650);
        }
        1650 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v785 = l.v1000;
            return Some(if (0_i64 == 0_i64) { 1651 } else { 1653 });
        }
        1651 => {
            return Some(1641);
        }
        1652 => {
            return Some(1653);
        }
        1653 => {
            return Some(1646);
        }
        1654 => {
            return Some(if ((l.v777.wrapping_add((l.v786.wrapping_sub(56_i64)))) != (l.v1073 as i64)) { 1655 } else { 1662 });
        }
        1655 => {
            return Some(1656);
        }
        1656 => {
            l.v788 = ((l.v1147 as i64) as i32);
            let _ = sub_713190(&[l.ptr, l.v5, l.v769, (l.v1147 as i64), (l.v1051 as i64)]);
            let _ = sub_7111f0(&[l.v5, l.a2, 2147549184_i64, l.v789]);
            let _ = sub_68c570(&[l.v1175, l.a2, l.v769, (l.v788 as i64), (((l.v1060 as i64) as u8) as i64), l.ptr, 0_i64, l.v773]);
            let _ = ((l.v1175.wrapping_add(521_i64)), 0_i64);
            let _ = sub_71bcd0(&[l.dest]);
            return Some(if (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)) != 2_i64) { 1657 } else { 1658 });
        }
        1657 => {
            let _ = sub_685370(&[l.dest]);
            return Some(1658);
        }
        1658 => {
            let _ = sub_685ab0(&[l.ptr]);
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) == 0_i64) { 1659 } else { 1661 });
        }
        1659 => {
            return Some(1737);
        }
        1660 => {
            return Some(1661);
        }
        1661 => {
            l.v774 = ((l.v1005.wrapping_add(82_i64)).wrapping_add(0_i64));
            l.v775 = ((l.v1005.wrapping_add(82_i64)).wrapping_add(1_i64));
            l.v777 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v1000 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(1_i64));
            return Some(1662);
        }
        1662 => {
            l.v790 = ((l.v769.wrapping_add(4528_i64)) as u32);
            l.v791 = (sub_109d660(&[l.v774, l.v775, (l.v790 as i64), l.i1]) as u64);
            l.v793 = (_mm_cvtsi32_si128(&[((l.v791 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v794 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v793 as i64), (l.v793 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v795 = 0_i64;
            l.v796 = l.v775;
            l.v797 = l.v1000;
            return Some(1663);
        }
        1663 => {
            return Some(if true { 1664 } else { 1672 });
        }
        1664 => {
            l.v798 = ((l.v1000 & (l.v791 as i64)) as u64);
            l.v799 = (_mm_loadu_si128(&[(l.v777.wrapping_add((l.v798 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v799 as i64), (l.v794 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1665 } else { 1667 });
        }
        1665 => {
            return Some(1672);
        }
        1666 => {
            return Some(1667);
        }
        1667 => {
            return Some(1668);
        }
        1668 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v799 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 1669 } else { 1671 });
        }
        1669 => {
            l.v5 = l.v1005;
            return Some(1683);
        }
        1670 => {
            return Some(1671);
        }
        1671 => {
            l.v791 = ((l.v795.wrapping_add(((l.v798 as i64).wrapping_add(16_i64)))) as u64);
            l.v795 = (l.v795 as i64).wrapping_add(16_i64);
            return Some(1663);
        }
        1672 => {
            return Some(1673);
        }
        1673 => {
            return Some(if true { 1674 } else { 1681 });
        }
        1674 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v800 = (-536_i64.wrapping_mul((l.v1000 & ((l.v798 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v790 as i64) == (l.v777.wrapping_add((l.v800.wrapping_sub(536_i64))))) { 1675 } else { 1677 });
        }
        1675 => {
            return Some(1681);
        }
        1676 => {
            return Some(1677);
        }
        1677 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1678 } else { 1680 });
        }
        1678 => {
            return Some(1668);
        }
        1679 => {
            return Some(1680);
        }
        _ => None,
    }
}

// split-helper 43/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1680..1720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part42(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_685c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1680 => {
            return Some(1673);
        }
        1681 => {
            l.v801 = (l.v777.wrapping_add(l.v800));
            l.v5 = l.v1005;
            return Some(if (((l.v801.wrapping_sub(200_i64)) & 1_i64) == 0_i64) { 1682 } else { 1723 });
        }
        1682 => {
            return Some(1683);
        }
        1683 => {
            l.v806 = (sub_109d660(&[l.v774, l.v796, 2147549184_i64, l.v795]) as u64);
            l.v808 = (_mm_cvtsi32_si128(&[((l.v806 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v809 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v808 as i64), (l.v808 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i2 = 0_i64;
            return Some(1684);
        }
        1684 => {
            return Some(if true { 1685 } else { 1694 });
        }
        1685 => {
            l.v811 = ((l.v797 & (l.v806 as i64)) as u64);
            l.v812 = (_mm_loadu_si128(&[(l.v777.wrapping_add((l.v811 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v812 as i64), (l.v809 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1687 } else { 1689 });
        }
        1686 => {
            l.i2 = (l.i2 as i64).wrapping_add(16_i64);
            return Some(1684);
        }
        1687 => {
            return Some(1694);
        }
        1688 => {
            return Some(1689);
        }
        1689 => {
            return Some(1690);
        }
        1690 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v812 as i64), -1_i64])]) != 0_i64) { 1691 } else { 1693 });
        }
        1691 => {
            return Some(1737);
        }
        1692 => {
            return Some(1693);
        }
        1693 => {
            l.v806 = ((l.i2.wrapping_add(((l.v811 as i64).wrapping_add(16_i64)))) as u64);
            return Some(1684);
        }
        1694 => {
            return Some(1695);
        }
        1695 => {
            return Some(if true { 1696 } else { 1703 });
        }
        1696 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v814 = (-536_i64.wrapping_mul((l.v797 & ((l.v811 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v777.wrapping_add((l.v814.wrapping_sub(536_i64)))) == -2147418112_i64) { 1697 } else { 1699 });
        }
        1697 => {
            return Some(1703);
        }
        1698 => {
            return Some(1699);
        }
        1699 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1700 } else { 1702 });
        }
        1700 => {
            return Some(1690);
        }
        1701 => {
            return Some(1702);
        }
        1702 => {
            return Some(1695);
        }
        1703 => {
            l.v815 = (l.v814.wrapping_add(l.v777));
            l.v816 = ((l.v769.wrapping_add(3488_i64)) as f32);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(4_i64)), (l.v769.wrapping_add(3472_i64)));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(3_i64)), (l.v816 as i64));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            l.v4 = l.a2;
            let _ = sub_685c00(&[l.a2, (l.v815.wrapping_sub(528_i64)), l.v769, (l.v1148 as i64), l.dest]);
            l.v817 = (l.v815.wrapping_sub(312_i64));
            return Some(if (l.v817 != 0_i64) { 1704 } else { 1721 });
        }
        1704 => {
            l.v818 = (l.v815.wrapping_sub(320_i64));
            l.mm = ((328_i64.wrapping_mul(l.v817)) as u64);
            let _ = (0_i64, 0_i64);
            l.v17 = 0_i64;
            return Some(1705);
        }
        1705 => {
            return Some(if true { 1706 } else { 1720 });
        }
        1706 => {
            let _ = (0_i64, (l.a2.wrapping_add(11380_i64)));
            return Some(if ((l.a2.wrapping_add(11376_i64)) == 0_i64) { 1707 } else { 1708 });
        }
        1707 => {
            let _ = (0_i64, 0_i64);
            return Some(1708);
        }
        1708 => {
            let _ = (0_i64, (l.a2.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1709 } else { 1711 });
        }
        1709 => {
            return Some(1064);
        }
        1710 => {
            return Some(1711);
        }
        1711 => {
            l.v819 = (l.a2.wrapping_add(11256_i64));
            return Some(if ((l.v819.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1712 } else { 1714 });
        }
        1712 => {
            return Some(592);
        }
        1713 => {
            return Some(1714);
        }
        1714 => {
            l.v820 = ((296_i64.wrapping_mul(0_i64)).wrapping_add(l.v819));
            l.v821 = ((l.v818.wrapping_add((0_i64.wrapping_add(312_i64)))) as u64);
            l.v822 = ((l.v820.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v822 as i64) <= (l.v821 as i64)) { 1715 } else { 1716 });
        }
        1715 => {
            let _ = sub_172658(&[(l.v821 as i64), (l.v822 as i64), 0_i64]);
            return Some(1716);
        }
        1716 => {
            l.v823 = (432_i64.wrapping_mul((l.v821 as i64)));
            let _ = (0_i64, (l.v820.wrapping_add(32_i64)));
            let _ = ((0_i64.wrapping_add((l.v823.wrapping_add(405_i64)))), (if (0_i64 == (l.v769.wrapping_add(3944_i64))) { 1_i64 } else { 0_i64 }));
            let _ = (0_i64, 328_i64);
            return Some(if ((l.mm as i64) == 0_i64) { 1717 } else { 1719 });
        }
        1717 => {
            return Some(1739);
        }
        1718 => {
            return Some(1719);
        }
        1719 => {
            return Some(1705);
        }
        _ => None,
    }
}

// split-helper 44/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1720..1760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part43(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1720 => {
            return Some(1721);
        }
        1721 => {
            return Some(1739);
        }
        1722 => {
            return Some(1723);
        }
        1723 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((l.a2.wrapping_add(11376_i64)) != 0_i64) { 1724 } else { 1725 });
        }
        1724 => {
            let _ = (0_i64, (l.a2.wrapping_add(11380_i64)));
            return Some(1725);
        }
        1725 => {
            let _ = (0_i64, (l.a2.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1726 } else { 1728 });
        }
        1726 => {
            return Some(1064);
        }
        1727 => {
            return Some(1728);
        }
        1728 => {
            l.v802 = (l.a2.wrapping_add(11256_i64));
            l.mm = ((296_i64.wrapping_mul(0_i64)) as u64);
            return Some(if ((l.v802.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1729 } else { 1731 });
        }
        1729 => {
            return Some(592);
        }
        1730 => {
            return Some(1731);
        }
        1731 => {
            l.v803 = ((l.v801.wrapping_sub(196_i64)) as u64);
            l.v804 = ((l.mm as i64).wrapping_add(l.v802));
            l.v805 = ((l.v804.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v805 as i64) <= (l.v803 as i64)) { 1732 } else { 1733 });
        }
        1732 => {
            let _ = sub_172658(&[(l.v803 as i64), (l.v805 as i64), 0_i64]);
            return Some(1733);
        }
        1733 => {
            l.v795 = (432_i64.wrapping_mul((l.v803 as i64)));
            let _ = (((l.v804.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul((l.v803 as i64))).wrapping_add(405_i64)))), 0_i64);
            return Some(if (((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64)) != 0_i64) { 1734 } else { 1736 });
        }
        1734 => {
            l.v774 = ((l.v1005.wrapping_add(82_i64)).wrapping_add(0_i64));
            l.v796 = ((l.v1005.wrapping_add(82_i64)).wrapping_add(1_i64));
            l.v777 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v797 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(1_i64));
            return Some(1683);
        }
        1735 => {
            return Some(1736);
        }
        1736 => {
            return Some(1737);
        }
        1737 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1738);
        }
        1738 => {
            return Some(1739);
        }
        1739 => {
            l.v787 = ((l.v1078 as i64) as u64);
            return Some(1740);
        }
        1740 => {
            l.v824 = (((l.v787 as i64).wrapping_add(4228_i64)) as i32);
            l.v825 = (((l.v787 as i64).wrapping_add(4208_i64)).wrapping_sub(4616_i64));
            l.v826 = (4616_i64.wrapping_mul(((l.v787 as i64).wrapping_add(4216_i64))));
            return Some(1741);
        }
        1741 => {
            return Some(if (l.v826 == 0_i64) { 1742 } else { 1744 });
        }
        1742 => {
            return Some(1772);
        }
        1743 => {
            return Some(1744);
        }
        1744 => {
            l.v827 = (l.v825.wrapping_add(4616_i64));
            l.v826 = (l.v826 as i64).wrapping_sub(4616_i64);
            l.v277 = ((if ((l.v825.wrapping_add(9144_i64)) == (l.v824 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v825 = (l.v825 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v277 as i64) != 0_i64)) { 1741 } else { 1745 });
        }
        1745 => {
            return Some(if (((l.v827.wrapping_add(4550_i64)) == 1_i64) && (((l.v5.wrapping_add(73_i64)).wrapping_add(8_i64)) != 0_i64)) { 1746 } else { 1771 });
        }
        1746 => {
            let _ = (((l.v18 as i64).wrapping_add(0_i64)), (l.v827.wrapping_add(3472_i64)));
            l.v835 = (0_i64 as i128);
            let _ = (((l.v835 as i64).wrapping_add(0_i64)), (l.v827.wrapping_add(3480_i64)));
            let _ = (((l.v835 as i64).wrapping_add(0_i64)), (((l.v835 as i64).wrapping_add(0_i64)).wrapping_add(((6.0_f64).to_bits() as i64))));
            l.v828 = ((l.v827.wrapping_add(3488_i64)) as f32);
            l.v829 = (((l.v5.wrapping_add(73_i64)).wrapping_add(3_i64)) as f32);
            l.v830 = ((((l.v829 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v18 as i64).wrapping_add(0_i64)))) as f32);
            l.v831 = (((((0.24740396_f64).to_bits() as i64).wrapping_mul((l.v829 as i64))).wrapping_add(((l.v835 as i64).wrapping_add(0_i64)))) as f32);
            l.v832 = ((((l.v829 as i64).wrapping_mul(((-0.96891242_f64).to_bits() as i64))).wrapping_add((l.v828 as i64))) as f32);
            let _ = (((l.v18 as i64).wrapping_add(0_i64)), (((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((l.v830 as i64))));
            let _ = (((l.v835 as i64).wrapping_add(0_i64)), (((l.v835 as i64).wrapping_add(0_i64)).wrapping_sub((l.v831 as i64))));
            l.v833 = (((l.v828 as i64).wrapping_sub((l.v832 as i64))) as f32);
            l.v834 = (fsqrt(&[(((l.v833 as i64).wrapping_mul((l.v833 as i64))).wrapping_add(((((l.v835 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v835 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v18 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v18 as i64).wrapping_add(0_i64))))))))]) as f32);
            l.v836 = (1065353216_i64 as i128);
            let _ = (((l.v18 as i64).wrapping_add(0_i64)), (((l.v18 as i64).wrapping_add(0_i64)).wrapping_mul(({ let _d = (l.v834 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }))));
            let _ = (((l.v835 as i64).wrapping_add(0_i64)), (((l.v835 as i64).wrapping_add(0_i64)).wrapping_mul(({ let _d = (l.v834 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }))));
            let _ = (((l.v836 as i64).wrapping_add(0_i64)), (({ let _d = (l.v834 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }).wrapping_mul((l.v833 as i64))));
            l.v839 = ((l.v835 as i64) as i128);
            l.v840 = ((l.v836 as i64) as i128);
            let _ = (((l.v840 as i64).wrapping_add(0_i64)), ((((l.v836 as i64).wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub((((l.v18 as i64).wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64))))));
            l.v837 = ((((l.v18 as i64).wrapping_add(0_i64)).wrapping_sub((((l.v835 as i64).wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64))))) as f32);
            let _ = (((l.v839 as i64).wrapping_add(0_i64)), ((((l.v835 as i64).wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub(((l.v836 as i64).wrapping_add(0_i64)))));
            l.v838 = (fsqrt(&[(((l.v837 as i64).wrapping_mul((l.v837 as i64))).wrapping_add(((((l.v840 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v840 as i64).wrapping_add(0_i64)))).wrapping_add((((l.v839 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v839 as i64).wrapping_add(0_i64))))))))]) as f32);
            l.v841 = (1065353216_i64 as i128);
            let _ = (((l.v839 as i64).wrapping_add(0_i64)), (((l.v839 as i64).wrapping_add(0_i64)).wrapping_mul(({ let _d = (l.v838 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }))));
            let _ = (((l.v840 as i64).wrapping_add(0_i64)), (((l.v840 as i64).wrapping_add(0_i64)).wrapping_mul(({ let _d = (l.v838 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }))));
            let _ = (((l.v841 as i64).wrapping_add(0_i64)), (({ let _d = (l.v838 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }).wrapping_mul((l.v837 as i64))));
            l.v842 = ((l.v836 as i64) as i128);
            let _ = (((l.v842 as i64).wrapping_add(0_i64)), ((((l.v836 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v840 as i64).wrapping_add(0_i64)))).wrapping_sub((((l.v835 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v841 as i64).wrapping_add(0_i64)))))));
            l.v843 = (((((l.v18 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v841 as i64).wrapping_add(0_i64)))).wrapping_sub((((l.v836 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v839 as i64).wrapping_add(0_i64)))))) as f32);
            l.v844 = ((l.v835 as i64) as i128);
            let _ = (((l.v844 as i64).wrapping_add(0_i64)), ((((l.v835 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v839 as i64).wrapping_add(0_i64)))).wrapping_sub((((l.v18 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v840 as i64).wrapping_add(0_i64)))))));
            l.v845 = (_mm_xor_ps(&[0_i64, (l.v18 as i64)]) as i128);
            return Some(if (((l.v836 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 1747 } else { 1751 });
        }
        1747 => {
            let _ = (((l.v836 as i64).wrapping_add(0_i64)), (((l.v836 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v851 = (((l.v843 as i64).wrapping_sub(((l.v839 as i64).wrapping_add(0_i64)))) as f32);
            let _ = (((l.v840 as i64).wrapping_add(0_i64)), (((l.v840 as i64).wrapping_add(0_i64)).wrapping_add(((l.v842 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v851 as i64) <= ((0.0_f64).to_bits() as i64)) { 1748 } else { 1749 });
        }
        1748 => {
            let _ = (((l.v836 as i64).wrapping_add(0_i64)), (((l.v836 as i64).wrapping_add(0_i64)).wrapping_sub((l.v851 as i64))));
            l.v855 = (1056964608_i64 as i128);
            let _ = (((l.v855 as i64).wrapping_add(0_i64)), ({ let _d = fsqrt(&[((l.v836 as i64).wrapping_add(0_i64))]); if _d == 0 { 0_i64 } else { ((0.5_f64).to_bits() as i64).wrapping_div(_d) } }));
            let _ = (((l.v841 as i64).wrapping_add(0_i64)), (((l.v841 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v18 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v835 as i64).wrapping_add(0_i64)), (((l.v835 as i64).wrapping_add(0_i64)).wrapping_add(((l.v844 as i64).wrapping_add(0_i64)))));
            l.v850 = (_mm_mul_ps(&[_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v836 as i64), (l.v840 as i64)]), _mm_unpacklo_ps(&[(l.v841 as i64), (l.v835 as i64)])]), _mm_shuffle_ps(&[(l.v855 as i64), (l.v855 as i64), 0_i64])]) as i128);
            return Some(1750);
        }
        1749 => {
            let _ = (((l.v836 as i64).wrapping_add(0_i64)), (((l.v836 as i64).wrapping_add(0_i64)).wrapping_add((l.v851 as i64))));
            l.v852 = (1056964608_i64 as i128);
            let _ = (((l.v852 as i64).wrapping_add(0_i64)), ({ let _d = fsqrt(&[((l.v836 as i64).wrapping_add(0_i64))]); if _d == 0 { 0_i64 } else { ((0.5_f64).to_bits() as i64).wrapping_div(_d) } }));
            let _ = (((l.v844 as i64).wrapping_add(0_i64)), (((l.v844 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v835 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v845 as i64).wrapping_add(0_i64)), (((l.v845 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v841 as i64).wrapping_add(0_i64)))));
            l.v850 = (_mm_mul_ps(&[_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v840 as i64), (l.v836 as i64)]), _mm_unpacklo_ps(&[(l.v844 as i64), (l.v845 as i64)])]), _mm_shuffle_ps(&[(l.v852 as i64), (l.v852 as i64), 0_i64])]) as i128);
            return Some(1750);
        }
        1750 => {
            return Some(1755);
        }
        1751 => {
            let _ = (((l.v839 as i64).wrapping_add(0_i64)), (((l.v839 as i64).wrapping_add(0_i64)).wrapping_add((l.v843 as i64))));
            l.v846 = (1065353216_i64 as i128);
            let _ = (((l.v846 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v836 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v839 as i64).wrapping_add(0_i64)) <= ((0.0_f64).to_bits() as i64)) { 1752 } else { 1753 });
        }
        1752 => {
            l.v853 = (_mm_sub_ps(&[_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v841 as i64), (l.v844 as i64)]), _mm_unpacklo_ps(&[(l.v846 as i64), (l.v840 as i64)])]), _mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v18 as i64), (l.v835 as i64)]), _mm_unpacklo_ps(&[(l.v839 as i64), (l.v842 as i64)])])]) as i128);
            l.v854 = (1056964608_i64 as i128);
            let _ = (((l.v854 as i64).wrapping_add(0_i64)), ({ let _d = fsqrt(&[_mm_unpackhi_pd(&[(l.v853 as i64), (l.v853 as i64)])]); if _d == 0 { 0_i64 } else { ((0.5_f64).to_bits() as i64).wrapping_div(_d) } }));
            l.v850 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v854 as i64), (l.v854 as i64), 0_i64]), (l.v853 as i64)]) as i128);
            return Some(1754);
        }
        1753 => {
            let _ = (((l.v846 as i64).wrapping_add(0_i64)), (((l.v846 as i64).wrapping_add(0_i64)).wrapping_add(((l.v839 as i64).wrapping_add(0_i64)))));
            l.v847 = (1056964608_i64 as i128);
            let _ = (((l.v847 as i64).wrapping_add(0_i64)), ({ let _d = fsqrt(&[((l.v846 as i64).wrapping_add(0_i64))]); if _d == 0 { 0_i64 } else { ((0.5_f64).to_bits() as i64).wrapping_div(_d) } }));
            let _ = (((l.v835 as i64).wrapping_add(0_i64)), (((l.v835 as i64).wrapping_add(0_i64)).wrapping_add(((l.v844 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v845 as i64).wrapping_add(0_i64)), (((l.v845 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v841 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v840 as i64).wrapping_add(0_i64)), (((l.v840 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v842 as i64).wrapping_add(0_i64)))));
            l.v848 = (_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v835 as i64), (l.v845 as i64)]), _mm_unpacklo_ps(&[(l.v840 as i64), (l.v847 as i64)])]) as i128);
            l.v849 = (_mm_unpacklo_ps(&[(l.v847 as i64), (l.v846 as i64)]) as i128);
            l.v850 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v849 as i64), (l.v849 as i64), 64_i64]), (l.v848 as i64)]) as i128);
            return Some(1754);
        }
        1754 => {
            return Some(1755);
        }
        1755 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((l.v4.wrapping_add(11376_i64)) != 0_i64) { 1756 } else { 1757 });
        }
        1756 => {
            let _ = (0_i64, (l.v4.wrapping_add(11380_i64)));
            return Some(1757);
        }
        1757 => {
            let _ = (0_i64, (l.v4.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1758 } else { 1760 });
        }
        1758 => {
            return Some(1064);
        }
        1759 => {
            return Some(1760);
        }
        _ => None,
    }
}

// split-helper 45/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1760..1800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part44(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincosf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa21d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c14380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c29a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1760 => {
            l.v856 = (l.v4.wrapping_add(11256_i64));
            l.mm = ((296_i64.wrapping_mul(0_i64)) as u64);
            return Some(if ((l.v856.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1761 } else { 1763 });
        }
        1761 => {
            return Some(592);
        }
        1762 => {
            return Some(1763);
        }
        1763 => {
            let _ = (0_i64, (l.v4.wrapping_add(6244_i64)));
            l.v857 = ((l.mm as i64).wrapping_add(l.v856));
            return Some(if (((l.v857.wrapping_add(8_i64)) > 0_i64) && (((l.v857.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul(0_i64)))) == (l.v4.wrapping_add(6248_i64)))) { 1764 } else { 1770 });
        }
        1764 => {
            let _ = (0_i64, (l.v857.wrapping_add(5_i64)));
            return Some(if (0_i64 <= 0_i64) { 1765 } else { 1767 });
        }
        1765 => {
            return Some(1118);
        }
        1766 => {
            return Some(1767);
        }
        1767 => {
            l.v858 = (l.v857.wrapping_add(4_i64));
            return Some(if ((l.v858.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(416_i64)))) == 1_i64) { 1768 } else { 1769 });
        }
        1768 => {
            l.v859 = ((432_i64.wrapping_mul(0_i64)).wrapping_add(l.v858));
            let _ = ((l.v859.wrapping_add(328_i64)), (l.v830 as i64));
            let _ = ((l.v859.wrapping_add(332_i64)), (l.v831 as i64));
            let _ = ((l.v859.wrapping_add(336_i64)), (l.v832 as i64));
            let _ = ((l.v859.wrapping_add(176_i64)), (l.v850 as i64));
            l.v860 = (l.v859.wrapping_add(404_i64));
            l.v861 = ((((l.v850 as i64).wrapping_add(0_i64)).wrapping_add(((l.v850 as i64).wrapping_add(0_i64)))) as f32);
            l.v862 = ((_mm_shuffle_ps(&[(l.v850 as i64), (l.v850 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v863 = (((l.v862 as i64).wrapping_add((l.v862 as i64))) as f32);
            l.v864 = (_mm_unpackhi_pd(&[(l.v850 as i64), (l.v850 as i64)]) as f32);
            l.v865 = (((l.v864 as i64).wrapping_add((l.v864 as i64))) as f32);
            l.v866 = ((((l.v850 as i64).wrapping_add(0_i64)).wrapping_mul((((l.v850 as i64).wrapping_add(0_i64)).wrapping_add(((l.v850 as i64).wrapping_add(0_i64)))))) as f32);
            l.v867 = ((((l.v850 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v862 as i64).wrapping_add((l.v862 as i64))))) as f32);
            l.v868 = ((((l.v850 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v864 as i64).wrapping_add((l.v864 as i64))))) as f32);
            l.v869 = (((l.v862 as i64).wrapping_mul(((l.v862 as i64).wrapping_add((l.v862 as i64))))) as f32);
            l.v870 = (((l.v862 as i64).wrapping_mul(((l.v864 as i64).wrapping_add((l.v864 as i64))))) as f32);
            l.v871 = (((l.v864 as i64).wrapping_mul(((l.v864 as i64).wrapping_add((l.v864 as i64))))) as f32);
            l.v872 = ((_mm_shuffle_ps(&[(l.v850 as i64), (l.v850 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v873 = (((l.v861 as i64).wrapping_mul((l.v872 as i64))) as f32);
            l.v874 = (((l.v863 as i64).wrapping_mul((l.v872 as i64))) as f32);
            l.v875 = (((l.v872 as i64).wrapping_mul((l.v865 as i64))) as f32);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v869 as i64).wrapping_add((l.v871 as i64))))));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v867 as i64).wrapping_add((l.v875 as i64))));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)), ((l.v868 as i64).wrapping_sub((l.v874 as i64))));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(3_i64)), ((l.v867 as i64).wrapping_sub((l.v875 as i64))));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v871 as i64).wrapping_add((l.v866 as i64))))));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(1_i64)), ((l.v870 as i64).wrapping_add((l.v873 as i64))));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(2_i64)), ((l.v874 as i64).wrapping_add((l.v868 as i64))));
            let _ = (((l.dest.wrapping_add(1_i64)).wrapping_add(3_i64)), ((l.v870 as i64).wrapping_sub((l.v873 as i64))));
            let _ = (((l.dest.wrapping_add(2_i64)).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v869 as i64).wrapping_add((l.v866 as i64))))));
            let _ = sub_c14380(&[l.ptr, l.dest, l.v860]);
            let _ = ((l.v859.wrapping_add(348_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)));
            let _ = ((l.v859.wrapping_add(340_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)));
            let _ = ((l.v859.wrapping_add(412_i64)), 1_i64);
            return Some(1769);
        }
        1769 => {
            return Some(1770);
        }
        1770 => {
            return Some(1771);
        }
        1771 => {
            return Some(1772);
        }
        1772 => {
            l.v876 = (sub_b68380(&[0_i64]) as f64);
            l.v877 = (((l.v5.wrapping_add(89_i64)).wrapping_add(1_i64)) as f64);
            let _ = (((l.v1055 as i64).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[0_i64]));
            return Some(if ((l.v877 as i64) > ((0.0_f64).to_bits() as i64)) { 1773 } else { 1774 });
        }
        1773 => {
            l.v878 = (fmin(&[((100.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), ((l.v876 as i64).wrapping_sub((l.v877 as i64)))])]) as f32);
            let _ = ((l.v1055 as i64), (l.v878 as i64));
            return Some(1774);
        }
        1774 => {
            let _ = (((l.v5.wrapping_add(89_i64)).wrapping_add(1_i64)), (l.v876 as i64));
            l.v879 = ((l.v5.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v880 = ((l.v5.wrapping_add(81_i64)).wrapping_add(1_i64));
            return Some(if (l.v880 != 0_i64) { 1775 } else { 1811 });
        }
        1775 => {
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v879])])));
            l.v882 = (l.v879.wrapping_add(1_i64));
            let _ = ((l.v1072 as i64), (((0.0020000001_f64).to_bits() as i64).wrapping_mul((l.v1055 as i64))));
            return Some(1776);
        }
        1776 => {
            return Some(1777);
        }
        1777 => {
            return Some(if (0_i64 == 0_i64) { 1778 } else { 1780 });
        }
        1778 => {
            l.v883 = (_mm_load_si128(&[l.v882]) as i128);
            l.v879 = (l.v879 as i64).wrapping_sub(536_i64);
            l.v882 = (l.v882 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v883 as i64)]));
            return Some(1777);
        }
        1779 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1777);
        }
        1780 => {
            let _ = (0_i64, 0_i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (((l.v879.wrapping_add(-16_i64)).wrapping_add((-536_i64.wrapping_mul(0_i64)))) != 0_i64) { 1781 } else { 1809 });
        }
        1781 => {
            l.v885 = (l.v879.wrapping_add((-134_i64.wrapping_mul(0_i64))));
            return Some(if (((l.v885.wrapping_sub(18_i64)) & 1_i64) != 0_i64) { 1782 } else { 1808 });
        }
        1782 => {
            let _ = (0_i64, (l.a2.wrapping_add(11380_i64)));
            l.mm = (0_i64 as u64);
            return Some(if ((l.a2.wrapping_add(11376_i64)) == 0_i64) { 1783 } else { 1784 });
        }
        1783 => {
            let _ = (0_i64, 0_i64);
            return Some(1784);
        }
        1784 => {
            let _ = (0_i64, (l.a2.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1785 } else { 1787 });
        }
        1785 => {
            return Some(1064);
        }
        1786 => {
            return Some(1787);
        }
        1787 => {
            l.v886 = (l.a2.wrapping_add(11256_i64));
            return Some(if ((l.v886.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1788 } else { 1790 });
        }
        1788 => {
            return Some(592);
        }
        1789 => {
            return Some(1790);
        }
        1790 => {
            let _ = sub_c29a20(&[l.dest, ((296_i64.wrapping_mul(0_i64)).wrapping_add(l.v886)), (l.v885.wrapping_sub(17_i64)), (l.v885.wrapping_sub(16_i64))]);
            l.v887 = ((l.v885.wrapping_sub(60_i64)) as i128);
            l.v888 = ((l.v885.wrapping_sub(59_i64)) as f32);
            l.v1001 = ((l.v887 as i64) as f32);
            let _ = ((l.v887 as i64), ((l.v887 as i64).wrapping_sub(((l.v1115 as i64).wrapping_add(0_i64)))));
            l.v1157 = ((l.v887 as i64) as i128);
            let _ = ((l.v1073 as i64), (l.v888 as i64));
            let _ = (l.v1089, ((l.v888 as i64).wrapping_sub((_mm_shuffle_ps(&[(l.v1115 as i64), (l.v1115 as i64), 85_i64]).wrapping_add(0_i64)))));
            l.s2k = ((l.v885.wrapping_sub(58_i64)) as f32);
            let _ = (l.x, ((l.s2k as i64).wrapping_sub((_mm_movehl_ps(&[(l.v1115 as i64), (l.v1115 as i64)]).wrapping_add(0_i64)))));
            l.v889 = ((l.v887 as i64) as i128);
            let _ = ((l.v889 as i64), ((l.v887 as i64).wrapping_mul((l.v887 as i64))));
            l.v1140 = ((l.v889 as i64) as i128);
            let _ = (((l.v1098 as i64).wrapping_add(0_i64)), (l.x.wrapping_mul(l.x)));
            l.v1060 = (atan2f(&[l.v1089, fsqrt(&[(((l.v887 as i64).wrapping_mul((l.v887 as i64))).wrapping_add((l.x.wrapping_mul(l.x))))])]) as f32);
            l.v890 = ((((1.5707964_f64).to_bits() as i64).wrapping_sub(atan2f(&[((l.v1157 as i64).wrapping_neg()), l.x]))) as f32);
            l.v891 = (l.v1089 as i128);
            let _ = (((l.v891 as i64).wrapping_add(0_i64)), fsqrt(&[(((((l.v891 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v891 as i64).wrapping_add(0_i64)))).wrapping_add((l.v1140 as i64))).wrapping_add(((l.v1098 as i64).wrapping_add(0_i64))))]));
            l.v892 = ((l.v885.wrapping_sub(57_i64)) as i128);
            let _ = (((l.v892 as i64).wrapping_add(0_i64)), (((l.v892 as i64).wrapping_add(0_i64)).wrapping_mul((l.v1055 as i64))));
            l.v893 = ((l.v891 as i64) as i128);
            let _ = (((l.v893 as i64).wrapping_add(0_i64)), fminf(&[((l.v891 as i64).wrapping_add(0_i64)), ((l.v892 as i64).wrapping_add(0_i64))]));
            l.v894 = (_mm_cmpunord_ss(&[(l.v892 as i64), (l.v892 as i64)]) as i128);
            l.v895 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v894 as i64), (l.v893 as i64)]), _mm_and_ps(&[(l.v894 as i64), (l.v891 as i64)])]) as i128);
            l.v896 = (((1.0_f64).to_bits() as i64) as f32);
            return Some(if (((l.v891 as i64).wrapping_add(0_i64)) < ((40.0_f64).to_bits() as i64)) { 1791 } else { 1792 });
        }
        1791 => {
            l.v896 = (({ let _d = ((40.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v891 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as f32);
            return Some(1792);
        }
        1792 => {
            let _ = ((l.v1140 as i64), (l.v896 as i64));
            let _ = (((l.v895 as i64).wrapping_add(0_i64)), (((l.v895 as i64).wrapping_add(0_i64)).wrapping_mul((l.v896 as i64))));
            l.v1098 = ((l.v895 as i64) as i128);
            let _ = (l.v1089, (l.v890 as i64));
            let _ = sincosf(&[((l.v890 as i64).wrapping_add(((1.5707964_f64).to_bits() as i64))), (l.sinx as i64), (l.cosx as i64)]);
            let _ = (l.x, ((l.sinx as i64).wrapping_mul(((l.v1098 as i64).wrapping_add(0_i64)))));
            let _ = sincosf(&[(l.v1060 as i64), (l.v1135 as i64), (l.v1134 as i64)]);
            l.v897 = ((l.v1134 as i64) as f32);
            l.v1002 = (((l.v1001 as i64).wrapping_add((l.x.wrapping_mul((l.v1134 as i64))))) as f32);
            let _ = ((l.v885.wrapping_sub(60_i64)), (l.v1002 as i64));
            l.v898 = (((l.v1098 as i64).wrapping_add(0_i64)) as f32);
            l.s2l = (((l.s2k as i64).wrapping_add((((l.cosx as i64).wrapping_mul(((l.v1098 as i64).wrapping_add(0_i64)))).wrapping_mul((l.v897 as i64))))) as f32);
            let _ = ((l.v885.wrapping_sub(58_i64)), (l.s2l as i64));
            let _ = ((l.v1073 as i64), ((l.v1073 as i64).wrapping_sub(((l.v898 as i64).wrapping_mul((l.v1135 as i64))))));
            let _ = ((l.v885.wrapping_sub(59_i64)), (l.v1073 as i64));
            l.v1060 = (((l.v885.wrapping_sub(56_i64)).wrapping_add((l.v1072 as i64))) as f32);
            let _ = ((l.v885.wrapping_sub(56_i64)), (l.v1060 as i64));
            let _ = (((l.v1098 as i64).wrapping_add(0_i64)), (l.v885.wrapping_sub(55_i64)));
            let _ = ((l.v899 as i64), sub_1fa21d0(&[((((l.v1098 as i64).wrapping_add(0_i64)).wrapping_sub((l.v1089.wrapping_add(((-1.5707964_f64).to_bits() as i64))))).wrapping_add(((6.2831855_f64).to_bits() as i64)))]));
            l.v900 = ((l.v899 as i64) as i128);
            let _ = (((l.v900 as i64).wrapping_add(0_i64)), (((l.v899 as i64).wrapping_add(0_i64)).wrapping_add(((6.2831855_f64).to_bits() as i64))));
            let _ = (((l.v901 as i64).wrapping_add(0_i64)), 0_i64);
            l.v902 = (_mm_cmplt_ss(&[(l.v899 as i64), (l.v901 as i64)]) as i128);
            l.v903 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v902 as i64), (l.v899 as i64)]), _mm_and_ps(&[(l.v900 as i64), (l.v902 as i64)])]) as i128);
            l.v904 = ((l.v903 as i64) as i128);
            let _ = (((l.v904 as i64).wrapping_add(0_i64)), (((l.v903 as i64).wrapping_add(0_i64)).wrapping_add(((-6.2831855_f64).to_bits() as i64))));
            l.v905 = (_mm_and_ps(&[(l.v904 as i64), 0_i64]) as i128);
            l.v906 = (_mm_cmpunord_ss(&[(l.v903 as i64), (l.v903 as i64)]) as i128);
            l.v907 = (_mm_and_ps(&[(l.v906 as i64), (l.v905 as i64)]) as i128);
            let _ = (((l.v905 as i64).wrapping_add(0_i64)), fminf(&[((l.v905 as i64).wrapping_add(0_i64)), ((l.v903 as i64).wrapping_add(0_i64))]));
            l.v908 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v906 as i64), (l.v905 as i64)]), (l.v907 as i64)]) as i128);
            l.v909 = ((l.v1140 as i64) as i128);
            let _ = (((l.v909 as i64).wrapping_add(0_i64)), (((l.v1140 as i64).wrapping_mul(((0.0099999998_f64).to_bits() as i64))).wrapping_mul((l.v1055 as i64))));
            l.v910 = (_mm_cmpunord_ss(&[(l.v909 as i64), (l.v909 as i64)]) as i128);
            l.v911 = (_mm_and_ps(&[(l.v910 as i64), (l.v908 as i64)]) as i128);
            let _ = (((l.v908 as i64).wrapping_add(0_i64)), fminf(&[((l.v908 as i64).wrapping_add(0_i64)), (((l.v1140 as i64).wrapping_mul(((0.0099999998_f64).to_bits() as i64))).wrapping_mul((l.v1055 as i64)))]));
            l.v912 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v910 as i64), (l.v908 as i64)]), (l.v911 as i64)]) as i128);
            let _ = (((l.v903 as i64).wrapping_add(0_i64)), (((l.v903 as i64).wrapping_add(0_i64)).wrapping_add(((-3.1415927_f64).to_bits() as i64))));
            l.v913 = (_mm_cmpgt_ss(&[0_i64, (l.v903 as i64)]) as i128);
            l.v914 = (sub_1fa21d0(&[(((((((((((l.v912 as i64).wrapping_add(0_i64)).wrapping_neg()) as u32) as i64) & ((l.v913 as i64).wrapping_add(0_i64))) | (((_mm_andnot_ps(&[(l.v913 as i64), (l.v912 as i64)]).wrapping_add(0_i64)) as u32) as i64)) as u32) as i64).wrapping_add(((l.v1098 as i64).wrapping_add(0_i64)))).wrapping_add(((6.2831855_f64).to_bits() as i64)))]) as f64);
            let _ = ((l.v885.wrapping_sub(55_i64)), (l.v914 as i64));
            let _ = (0_i64, (l.a2.wrapping_add(11380_i64)));
            return Some(if ((l.a2.wrapping_add(11376_i64)) == 0_i64) { 1793 } else { 1794 });
        }
        1793 => {
            let _ = (0_i64, 0_i64);
            return Some(1794);
        }
        1794 => {
            let _ = (0_i64, (l.a2.wrapping_add(11264_i64)));
            return Some(if (0_i64 <= 0_i64) { 1795 } else { 1797 });
        }
        1795 => {
            return Some(1064);
        }
        1796 => {
            return Some(1797);
        }
        1797 => {
            l.v915 = (l.a2.wrapping_add(11256_i64));
            l.mm = ((296_i64.wrapping_mul(0_i64)) as u64);
            return Some(if ((l.v915.wrapping_add((296_i64.wrapping_mul(0_i64)))) == -1_i64) { 1798 } else { 1800 });
        }
        1798 => {
            return Some(592);
        }
        1799 => {
            return Some(1800);
        }
        _ => None,
    }
}

// split-helper 46/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1800..1840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part45(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sinf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a5cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7111f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_71bee0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb7a10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1800 => {
            l.v916 = ((l.mm as i64).wrapping_add(l.v915));
            let _ = (0_i64, (l.v885.wrapping_sub(63_i64)));
            return Some(if (((l.v916.wrapping_add(8_i64)) > 0_i64) && (((l.v916.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul(0_i64)))) == (l.v885.wrapping_sub(62_i64)))) { 1801 } else { 1807 });
        }
        1801 => {
            let _ = (0_i64, (l.v916.wrapping_add(5_i64)));
            return Some(if (0_i64 <= 0_i64) { 1802 } else { 1804 });
        }
        1802 => {
            return Some(1118);
        }
        1803 => {
            return Some(1804);
        }
        1804 => {
            l.v917 = (l.v916.wrapping_add(4_i64));
            return Some(if ((l.v917.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(416_i64)))) == 1_i64) { 1805 } else { 1806 });
        }
        1805 => {
            l.v918 = ((432_i64.wrapping_mul(0_i64)).wrapping_add(l.v917));
            let _ = (((l.v1098 as i64).wrapping_add(0_i64)), (((l.v914 as i64) as u32) as i64));
            l.v919 = (((l.v1073 as i64).wrapping_add((sinf(&[(l.v1060 as i64)]).wrapping_mul(((0.2_f64).to_bits() as i64))))) as f32);
            let _ = ((l.v918.wrapping_add(328_i64)), (l.v1002 as i64));
            let _ = ((l.v918.wrapping_add(332_i64)), (l.v919 as i64));
            let _ = ((l.v918.wrapping_add(336_i64)), (l.s2l as i64));
            let _ = ((l.v918.wrapping_add(412_i64)), 1_i64);
            let _ = sub_bb7a10(&[l.v918, _mm_cvtsi32_si128(&[(l.v918.wrapping_add(340_i64))]), ((l.v1098 as i64).wrapping_add(0_i64)), (l.v918.wrapping_add(348_i64))]);
            return Some(1806);
        }
        1806 => {
            return Some(1807);
        }
        1807 => {
            return Some(1808);
        }
        1808 => {
            return Some(1809);
        }
        1809 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            l.v880 = (l.v880 as i64).wrapping_sub(1_i64) as i64;
            l.v5 = l.v1005;
            return Some(if (l.v880 != 0_i64) { 1776 } else { 1810 });
        }
        1810 => {
            l.v879 = ((l.v1005.wrapping_add(80_i64)).wrapping_add(0_i64));
            l.v920 = ((l.v1005.wrapping_add(81_i64)).wrapping_add(1_i64));
            l.v4 = l.a2;
            return Some(1812);
        }
        1811 => {
            l.v920 = 0_i64;
            return Some(1812);
        }
        1812 => {
            l.v921 = (l.v879.wrapping_add((((l.v5.wrapping_add(80_i64)).wrapping_add(1_i64)).wrapping_add(1_i64))));
            l.v922 = ((!_mm_movemask_epi8(&[_mm_load_si128(&[l.v879])])) as i16);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v879);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v879.wrapping_add(1_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v921);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(4_i64)), (l.v922 as i64));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v920);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v1099);
            return Some(if ((sub_71bee0(&[l.ptr]) & 1_i64) != 0_i64) { 1813 } else { 1826 });
        }
        1813 => {
            l.v926 = (l.v923 as i32);
            l.v927 = malloc(&[16_i64]);
            return Some(if (l.v927 == 0_i64) { 1814 } else { 1816 });
        }
        1814 => {
            let _ = sub_16c973(&[4_i64, 16_i64]);
            return Some(1815);
        }
        1815 => {
            let _ = sub_172658(&[0_i64, (l.v249 as i64), 0_i64]);
            return Some(1816);
        }
        1816 => {
            l.v928 = l.v927;
            let _ = (l.v927, (l.v926 as i64));
            l.v1057 = 4_i64;
            l.v1058 = l.v927;
            l.v1059 = 1_i64;
            l.v929 = (_mm_loadu_si128(&[l.ptr]) as i128);
            let _ = ((l.dest.wrapping_add(2_i64)), (l.ptr.wrapping_add(2_i64)));
            let _ = ((l.dest.wrapping_add(1_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.dest.wrapping_add(0_i64)), (l.v929 as i64));
            l.v930 = 1_i64;
            l.v931 = -4_i64;
            l.v932 = l.v1005;
            return Some(1817);
        }
        1817 => {
            return Some(if (sub_71bee0(&[l.dest]) == 1_i64) { 1818 } else { 1821 });
        }
        1818 => {
            return Some(if (l.v930 == l.v1057) { 1819 } else { 1820 });
        }
        1819 => {
            l.v935 = ((l.v933 as i64) as i32);
            let _ = sub_18ae00(&[l.v1057, l.v930, 1_i64, 4_i64, 4_i64]);
            l.v933 = ((l.v935 as i64) as i32);
            l.v928 = l.v1058;
            return Some(1820);
        }
        1820 => {
            let _ = ((l.v928.wrapping_add(0_i64)), (l.v933 as i64));
            l.v1059 = l.v930;
            l.v931 = (l.v931 as i64).wrapping_sub(4_i64);
            return Some(1817);
        }
        1821 => {
            l.v936 = l.v1057;
            l.v937 = l.v1058;
            l.v938 = (l.v931.wrapping_neg());
            l.v939 = l.v1058;
            l.v4 = l.a2;
            return Some(1822);
        }
        1822 => {
            l.v940 = 0_i64;
            let _ = sub_7111f0(&[l.v1005, l.a2, l.v940, l.v934]);
            l.v938 = (l.v938 as i64).wrapping_sub(4_i64);
            return Some(if (l.v938 != 0_i64) { 1822 } else { 1823 });
        }
        1823 => {
            return Some(if (l.v936 != 0_i64) { 1824 } else { 1825 });
        }
        1824 => {
            let _ = free(&[l.v937]);
            return Some(1825);
        }
        1825 => {
            return Some(1827);
        }
        1826 => {
            l.v932 = l.v1005;
            return Some(1827);
        }
        1827 => {
            let _ = (0_i64, (l.v932.wrapping_add(143_i64)));
            l.v941 = ((l.v932.wrapping_add(144_i64)) as u64);
            let _ = ((l.v4.wrapping_add(9408_i64)), 0_i64);
            return Some(if ((l.v941 as i64) > (l.v4.wrapping_add(9392_i64))) { 1828 } else { 1830 });
        }
        1828 => {
            l.v995 = (0_i64 as u64);
            let _ = sub_1b97a0(&[(l.v4.wrapping_add(9392_i64)), 0_i64, (l.v941 as i64), 8_i64, 24_i64]);
            let _ = (0_i64, (l.v995 as i64));
            l.v942 = (l.v4.wrapping_add(9408_i64));
            return Some(1832);
        }
        1829 => {
            return Some(1830);
        }
        1830 => {
            l.v942 = 0_i64;
            return Some(if ((l.v941 as i64) != 0_i64) { 1831 } else { 1833 });
        }
        1831 => {
            return Some(1832);
        }
        1832 => {
            let _ = memcpy(&[((l.v4.wrapping_add(9400_i64)).wrapping_add((24_i64.wrapping_mul(l.v942)))), 0_i64, (24_i64.wrapping_mul((l.v941 as i64)))]);
            return Some(1833);
        }
        1833 => {
            let _ = ((l.v4.wrapping_add(9408_i64)), ((l.v941 as i64).wrapping_add(l.v942)));
            l.v943 = (l.v932.wrapping_add(160_i64));
            l.v944 = (l.v932.wrapping_add(163_i64));
            l.v945 = (_mm_movemask_epi8(&[_mm_load_si128(&[l.v943])]) as i32);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1834 } else { 1835 });
        }
        1834 => {
            let _ = ((0_i64.wrapping_add(0_i64)), __readfsqword(&[4294967272_i64]));
            let _ = ((0_i64.wrapping_add(1_i64)), __readfsqword(&[4294967280_i64]));
            return Some(1836);
        }
        1835 => {
            let _ = ((0_i64.wrapping_add(0_i64)), sub_1846ab0(&[l.v924, 0_i64, l.v923]));
            let _ = __writefsqword(&[4294967280_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1836);
        }
        1836 => {
            let _ = (0_i64, (!(l.v945 as i64)));
            let _ = __writefsqword(&[4294967272_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(1_i64)), _mm_load_si128(&[(0_i64.wrapping_add(1_i64))]));
            let _ = ((l.dest.wrapping_add(2_i64)), 0_i64);
            return Some(if (l.v944 != 0_i64) { 1837 } else { 1838 });
        }
        1837 => {
            let _ = sub_1a5cc0(&[l.dest, l.v944, (l.dest.wrapping_add(2_i64))]);
            return Some(1838);
        }
        1838 => {
            l.v948 = (l.v943.wrapping_add(1_i64));
            l.v949 = (-1_i64 as i128);
            l.v950 = (0_i64 as i128);
            return Some(1839);
        }
        1839 => {
            return Some(if true { 1840 } else { 1903 });
        }
        _ => None,
    }
}

// split-helper 47/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1840..1880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part46(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a5cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1840 => {
            return Some(if (0_i64 == 0_i64) { 1841 } else { 1847 });
        }
        1841 => {
            return Some(if (l.v944 == 0_i64) { 1842 } else { 1844 });
        }
        1842 => {
            return Some(1903);
        }
        1843 => {
            return Some(1844);
        }
        1844 => {
            return Some(1845);
        }
        1845 => {
            l.v957 = (_mm_load_si128(&[l.v948]) as i128);
            l.v943 = (l.v943 as i64).wrapping_sub(536_i64);
            l.v948 = (l.v948 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v957 as i64)]));
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(if (0_i64 == 0_i64) { 1845 } else { 1846 });
        }
        1846 => {
            return Some(1847);
        }
        1847 => {
            l.v371 = ((l.v4.wrapping_add(11380_i64)) as u64);
            return Some(if ((l.v4.wrapping_add(11376_i64)) == 0_i64) { 1848 } else { 1849 });
        }
        1848 => {
            l.v371 = (0_i64 as u64);
            return Some(1849);
        }
        1849 => {
            l.v372 = ((l.v4.wrapping_add(11264_i64)) as u64);
            return Some(if ((l.v372 as i64) <= (l.v371 as i64)) { 1850 } else { 1852 });
        }
        1850 => {
            return Some(752);
        }
        1851 => {
            return Some(1852);
        }
        1852 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v4.wrapping_add(11256_i64)));
            l.v373 = (296_i64.wrapping_mul((l.v371 as i64)));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_add((296_i64.wrapping_mul((l.v371 as i64))))) == -1_i64) { 1853 } else { 1855 });
        }
        1853 => {
            return Some(755);
        }
        1854 => {
            return Some(1855);
        }
        1855 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-536_i64.wrapping_mul((0_i64.wrapping_add(1_i64)))));
            l.v958 = ((l.v943.wrapping_add(-33_i64)).wrapping_sub(((134_i64.wrapping_mul((0_i64.wrapping_add(1_i64)))).wrapping_sub(2_i64))));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v373);
            let _ = (0_i64, ((l.v943.wrapping_add(-3_i64)).wrapping_add((-134_i64.wrapping_mul((0_i64.wrapping_add(1_i64)))))));
            l.v1003 = l.v944;
            return Some(if ((((0_i64.wrapping_add(0_i64)).wrapping_add(64_i64)) <= 0_i64) || ((((0_i64.wrapping_add(0_i64)).wrapping_add(56_i64)).wrapping_add((4_i64.wrapping_mul(0_i64)))) != ((l.v943.wrapping_add(-2_i64)).wrapping_sub(((134_i64.wrapping_mul((0_i64.wrapping_add(1_i64)))).wrapping_sub(3_i64)))))) { 1856 } else { 1858 });
        }
        1856 => {
            return Some(1863);
        }
        1857 => {
            return Some(1858);
        }
        1858 => {
            let _ = (0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(40_i64)));
            return Some(if (0_i64 <= 0_i64) { 1859 } else { 1861 });
        }
        1859 => {
            return Some(1118);
        }
        1860 => {
            return Some(1861);
        }
        1861 => {
            l.v959 = ((0_i64.wrapping_add(0_i64)).wrapping_add(32_i64));
            return Some(if ((l.v959.wrapping_add(((432_i64.wrapping_mul(0_i64)).wrapping_add(416_i64)))) != 1_i64) { 1862 } else { 1869 });
        }
        1862 => {
            return Some(1863);
        }
        1863 => {
            l.v1073 = ((((((l.v1073 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v960 = ((l.dest.wrapping_add(2_i64)) as i128);
            return Some(if (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 1864 } else { 1866 });
        }
        1864 => {
            return Some(1873);
        }
        1865 => {
            return Some(1866);
        }
        1866 => {
            return Some(1867);
        }
        1867 => {
            let _ = sub_1a5cc0(&[l.dest, 1_i64, (l.dest.wrapping_add(2_i64))]);
            l.v950 = (0_i64 as i128);
            l.v949 = (-1_i64 as i128);
            return Some(1873);
        }
        1868 => {
            return Some(1869);
        }
        1869 => {
            l.v1073 = ((((((l.v1073 as i64) >> 32) << 32) | ((((432_i64.wrapping_mul(0_i64)).wrapping_add((l.v959.wrapping_add(405_i64)))) as u32) as i64))) as u64);
            l.v960 = ((l.dest.wrapping_add(2_i64)) as i128);
            return Some(if (((l.dest.wrapping_add(1_i64)).wrapping_add(0_i64)) == 0_i64) { 1870 } else { 1872 });
        }
        1870 => {
            return Some(1867);
        }
        1871 => {
            return Some(1872);
        }
        1872 => {
            return Some(1873);
        }
        1873 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v961 = (l.v958 ^ (((l.v960 as i64).wrapping_add(1_i64)) ^ 8098989879002948979_i64));
            l.v962 = ((((l.v960 as i64).wrapping_add(1_i64)) ^ 7237128888997146477_i64).wrapping_add((((l.v960 as i64).wrapping_add(0_i64)) ^ 8317987319222330741_i64)));
            l.v963 = ((l.v961.wrapping_add((((l.v960 as i64).wrapping_add(0_i64)) ^ 7816392313619706465_i64))) as u64);
            l.v964 = (l.v962 ^ (((((l.v960 as i64).wrapping_add(1_i64)) ^ 7237128888997146477_i64) as u64).rotate_left(13_i64 as u32) as i64));
            l.v965 = (((l.v963 as i64) ^ ((l.v961 as u64).rotate_left(16_i64 as u32) as i64)) as u64);
            l.v966 = ((l.v964.wrapping_add((l.v963 as i64))) as u64);
            l.v967 = (((l.v965 as i64).wrapping_add(((l.v962 as u64).rotate_left(32_i64 as u32) as i64))) as u64);
            l.v968 = (((l.v966 as i64) ^ ((l.v964 as u64).rotate_left(17_i64 as u32) as i64)) as u64);
            l.v969 = ((l.v967 as i64) ^ (((l.v965 as i64) as u64).rotate_left(21_i64 as u32) as i64));
            l.v970 = (((l.v968 as i64).wrapping_add(((l.v958.wrapping_add(288230376151711744_i64)) ^ (l.v967 as i64)))) as u64);
            l.v971 = (l.v969.wrapping_add(((((l.v966 as i64) as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64)));
            l.v972 = ((l.v970 as i64) ^ (((l.v968 as i64) as u64).rotate_left(13_i64 as u32) as i64));
            l.v973 = (l.v971 ^ ((l.v969 as u64).rotate_left(16_i64 as u32) as i64));
            l.v974 = (l.v972.wrapping_add(l.v971));
            l.v975 = (l.v973.wrapping_add((((l.v970 as i64) as u64).rotate_left(32_i64 as u32) as i64)));
            l.v976 = (l.v974 ^ ((l.v972 as u64).rotate_left(17_i64 as u32) as i64));
            l.v977 = (l.v975 ^ ((l.v973 as u64).rotate_left(21_i64 as u32) as i64));
            l.v978 = (l.v976.wrapping_add(l.v975));
            l.v979 = (l.v977.wrapping_add(((l.v974 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v980 = (l.v978 ^ ((l.v976 as u64).rotate_left(13_i64 as u32) as i64));
            l.v981 = (l.v979 ^ ((l.v977 as u64).rotate_left(16_i64 as u32) as i64));
            l.v982 = (l.v980.wrapping_add(l.v979));
            l.v983 = (l.v981.wrapping_add(((l.v978 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v984 = (l.v982 ^ ((l.v980 as u64).rotate_left(17_i64 as u32) as i64));
            l.v985 = (l.v983 ^ ((l.v981 as u64).rotate_left(21_i64 as u32) as i64));
            l.v986 = (l.v985.wrapping_add(((l.v982 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v987 = ((l.v984.wrapping_add(l.v983)) ^ ((l.v984 as u64).rotate_left(13_i64 as u32) as i64));
            l.v955 = (((l.v987.wrapping_add(l.v986)) ^ ((((l.v986 ^ ((l.v985 as u64).rotate_left(16_i64 as u32) as i64)) as u64).rotate_left(21_i64 as u32) as i64) ^ (((l.v987 as u64).rotate_left(17_i64 as u32) as i64) ^ (((l.v987.wrapping_add(l.v986)) as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.dest.wrapping_add(0_i64)).wrapping_add(3_i64)));
            l.v988 = (((l.v955 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v989 = (_mm_cvtsi32_si128(&[((l.v955 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v990 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v989 as i64), (l.v989 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v334 = 0_i64;
            let _ = (0_i64, 0_i64);
            return Some(1874);
        }
        1874 => {
            return Some(if true { 1875 } else { 1892 });
        }
        1875 => {
            l.v951 = ((((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) & (l.v955 as i64)) as u64);
            l.v952 = (_mm_loadu_si128(&[(((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_add((l.v951 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v952 as i64), (l.v990 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1877 } else { 1879 });
        }
        1876 => {
            let _ = (0_i64, 16_i64);
            return Some(1874);
        }
        1877 => {
            return Some(1892);
        }
        1878 => {
            return Some(1879);
        }
        1879 => {
            return Some(1880);
        }
        _ => None,
    }
}

// split-helper 48/48 | addr=0x713380 | source=crates/kr-app/src/play/avatars.rs:2075 | blocks=1880..1912
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_713380_part47(l: &mut Locals713380, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_71c020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1880 => {
            return Some(if (l.v334 != 1_i64) { 1881 } else { 1885 });
        }
        1881 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v952 as i64)]));
            return Some(if (0_i64 == 0_i64) { 1882 } else { 1884 });
        }
        1882 => {
            l.v334 = 0_i64;
            return Some(1891);
        }
        1883 => {
            return Some(1884);
        }
        1884 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) & ((l.v951 as i64).wrapping_add(0_i64))));
            return Some(1885);
        }
        1885 => {
            l.v334 = _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v952 as i64), (l.v949 as i64)])]);
            return Some(if (l.v334 != 0_i64) { 1886 } else { 1890 });
        }
        1886 => {
            l.v991 = ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            l.v956 = l.v1003;
            return Some(if ((l.v991 as i64) >= 0_i64) { 1887 } else { 1888 });
        }
        1887 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64))])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v991 = ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(1888);
        }
        1888 => {
            let _ = (0_i64, (((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) & (0_i64.wrapping_sub(16_i64))));
            let _ = ((((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v988 as i64));
            let _ = (((0_i64.wrapping_add(0_i64)).wrapping_add((0_i64.wrapping_add(16_i64)))), (l.v988 as i64));
            let _ = ((l.dest.wrapping_add(1_i64)), _mm_sub_epi64(&[_mm_load_si128(&[(l.dest.wrapping_add(1_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v991 as i64) & 1_i64)]), (l.v950 as i64), 2_i64])]));
            let _ = (0_i64, (0_i64.wrapping_neg()));
            let _ = (0_i64, -8_i64);
            let _ = (((0_i64.wrapping_add(0_i64)).wrapping_add((0_i64.wrapping_sub(8_i64)))), l.v958);
            return Some(1902);
        }
        1889 => {
            return Some(1890);
        }
        1890 => {
            l.v334 = 1_i64;
            return Some(1891);
        }
        1891 => {
            l.v955 = ((0_i64.wrapping_add(((l.v951 as i64).wrapping_add(16_i64)))) as u64);
            return Some(1874);
        }
        1892 => {
            return Some(1893);
        }
        1893 => {
            return Some(if true { 1894 } else { 1901 });
        }
        1894 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v954 = ((((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64)) & ((l.v951 as i64).wrapping_add(0_i64))) as u64);
            return Some(if (l.v958 == (((l.dest.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_sub(((8_i64.wrapping_mul((l.v954 as i64))).wrapping_sub(8_i64))))) { 1895 } else { 1897 });
        }
        1895 => {
            return Some(1901);
        }
        1896 => {
            return Some(1897);
        }
        1897 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1898 } else { 1900 });
        }
        1898 => {
            return Some(1880);
        }
        1899 => {
            return Some(1900);
        }
        1900 => {
            return Some(1893);
        }
        1901 => {
            let _ = (0_i64, ((l.v954 as i64).wrapping_neg()));
            l.v956 = l.v1003;
            return Some(1902);
        }
        1902 => {
            let _ = (((0_i64.wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))), (l.v1073 as i64));
            l.v944 = (l.v956.wrapping_sub(1_i64));
            l.v4 = l.a2;
            return Some(1839);
        }
        1903 => {
            let _ = qmemcpy(&[l.ptr, l.dest, 0_i64]);
            l.v992 = ((l.v1078 as i64) as u64);
            l.v993 = ({ let _ = ((l.v1078 as i64).wrapping_add(5032_i64)); ({ let _ = 0_i64; ({ let _ = (l.dest.wrapping_add(0_i64)); ({ let _ = (l.dest.wrapping_add(1_i64)); ({ let _ = (l.dest.wrapping_add(2_i64)); ({ let _ = (l.v949 as i64); ((l.v950 as i64).wrapping_add(0_i64)) }) }) }) }) }) });
            return Some(if (l.v993 != 0_i64) { 1904 } else { 1905 });
        }
        1904 => {
            let _ = sub_71c020(&[((l.v1005.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v4, (l.v992 as i64), l.v993, l.ptr, (l.v1055 as i64)]);
            return Some(1905);
        }
        1905 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) != 0_i64) { 1906 } else { 1909 });
        }
        1906 => {
            l.v994 = (((8_i64.wrapping_mul(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)))) & -16_i64) as u64);
            return Some(if (((l.v994 as i64).wrapping_add(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)))) != -33_i64) { 1907 } else { 1908 });
        }
        1907 => {
            let _ = free(&[(((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)).wrapping_sub(((l.v994 as i64).wrapping_sub(16_i64))))]);
            return Some(1908);
        }
        1908 => {
            return Some(1909);
        }
        1909 => {
            return Some(if (l.v1099 != 0_i64) { 1910 } else { 1911 });
        }
        1910 => {
            let _ = free(&[l.v1100]);
            return Some(1911);
        }
        1911 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x713380 | size=35144B | source=crates/kr-app/src/play/avatars.rs:2075
// attributed_module=kr_app::play::avatars | attr_crate=kr-app | attr_source=crates/kr-app/src/play/avatars.rs:1237 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_713380(mut a1: i64, mut a2: i64, mut a3: u64) {
    let mut l = Locals713380 {
        a1,
        a2,
        a3,
        cosx: 0.0_f32,
        dest: 0_i64,
        i: 0_i64,
        i1: 0_i64,
        i2: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        jj: 0_i64,
        k: 0_i64,
        kk: 0_i64,
        m: 0_i64,
        mm: 0_u64,
        n: 0_i64,
        nn: 0_u32,
        ptr: 0_i64,
        s2: 0_i64,
        s2a: 0_i64,
        s2b: 0.0_f64,
        s2c: 0.0_f64,
        s2d: 0_i16,
        s2e: 0_i64,
        s2f: 0_u64,
        s2g: 0_i64,
        s2h: 0_i64,
        s2i: 0_i64,
        s2j: 0_i64,
        s2k: 0.0_f32,
        s2l: 0.0_f32,
        s2m: 0_i64,
        s2n: 0.0_f32,
        si128: 0_i128,
        sinx: 0.0_f32,
        src: 0_u8,
        srca: 0_i64,
        srcb: 0_i64,
        srcc: 0_u32,
        srcd: 0_u64,
        srce: 0_i32,
        srcf: 0_i64,
        srcg: 0_i32,
        v10: 0_i64,
        v100: 0_i8,
        v1000: 0_i64,
        v1001: 0.0_f32,
        v1002: 0.0_f32,
        v1003: 0_i64,
        v1005: 0_i64,
        v1006: 0_u8,
        v1007: 0_u8,
        v1008: 0_u8,
        v1009: 0_i64,
        v101: false,
        v1010: 0_i16,
        v1011: 0_i64,
        v1012: 0_i64,
        v1013: 0_i64,
        v1014: 0_u64,
        v1015: 0.0_f32,
        v1016: 0_u8,
        v1017: 0_u8,
        v1018: 0_u8,
        v102: 0_u8,
        v1027: 0_u8,
        v1028: 0_i64,
        v1029: 0_i64,
        v103: 0_i64,
        v1030: 0_i64,
        v1031: 0_i32,
        v1032: 0_u64,
        v1033: 0_i8,
        v104: 0_i128,
        v1049: 0_i8,
        v1050: 0_u8,
        v1051: 0_u8,
        v1052: 0_u64,
        v1053: 0_u64,
        v1054: 0_i64,
        v1055: 0_i128,
        v1056: 0_u16,
        v1057: 0_i64,
        v1058: 0_i64,
        v1059: 0_i64,
        v106: 0_i64,
        v1060: 0.0_f32,
        v1061: 0_i8,
        v1062: 0_i8,
        v1063: 0_u8,
        v1064: 0_i8,
        v1065: 0_i8,
        v1066: 0_i8,
        v1067: 0_i8,
        v1068: 0_i8,
        v1069: 0_i8,
        v107: 0_i64,
        v1070: 0_i8,
        v1071: 0_i8,
        v1072: 0.0_f64,
        v1073: 0_u64,
        v1074: 0_i128,
        v1075: 0_i128,
        v1076: 0_i128,
        v1077: 0_i128,
        v1078: 0_u64,
        v1079: 0_i64,
        v108: 0_i64,
        v1080: 0_i64,
        v1081: 0_i64,
        v1082: 0_i64,
        v1083: 0_i32,
        v1084: 0_i32,
        v1085: 0_i128,
        v1086: 0_i64,
        v1087: 0_i64,
        v1089: 0_i64,
        v109: 0_i64,
        v1090: 0.0_f64,
        v1092: 0_i64,
        v1094: 0.0_f64,
        v1095: 0_i64,
        v1096: 0_u64,
        v1097: 0_i32,
        v1098: 0_i128,
        v1099: 0_i64,
        v11: 0_i128,
        v110: 0_u32,
        v1100: 0_i64,
        v1101: 0_u64,
        v1102: 0_i64,
        v1103: 0_i64,
        v1104: 0_i64,
        v1105: 0_i64,
        v1106: 0_i64,
        v1107: 0_i64,
        v1108: 0_i64,
        v1109: 0_i64,
        v111: 0_u64,
        v1110: 0_i64,
        v1111: 0_i64,
        v1112: 0_i64,
        v1113: 0_i64,
        v1115: 0_i128,
        v1116: 0_i64,
        v1117: 0_i64,
        v1118: 0_i64,
        v1119: 0_i64,
        v1120: 0_i64,
        v1121: 0.0_f64,
        v1122: 0_i64,
        v1123: 0_i64,
        v1124: 0_i64,
        v1125: 0_i64,
        v1126: 0_i64,
        v1127: 0_i32,
        v1128: 0_i32,
        v1129: 0_i32,
        v113: 0_i64,
        v1130: 0_i32,
        v1131: 0_u32,
        v1134: 0.0_f32,
        v1135: 0.0_f32,
        v1136: 0_i64,
        v1137: 0_i64,
        v1138: 0_u64,
        v1139: 0_i128,
        v114: 0_i128,
        v1140: 0_i128,
        v1141: 0_i64,
        v1142: 0_i64,
        v1143: 0_i64,
        v1144: 0_i64,
        v1145: 0_i64,
        v1146: 0_i64,
        v1147: 0_u64,
        v1148: 0_u64,
        v1149: 0_i8,
        v115: 0_i128,
        v1150: 0_i8,
        v1151: 0_u8,
        v1152: 0_i128,
        v1153: 0_i128,
        v1154: 0_i128,
        v1155: 0_i128,
        v1156: 0_i128,
        v1157: 0_i128,
        v1158: 0_i128,
        v1159: 0_i128,
        v1160: 0_i64,
        v1161: 0_i64,
        v1163: 0_i64,
        v1164: 0_i64,
        v1165: 0_i64,
        v1166: 0_i64,
        v1167: 0_i64,
        v1168: 0_i64,
        v1169: 0_i128,
        v117: 0_u64,
        v1170: 0_i128,
        v1171: 0_i128,
        v1172: 0_i128,
        v1173: 0_i64,
        v1174: 0_i32,
        v1175: 0_i64,
        v118: 0_i128,
        v12: 0_u64,
        v120: 0_i64,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_u8,
        v125: 0_i32,
        v126: false,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_u64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_u32,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i128,
        v147: 0_u64,
        v148: 0_i64,
        v149: 0_i64,
        v150: 0_i64,
        v151: false,
        v152: 0_i64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_u64,
        v159: 0_i8,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_u64,
        v166: 0_u64,
        v167: 0_u64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i128,
        v177: 0_i64,
        v179: 0_i64,
        v18: 0_i128,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i128,
        v183: 0_i64,
        v186: 0_i8,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i32,
        v19: 0_i8,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0.0_f64,
        v196: 0_i64,
        v197: 0.0_f64,
        v198: 0_u64,
        v199: 0_u64,
        v20: 0_i64,
        v200: 0_i64,
        v202: 0.0_f64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_u32,
        v208: 0_u64,
        v209: 0_i64,
        v21: 0_i8,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_u64,
        v213: 0_i128,
        v214: 0.0_f64,
        v215: 0_u64,
        v216: 0.0_f64,
        v217: 0_i64,
        v218: 0_i128,
        v219: 0_i64,
        v22: 0_u8,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_u32,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_i128,
        v227: 0_i128,
        v228: 0_u64,
        v229: 0_i128,
        v23: 0_i32,
        v230: 0_i64,
        v231: 0_u64,
        v232: 0_u64,
        v233: 0_i64,
        v234: 0_u64,
        v235: 0_i64,
        v236: 0_u64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i32,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_u64,
        v245: 0_u32,
        v246: 0_i32,
        v247: 0_i16,
        v248: 0.0_f64,
        v249: 0_u64,
        v25: 0_u32,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_u32,
        v254: 0_i32,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_u64,
        v259: 0_u64,
        v26: 0_u32,
        v260: 0_u64,
        v261: 0_u64,
        v262: 0_u64,
        v263: 0.0_f64,
        v264: 0_i128,
        v265: 0.0_f64,
        v266: 0.0_f64,
        v267: 0_i64,
        v268: 0_i128,
        v269: 0_i128,
        v27: 0_i64,
        v270: 0_i32,
        v271: 0_i32,
        v272: 0_i8,
        v273: 0_i8,
        v274: 0.0_f64,
        v275: 0_i128,
        v276: 0_i8,
        v277: false,
        v278: 0_i128,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_u64,
        v281: 0.0_f64,
        v282: 0_i64,
        v283: 0_i128,
        v284: 0_u64,
        v285: 0.0_f64,
        v286: 0.0_f64,
        v287: 0_i64,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0_u32,
        v293: 0_u64,
        v295: 0_i64,
        v296: 0_i128,
        v297: 0_i128,
        v299: 0_u64,
        v3: 0_u64,
        v30: 0_u64,
        v300: 0_i128,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_u64,
        v306: 0_u64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i128,
        v31: 0_i8,
        v310: 0_i128,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i128,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0.0_f64,
        v319: 0_u64,
        v32: 0_u64,
        v320: 0_u64,
        v323: 0_i8,
        v324: 0_i64,
        v326: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_u64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i32,
        v341: 0_i32,
        v342: 0_i32,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_u64,
        v350: 0_i64,
        v351: 0_u64,
        v352: 0_i64,
        v353: 0_u64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_u64,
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
        v370: 0_u64,
        v371: 0_u64,
        v372: 0_u64,
        v373: 0_i64,
        v374: 0_u64,
        v375: 0_i64,
        v376: false,
        v377: 0_u64,
        v378: 0_i64,
        v379: 0_i8,
        v38: 0_i128,
        v380: 0_i8,
        v381: 0_i8,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_u64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_u64,
        v39: 0_i128,
        v390: 0_u64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_u32,
        v398: 0_i64,
        v399: false,
        v4: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_u64,
        v403: 0_i128,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_u32,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_u64,
        v410: 0_i128,
        v411: 0_i32,
        v412: 0_u8,
        v413: 0_i64,
        v414: 0_u64,
        v415: 0_u64,
        v416: 0_u32,
        v417: 0_u64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i128,
        v420: 0_i32,
        v421: 0_i32,
        v422: 0_i32,
        v423: 0_i32,
        v424: 0_i64,
        v425: 0_u32,
        v426: 0_i128,
        v427: 0_i64,
        v428: 0_u32,
        v429: 0_u64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i128,
        v433: 0_i128,
        v435: 0_u64,
        v436: 0_i128,
        v438: 0_u8,
        v439: 0_i64,
        v44: 0_u64,
        v440: 0_u32,
        v441: 0_i64,
        v442: 0_u64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i128,
        v446: 0_i128,
        v448: 0_u64,
        v449: 0_i128,
        v451: 0_u64,
        v452: 0_i64,
        v454: 0_i64,
        v455: 0_u64,
        v457: 0_i64,
        v458: 0_u64,
        v46: 0_u64,
        v460: 0_i64,
        v461: 0_u64,
        v463: 0_i64,
        v464: 0_u64,
        v465: 0_u32,
        v466: 0_u64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_u64,
        v470: 0_i128,
        v471: 0_i128,
        v473: 0_u64,
        v474: 0_i128,
        v475: 0_i128,
        v477: false,
        v478: 0_i64,
        v479: 0_u64,
        v48: 0_i128,
        v480: 0_u64,
        v481: 0_u64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_u64,
        v487: 0_u64,
        v488: 0_u64,
        v489: 0_i32,
        v490: 0_i64,
        v491: 0_u64,
        v492: 0_i64,
        v493: 0_i32,
        v494: false,
        v495: 0.0_f64,
        v496: 0_i32,
        v497: 0_i64,
        v498: 0.0_f64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i8,
        v504: 0_u32,
        v505: 0_u64,
        v507: 0_i128,
        v508: 0_i128,
        v509: 0_u64,
        v511: 0_i64,
        v512: 0.0_f64,
        v513: 0.0_f32,
        v514: 0.0_f32,
        v515: 0.0_f32,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_u64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i32,
        v522: 0_i32,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_u64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i8,
        v529: 0_i64,
        v53: 0_u64,
        v530: 0_u64,
        v531: 0_i64,
        v532: 0_i128,
        v533: 0_i64,
        v534: 0_u64,
        v535: 0_i64,
        v536: 0_i128,
        v537: 0_i64,
        v538: 0_i128,
        v539: 0_i128,
        v54: 0_i64,
        v540: 0_i128,
        v541: 0_i128,
        v542: 0_i128,
        v543: 0_i128,
        v544: 0.0_f32,
        v545: 0.0_f32,
        v546: 0_i128,
        v547: 0.0_f32,
        v548: 0.0_f32,
        v549: 0_i128,
        v55: 0_i64,
        v550: 0_i128,
        v551: 0_i128,
        v552: 0.0_f64,
        v553: 0_i64,
        v554: 0_i32,
        v555: 0_i64,
        v556: 0_u32,
        v557: 0_u32,
        v558: 0_u64,
        v559: 0_i32,
        v56: 0_u64,
        v560: 0_i16,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_u32,
        v564: 0_i32,
        v565: 0_i16,
        v566: 0_i64,
        v567: 0.0_f32,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0.0_f32,
        v571: 0_i64,
        v572: 0_u64,
        v573: 0_u64,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_u64,
        v577: 0_u64,
        v578: 0_u32,
        v579: 0_u64,
        v58: 0_i32,
        v580: 0_u64,
        v581: 0_u64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_u64,
        v585: 0_u64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_u64,
        v590: 0_i16,
        v591: 0_i64,
        v592: 0_u64,
        v593: 0_u8,
        v594: 0_u64,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0.0_f64,
        v598: 0.0_f64,
        v599: 0.0_f64,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0.0_f32,
        v601: 0_u64,
        v602: 0_u64,
        v603: 0_u64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i8,
        v609: 0_u64,
        v61: 0_u64,
        v610: 0_i8,
        v611: 0_u64,
        v612: false,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_u64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_u32,
        v619: 0_u64,
        v620: 0_u64,
        v621: 0_i8,
        v622: 0_i8,
        v623: 0_i64,
        v624: 0_u64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_u64,
        v63: 0_i64,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: false,
        v636: 0_u32,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_u64,
        v64: 0_i64,
        v640: 0_u64,
        v641: 0_i64,
        v642: 0.0_f64,
        v643: 0.0_f32,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_u64,
        v647: 0_u64,
        v648: 0.0_f64,
        v649: 0_i64,
        v65: 0_i128,
        v650: 0.0_f32,
        v651: 0.0_f64,
        v652: 0.0_f32,
        v653: 0.0_f32,
        v654: 0_i64,
        v655: 0.0_f32,
        v656: 0_i64,
        v657: 0_i64,
        v658: 0.0_f64,
        v659: 0.0_f64,
        v66: 0_i128,
        v660: 0.0_f64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_u64,
        v665: 0_u64,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_u64,
        v669: 0_u64,
        v670: 0_u64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_u64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0.0_f32,
        v68: 0_u64,
        v680: 0.0_f32,
        v681: 0.0_f32,
        v682: 0_i128,
        v683: 0_i128,
        v684: 0_i128,
        v685: 0_i128,
        v686: 0_i128,
        v687: 0_i128,
        v688: 0_i128,
        v689: 0_i128,
        v69: 0_i128,
        v690: 0_i128,
        v691: 0_i128,
        v692: 0_i128,
        v693: 0_i128,
        v694: 0_i128,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_i64,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: false,
        v704: 0_i64,
        v705: 0_u64,
        v706: 0_i64,
        v707: 0_i8,
        v708: false,
        v709: 0_u64,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0.0_f32,
        v712: 0.0_f32,
        v713: 0.0_f32,
        v714: 0_i128,
        v715: 0_i128,
        v716: 0_i128,
        v717: 0_i128,
        v718: 0_i128,
        v719: 0_i128,
        v72: 0_u32,
        v720: 0_i128,
        v721: 0_i128,
        v722: 0_i128,
        v723: 0_i128,
        v724: 0_i128,
        v725: 0_i128,
        v726: 0_i128,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i64,
        v730: 0_i64,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i64,
        v734: 0_u64,
        v735: 0_u64,
        v736: 0_i64,
        v737: 0_i64,
        v738: 0_i64,
        v739: 0_u64,
        v74: 0_u64,
        v740: 0_i64,
        v741: 0_i64,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_i64,
        v745: 0_i64,
        v746: 0_i64,
        v747: 0_u32,
        v748: 0_u32,
        v749: 0_i64,
        v750: 0_i64,
        v751: 0_i128,
        v752: 0.0_f32,
        v753: 0_i128,
        v754: 0_i64,
        v755: 0_i64,
        v756: 0_i64,
        v757: 0_i64,
        v758: 0_u64,
        v76: 0_u64,
        v760: 0_i64,
        v761: 0_u64,
        v762: 0_u64,
        v764: 0_i64,
        v765: 0_u64,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_i64,
        v77: 0_i64,
        v770: 0_u64,
        v771: 0_i64,
        v772: 0_i64,
        v773: 0_i64,
        v774: 0_i64,
        v775: 0_i64,
        v776: 0_u64,
        v777: 0_i64,
        v779: 0_i128,
        v78: 0_i128,
        v780: 0_i128,
        v782: 0_u64,
        v783: 0_i128,
        v785: 0_i64,
        v786: 0_i64,
        v787: 0_u64,
        v788: 0_i32,
        v789: 0_i64,
        v79: 0_i128,
        v790: 0_u32,
        v791: 0_u64,
        v793: 0_i128,
        v794: 0_i128,
        v795: 0_i64,
        v796: 0_i64,
        v797: 0_i64,
        v798: 0_u64,
        v799: 0_i128,
        v80: 0_i64,
        v800: 0_i64,
        v801: 0_i64,
        v802: 0_i64,
        v803: 0_u64,
        v804: 0_i64,
        v805: 0_u64,
        v806: 0_u64,
        v808: 0_i128,
        v809: 0_i128,
        v81: 0_i64,
        v811: 0_u64,
        v812: 0_i128,
        v814: 0_i64,
        v815: 0_i64,
        v816: 0.0_f32,
        v817: 0_i64,
        v818: 0_i64,
        v819: 0_i64,
        v82: 0_i128,
        v820: 0_i64,
        v821: 0_u64,
        v822: 0_u64,
        v823: 0_i64,
        v824: 0_i32,
        v825: 0_i64,
        v826: 0_i64,
        v827: 0_i64,
        v828: 0.0_f32,
        v829: 0.0_f32,
        v83: 0_u32,
        v830: 0.0_f32,
        v831: 0.0_f32,
        v832: 0.0_f32,
        v833: 0.0_f32,
        v834: 0.0_f32,
        v835: 0_i128,
        v836: 0_i128,
        v837: 0.0_f32,
        v838: 0.0_f32,
        v839: 0_i128,
        v84: 0_u64,
        v840: 0_i128,
        v841: 0_i128,
        v842: 0_i128,
        v843: 0.0_f32,
        v844: 0_i128,
        v845: 0_i128,
        v846: 0_i128,
        v847: 0_i128,
        v848: 0_i128,
        v849: 0_i128,
        v850: 0_i128,
        v851: 0.0_f32,
        v852: 0_i128,
        v853: 0_i128,
        v854: 0_i128,
        v855: 0_i128,
        v856: 0_i64,
        v857: 0_i64,
        v858: 0_i64,
        v859: 0_i64,
        v86: 0.0_f64,
        v860: 0_i64,
        v861: 0.0_f32,
        v862: 0.0_f32,
        v863: 0.0_f32,
        v864: 0.0_f32,
        v865: 0.0_f32,
        v866: 0.0_f32,
        v867: 0.0_f32,
        v868: 0.0_f32,
        v869: 0.0_f32,
        v870: 0.0_f32,
        v871: 0.0_f32,
        v872: 0.0_f32,
        v873: 0.0_f32,
        v874: 0.0_f32,
        v875: 0.0_f32,
        v876: 0.0_f64,
        v877: 0.0_f64,
        v878: 0.0_f32,
        v879: 0_i64,
        v88: 0_i8,
        v880: 0_i64,
        v882: 0_i64,
        v883: 0_i128,
        v885: 0_i64,
        v886: 0_i64,
        v887: 0_i128,
        v888: 0.0_f32,
        v889: 0_i128,
        v89: 0_i64,
        v890: 0.0_f32,
        v891: 0_i128,
        v892: 0_i128,
        v893: 0_i128,
        v894: 0_i128,
        v895: 0_i128,
        v896: 0.0_f32,
        v897: 0.0_f32,
        v898: 0.0_f32,
        v899: 0_i128,
        v9: 0_i64,
        v90: 0_i64,
        v900: 0_i128,
        v901: 0_i128,
        v902: 0_i128,
        v903: 0_i128,
        v904: 0_i128,
        v905: 0_i128,
        v906: 0_i128,
        v907: 0_i128,
        v908: 0_i128,
        v909: 0_i128,
        v91: 0_i64,
        v910: 0_i128,
        v911: 0_i128,
        v912: 0_i128,
        v913: 0_i128,
        v914: 0.0_f64,
        v915: 0_i64,
        v916: 0_i64,
        v917: 0_i64,
        v918: 0_i64,
        v919: 0.0_f32,
        v92: 0_i64,
        v920: 0_i64,
        v921: 0_i64,
        v922: 0_i16,
        v923: 0_i64,
        v924: 0_i64,
        v926: 0_i32,
        v927: 0_i64,
        v928: 0_i64,
        v929: 0_i128,
        v93: 0_i64,
        v930: 0_i64,
        v931: 0_i64,
        v932: 0_i64,
        v933: 0_i32,
        v934: 0_i64,
        v935: 0_i32,
        v936: 0_i64,
        v937: 0_i64,
        v938: 0_i64,
        v939: 0_i64,
        v94: 0_i8,
        v940: 0_i64,
        v941: 0_u64,
        v942: 0_i64,
        v943: 0_i64,
        v944: 0_i64,
        v945: 0_i32,
        v948: 0_i64,
        v949: 0_i128,
        v95: 0_i8,
        v950: 0_i128,
        v951: 0_u64,
        v952: 0_i128,
        v954: 0_u64,
        v955: 0_u64,
        v956: 0_i64,
        v957: 0_i128,
        v958: 0_i64,
        v959: 0_i64,
        v96: 0_i64,
        v960: 0_i128,
        v961: 0_i64,
        v962: 0_i64,
        v963: 0_u64,
        v964: 0_i64,
        v965: 0_u64,
        v966: 0_u64,
        v967: 0_u64,
        v968: 0_u64,
        v969: 0_i64,
        v97: 0_i64,
        v970: 0_u64,
        v971: 0_i64,
        v972: 0_i64,
        v973: 0_i64,
        v974: 0_i64,
        v975: 0_i64,
        v976: 0_i64,
        v977: 0_i64,
        v978: 0_i64,
        v979: 0_i64,
        v98: 0_i64,
        v980: 0_i64,
        v981: 0_i64,
        v982: 0_i64,
        v983: 0_i64,
        v984: 0_i64,
        v985: 0_i64,
        v986: 0_i64,
        v987: 0_i64,
        v988: 0_u64,
        v989: 0_i128,
        v99: 0_i64,
        v990: 0_i128,
        v991: 0_i8,
        v992: 0_u64,
        v993: 0_i64,
        v994: 0_u64,
        v995: 0_u64,
        v996: 0_i64,
        v997: 0_i64,
        v998: 0_u64,
        v999: 0_i128,
        x: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_713380_part0(&mut l, _pc),
            1 => sub_713380_part1(&mut l, _pc),
            2 => sub_713380_part2(&mut l, _pc),
            3 => sub_713380_part3(&mut l, _pc),
            4 => sub_713380_part4(&mut l, _pc),
            5 => sub_713380_part5(&mut l, _pc),
            6 => sub_713380_part6(&mut l, _pc),
            7 => sub_713380_part7(&mut l, _pc),
            8 => sub_713380_part8(&mut l, _pc),
            9 => sub_713380_part9(&mut l, _pc),
            10 => sub_713380_part10(&mut l, _pc),
            11 => sub_713380_part11(&mut l, _pc),
            12 => sub_713380_part12(&mut l, _pc),
            13 => sub_713380_part13(&mut l, _pc),
            14 => sub_713380_part14(&mut l, _pc),
            15 => sub_713380_part15(&mut l, _pc),
            16 => sub_713380_part16(&mut l, _pc),
            17 => sub_713380_part17(&mut l, _pc),
            18 => sub_713380_part18(&mut l, _pc),
            19 => sub_713380_part19(&mut l, _pc),
            20 => sub_713380_part20(&mut l, _pc),
            21 => sub_713380_part21(&mut l, _pc),
            22 => sub_713380_part22(&mut l, _pc),
            23 => sub_713380_part23(&mut l, _pc),
            24 => sub_713380_part24(&mut l, _pc),
            25 => sub_713380_part25(&mut l, _pc),
            26 => sub_713380_part26(&mut l, _pc),
            27 => sub_713380_part27(&mut l, _pc),
            28 => sub_713380_part28(&mut l, _pc),
            29 => sub_713380_part29(&mut l, _pc),
            30 => sub_713380_part30(&mut l, _pc),
            31 => sub_713380_part31(&mut l, _pc),
            32 => sub_713380_part32(&mut l, _pc),
            33 => sub_713380_part33(&mut l, _pc),
            34 => sub_713380_part34(&mut l, _pc),
            35 => sub_713380_part35(&mut l, _pc),
            36 => sub_713380_part36(&mut l, _pc),
            37 => sub_713380_part37(&mut l, _pc),
            38 => sub_713380_part38(&mut l, _pc),
            39 => sub_713380_part39(&mut l, _pc),
            40 => sub_713380_part40(&mut l, _pc),
            41 => sub_713380_part41(&mut l, _pc),
            42 => sub_713380_part42(&mut l, _pc),
            43 => sub_713380_part43(&mut l, _pc),
            44 => sub_713380_part44(&mut l, _pc),
            45 => sub_713380_part45(&mut l, _pc),
            46 => sub_713380_part46(&mut l, _pc),
            47 => sub_713380_part47(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
