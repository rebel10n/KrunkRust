// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/native.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1792 | chunks=45
#[allow(dead_code)]
struct Locals2B43C0 {
    a1: u64,
    a2: i64,
    a3: i64,
    i: i64,
    ii: i64,
    j: i64,
    k: i64,
    m: i64,
    n: i64,
    p_dest: i64,
    ptr: i64,
    si128: i128,
    src: i64,
    v10: i16,
    v100: i64,
    v101: u64,
    v102: i128,
    v104: i64,
    v105: i32,
    v106: i64,
    v108: i128,
    v11: i16,
    v110: i32,
    v111: i128,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i128,
    v118: i64,
    v119: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i128,
    v124: i128,
    v126: i64,
    v127: i128,
    v128: i16,
    v129: i64,
    v130: i32,
    v131: i16,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i128,
    v138: i8,
    v139: u64,
    v14: i64,
    v140: i64,
    v141: u64,
    v142: u64,
    v143: i64,
    v144: i64,
    v145: u64,
    v146: i64,
    v147: u64,
    v148: u64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: u64,
    v152: i64,
    v153: i16,
    v154: i16,
    v155: i8,
    v156: u64,
    v157: i64,
    v158: u64,
    v159: u64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: u64,
    v163: i64,
    v164: u64,
    v165: u64,
    v166: i64,
    v167: i64,
    v168: u64,
    v169: u64,
    v17: u32,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i128,
    v178: i64,
    v179: i64,
    v18: u16,
    v180: i64,
    v181: i128,
    v183: u32,
    v184: i32,
    v185: i64,
    v186: i32,
    v187: i64,
    v188: i32,
    v189: i8,
    v19: u32,
    v190: i8,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i128,
    v197: u32,
    v198: i32,
    v199: u64,
    v200: i64,
    v201: u64,
    v202: u64,
    v203: i64,
    v204: i64,
    v205: u64,
    v206: i64,
    v207: u64,
    v208: i8,
    v209: u64,
    v210: i64,
    v211: i64,
    v212: u64,
    v213: i64,
    v214: u64,
    v215: u64,
    v216: i64,
    v217: i64,
    v218: u64,
    v219: i64,
    v22: i128,
    v220: u64,
    v221: u64,
    v222: i64,
    v223: i64,
    v224: u64,
    v225: i64,
    v226: u64,
    v227: i8,
    v228: u64,
    v229: i64,
    v23: f64,
    v230: i64,
    v231: u64,
    v232: i64,
    v233: u64,
    v234: u64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i128,
    v243: i64,
    v244: i32,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i128,
    v250: i128,
    v251: u64,
    v252: u64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i32,
    v257: i64,
    v258: i128,
    v259: f32,
    v26: i128,
    v260: f32,
    v261: i64,
    v262: i64,
    v263: i16,
    v264: i64,
    v266: i64,
    v267: i128,
    v268: i64,
    v269: i64,
    v27: u64,
    v270: i64,
    v271: i128,
    v272: f32,
    v273: f32,
    v274: f32,
    v275: i32,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i32,
    v28: f64,
    v280: i64,
    v281: i128,
    v282: f32,
    v283: f32,
    v284: f32,
    v285: i32,
    v286: f32,
    v287: i64,
    v288: f32,
    v289: f32,
    v29: f32,
    v290: i64,
    v291: i32,
    v292: i32,
    v293: i64,
    v294: f32,
    v295: f32,
    v296: f32,
    v297: f32,
    v298: i64,
    v299: i32,
    v30: u64,
    v300: i64,
    v301: f32,
    v302: i32,
    v303: u64,
    v304: i64,
    v305: u64,
    v306: u64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i32,
    v310: f32,
    v311: i64,
    v312: i32,
    v313: i64,
    v314: i32,
    v315: i64,
    v316: i32,
    v317: i64,
    v318: i32,
    v319: i64,
    v32: i32,
    v320: i32,
    v321: i64,
    v322: i32,
    v323: i64,
    v324: i32,
    v325: i64,
    v326: i32,
    v327: i64,
    v328: i32,
    v329: i64,
    v330: i64,
    v331: i128,
    v334: i128,
    v337: i32,
    v338: u32,
    v339: u32,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: u64,
    v343: i128,
    v344: i128,
    v345: i8,
    v346: i64,
    v347: i64,
    v348: i64,
    v35: i64,
    v350: u64,
    v351: u64,
    v352: u64,
    v353: u64,
    v354: i64,
    v355: u64,
    v356: u32,
    v357: i64,
    v358: i64,
    v359: i8,
    v362: i64,
    v363: i8,
    v365: i128,
    v367: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i8,
    v372: i32,
    v373: u32,
    v374: i32,
    v375: i64,
    v376: i64,
    v378: i64,
    v379: i128,
    v380: u32,
    v381: u32,
    v382: i64,
    v383: i64,
    v384: i128,
    v385: i128,
    v386: i64,
    v387: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i128,
    v392: i64,
    v393: i128,
    v394: i64,
    v396: i64,
    v398: i128,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i128,
    v401: i64,
    v403: i64,
    v405: i128,
    v406: i64,
    v407: i128,
    v408: i128,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: u64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: f32,
    v417: f32,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v426: i64,
    v427: i128,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i32,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: u32,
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
    v448: i32,
    v449: u64,
    v450: u64,
    v451: u64,
    v452: i64,
    v453: u64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: u64,
    v458: i64,
    v459: u64,
    v46: i64,
    v460: i64,
    v461: u64,
    v462: i32,
    v463: u64,
    v464: i64,
    v465: u64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: u64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: u64,
    v476: i128,
    v477: i128,
    v478: i128,
    v479: i128,
    v48: u16,
    v480: i8,
    v481: i128,
    v482: i128,
    v483: i128,
    v484: i64,
    v485: u64,
    v486: i64,
    v487: u32,
    v488: i8,
    v489: i8,
    v49: i64,
    v490: i8,
    v491: i32,
    v492: i8,
    v493: u64,
    v494: i64,
    v495: u64,
    v496: i64,
    v497: i64,
    v498: i8,
    v499: i128,
    v50: i64,
    v500: i128,
    v501: i128,
    v502: i128,
    v503: i64,
    v504: i8,
    v505: u64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: u64,
    v51: i64,
    v510: i32,
    v511: i8,
    v512: u32,
    v513: i64,
    v514: u32,
    v515: u32,
    v516: i64,
    v517: i64,
    v518: i8,
    v519: u32,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i128,
    v524: i128,
    v525: i128,
    v527: i128,
    v528: u32,
    v529: u32,
    v53: i64,
    v530: u32,
    v531: i8,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: u64,
    v537: i64,
    v538: i8,
    v539: f32,
    v54: i64,
    v540: i128,
    v541: i8,
    v542: i128,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i8,
    v548: f64,
    v549: i32,
    v55: i64,
    v550: f64,
    v551: f64,
    v552: f64,
    v553: f64,
    v554: i128,
    v555: f64,
    v556: f32,
    v557: i8,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i128,
    v563: i128,
    v564: i128,
    v565: i64,
    v566: i64,
    v567: i8,
    v568: i64,
    v569: i64,
    v57: i64,
    v570: i64,
    v571: i32,
    v572: u64,
    v573: i64,
    v574: i32,
    v575: i64,
    v576: u32,
    v577: u64,
    v578: i64,
    v579: u64,
    v58: u64,
    v580: u64,
    v581: i32,
    v582: i64,
    v583: i8,
    v584: i64,
    v585: i64,
    v586: i8,
    v587: f64,
    v588: f64,
    v589: i32,
    v59: i64,
    v590: i32,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: u32,
    v596: i64,
    v597: u32,
    v598: i64,
    v599: i32,
    v6: i64,
    v60: i64,
    v600: i64,
    v601: i64,
    v602: i64,
    v603: i64,
    v604: u64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: f64,
    v609: i64,
    v61: i64,
    v610: u64,
    v611: i32,
    v612: i128,
    v613: i32,
    v614: i64,
    v615: u32,
    v616: u32,
    v617: i8,
    v618: i32,
    v619: i32,
    v62: u64,
    v620: i8,
    v621: i32,
    v622: u32,
    v623: u32,
    v624: i8,
    v625: i32,
    v626: i8,
    v627: i32,
    v628: i64,
    v629: u32,
    v63: i128,
    v630: i8,
    v631: i32,
    v632: i8,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: bool,
    v638: u32,
    v639: bool,
    v640: u64,
    v641: u8,
    v642: u64,
    v643: i32,
    v644: u64,
    v645: i32,
    v646: u32,
    v647: u32,
    v648: i128,
    v649: i128,
    v65: i64,
    v650: i128,
    v651: i128,
    v653: u64,
    v654: i128,
    v655: i128,
    v656: i128,
    v657: u64,
    v658: i64,
    v659: u64,
    v66: i32,
    v660: i64,
    v661: u64,
    v662: i64,
    v663: i64,
    v664: i64,
    v665: i64,
    v666: i64,
    v667: u64,
    v668: u64,
    v669: u64,
    v67: bool,
    v670: u64,
    v671: u64,
    v672: u64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i8,
    v684: i64,
    v685: i64,
    v686: i64,
    v687: i16,
    v688: i8,
    v689: i64,
    v69: i64,
    v690: i8,
    v691: i128,
    v692: i64,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: i64,
    v698: i64,
    v699: i64,
    v7: u64,
    v70: u64,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i128,
    v704: i64,
    v705: i128,
    v707: i64,
    v708: i128,
    v709: f64,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: u32,
    v714: i64,
    v715: u64,
    v716: u64,
    v717: i64,
    v719: i64,
    v72: i64,
    v720: u32,
    v721: u32,
    v722: i64,
    v723: i64,
    v724: i64,
    v725: u32,
    v726: bool,
    v727: i32,
    v728: i64,
    v73: i32,
    v730: i64,
    v731: i32,
    v732: i64,
    v733: i64,
    v734: i64,
    v735: i64,
    v736: i128,
    v737: i64,
    v738: i64,
    v739: i64,
    v74: i64,
    v740: i64,
    v741: i64,
    v742: i64,
    v743: i64,
    v744: u32,
    v745: u64,
    v746: i8,
    v747: i8,
    v748: i64,
    v749: u16,
    v750: u16,
    v751: i32,
    v752: u64,
    v753: i64,
    v754: i32,
    v755: u64,
    v756: f64,
    v757: f32,
    v758: f32,
    v759: f32,
    v760: f32,
    v761: f32,
    v762: i64,
    v763: i64,
    v764: u32,
    v765: u32,
    v766: u32,
    v767: i64,
    v768: i64,
    v769: u64,
    v77: u64,
    v770: f64,
    v771: u32,
    v772: i64,
    v773: f64,
    v774: i64,
    v775: i64,
    v776: i64,
    v777: f32,
    v778: i64,
    v779: i64,
    v78: i32,
    v780: i64,
    v781: i64,
    v782: i64,
    v783: i64,
    v784: i64,
    v785: i64,
    v786: u64,
    v787: i64,
    v788: u16,
    v789: i64,
    v79: i64,
    v790: i8,
    v791: i8,
    v792: i8,
    v793: i64,
    v794: i64,
    v795: i64,
    v796: i64,
    v797: u64,
    v798: bool,
    v799: f64,
    v8: u16,
    v80: i64,
    v800: i64,
    v801: i64,
    v802: i64,
    v803: i64,
    v804: i64,
    v805: i64,
    v806: i64,
    v807: u32,
    v808: i64,
    v809: i64,
    v81: i32,
    v810: u64,
    v811: i8,
    v812: i8,
    v813: i8,
    v814: i64,
    v815: f64,
    v816: i32,
    v817: i64,
    v818: i64,
    v819: i64,
    v82: i64,
    v820: i64,
    v821: f64,
    v822: i64,
    v823: i64,
    v824: i64,
    v825: i64,
    v826: f32,
    v827: i32,
    v828: i64,
    v829: u32,
    v83: i64,
    v830: i64,
    v831: i64,
    v832: i64,
    v833: i64,
    v834: i64,
    v835: i32,
    v836: i64,
    v837: u8,
    v838: i8,
    v839: i8,
    v84: i64,
    v840: i32,
    v841: i32,
    v842: i64,
    v843: i32,
    v844: i32,
    v845: u64,
    v846: i16,
    v847: u16,
    v848: f32,
    v849: u16,
    v85: i64,
    v850: u16,
    v851: i32,
    v852: i64,
    v853: i64,
    v854: f32,
    v855: u64,
    v856: i64,
    v858: i128,
    v859: i64,
    v86: u64,
    v860: u16,
    v861: i8,
    v862: i64,
    v863: i32,
    v864: i32,
    v865: u32,
    v866: u32,
    v867: i64,
    v868: i128,
    v869: i128,
    v87: i128,
    v870: i64,
    v871: i64,
    v873: i128,
    v875: i128,
    v877: i128,
    v878: i64,
    v879: i64,
    v880: u64,
    v881: i64,
    v882: i64,
    v883: i64,
    v884: i64,
    v885: i64,
    v886: i64,
    v887: i64,
    v888: i64,
    v889: i32,
    v89: u64,
    v890: i64,
    v891: i64,
    v892: i32,
    v893: i128,
    v894: i32,
    v895: i32,
    v896: i64,
    v897: i64,
    v898: i32,
    v899: i32,
    v9: bool,
    v90: i64,
    v900: i32,
    v901: i8,
    v902: i8,
    v903: i64,
    v904: i64,
    v905: i64,
    v906: i64,
    v907: i128,
    v908: i64,
    v909: i64,
    v91: i64,
    v910: i64,
    v911: i64,
    v912: i128,
    v913: i128,
    v914: i128,
    v915: i128,
    v916: i128,
    v917: i128,
    v918: i128,
    v919: i64,
    v92: i32,
    v921: i128,
    v922: i128,
    v923: i128,
    v924: i128,
    v925: i64,
    v93: u64,
    v94: i64,
    v95: u64,
    v96: i128,
    v98: i64,
    v99: i32,
}

// split-helper 1/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part0(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_298530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2985f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2dd3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2df790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6009c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m512i dest;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v6 = l.a3;
            l.v7 = ((l.a1 as i64) as u64);
            l.v8 = ((l.a2.wrapping_add(68_i64)) as u16);
            l.v9 = ((if ((l.v8 as i64) < 30_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v10 = (((l.v8 as i64).wrapping_sub(30_i64)) as i16);
            l.v11 = (1_i64 as i16);
            return Some(if (!((l.v9 as i64) != 0_i64)) { 1 } else { 2 });
        }
        1 => {
            l.v11 = ((l.v10 as i64) as i16);
            return Some(2);
        }
        2 => {
            return Some(match (l.v11 as i64) {
                0_i64 => 4, /* unrecovered variant at 0x2b43c0 */
                8_i64 => 5, /* unrecovered variant at 0x2b43c0 */
                1_i64 => 7, /* unrecovered variant at 0x2b43c0 */
                2_i64 => 142, /* unrecovered variant at 0x2b43c0 */
                3_i64 => 149, /* unrecovered variant at 0x2b43c0 */
                4_i64 => 155, /* unrecovered variant at 0x2b43c0 */
                5_i64 => 157, /* unrecovered variant at 0x2b43c0 */
                6_i64 => 479, /* unrecovered variant at 0x2b43c0 */
                7_i64 => 1771, /* unrecovered variant at 0x2b43c0 */
                _ => 1791, /* unrecovered default arm at 0x2b43c0 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return None;
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v14 = (l.a2.wrapping_add(1_i64));
            let _ = memcpy(&[0_i64, (l.a2.wrapping_add(1_i64)), 136_i64]);
            l.v16 = (((((l.v16 as i64) >> 16) << 16) | (((l.v860 as i64) as u16) as i64)));
            return Some(if ((0_i64.wrapping_add((l.v7 as i64))) == 0_i64) { 8 } else { 11 });
        }
        8 => {
            l.v17 = (((l.v860 as i64).wrapping_sub(2_i64)) as u32);
            return Some(9);
        }
        9 => {
            l.v47 = l.a2;
            return Some(25);
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = ((((((l.v17 as i64) as u64) >> 16) as u16) as i64), 0_i64);
            l.v17 = ((((((l.v17 as i64) >> 16) << 16) | ((((l.v860 as i64).wrapping_sub(2_i64)) as u16) as i64))) as u32);
            l.v18 = (9_i64 as u16);
            return Some(if ((l.v860 as i64) >= 2_i64) { 12 } else { 13 });
        }
        12 => {
            l.v18 = (((l.v860 as i64).wrapping_sub(2_i64)) as u16);
            return Some(13);
        }
        13 => {
            return Some(if ((l.v18 as i64) > 23_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(9);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v19 = ((l.v18 as i64) as u32);
            let _ = (0_i64, 0_i64);
            return Some(if (_bittest(&[0_i64, (l.v19 as i64)]) != 0_i64) { 17 } else { 20 });
        }
        17 => {
            l.p_dest = l.v14;
            return Some(18);
        }
        18 => {
            let _ = sub_298530(&[l.p_dest]);
            return None;
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((l.v19 as i64) == 9_i64) { 21 } else { 23 });
        }
        21 => {
            let _ = sub_2985f0(&[l.v14]);
            return None;
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v47 = l.a2;
            return Some(if ((l.v19 as i64) != 11_i64) { 24 } else { 129 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v48 = (9_i64 as u16);
            l.v49 = 9_i64;
            return Some(if ((l.v860 as i64) >= 2_i64) { 26 } else { 27 });
        }
        26 => {
            l.v49 = (l.v17 as i64);
            return Some(27);
        }
        27 => {
            return Some(if (l.v49 <= 16_i64) { 28 } else { 33 });
        }
        28 => {
            l.v49 = l.v49;
            l.v15 = 98816_i64;
            return Some(if (_bittest(&[l.v15, l.v49]) != 0_i64) { 29 } else { 32 });
        }
        29 => {
            let _ = sub_6009c0(&[l.ptr, ((l.v7 as i64).wrapping_add(88856_i64))]);
            return Some(if (l.ptr == 1_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = ((l.src.wrapping_add(8_i64)), _mm_unpacklo_pd(&[((l.v7 as i64).wrapping_add(89336_i64)), _mm_cvtpd_ps(&[(l.ptr.wrapping_add(8_i64))])]));
            let _ = (l.src, -9223372036854775806_i64);
            let _ = sub_2cd620(&[(l.v7 as i64), l.src]);
            return Some(31);
        }
        31 => {
            l.v17 = ((((((l.v17 as i64) >> 16) << 16) | (((l.v16.wrapping_sub(2_i64)) as u16) as i64))) as u32);
            l.v47 = l.a2;
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if (l.v16 >= 2_i64) { 34 } else { 35 });
        }
        34 => {
            l.v48 = ((l.v17 as i64) as u16);
            return Some(35);
        }
        35 => {
            l.v50 = ((l.v48 as i64).wrapping_sub(1_i64));
            return Some(match (l.v48 as i64) {
                1_i64 => 37, /* unrecovered variant at 0x2b43c0 */
                24_i64 => 38, /* unrecovered variant at 0x2b43c0 */
                2_i64 => 40, /* unrecovered variant at 0x2b43c0 */
                3_i64 => 42, /* unrecovered variant at 0x2b43c0 */
                5_i64 => 44, /* unrecovered variant at 0x2b43c0 */
                8_i64 => 50, /* unrecovered variant at 0x2b43c0 */
                9_i64 => 59, /* unrecovered variant at 0x2b43c0 */
                10_i64 => 64, /* unrecovered variant at 0x2b43c0 */
                11_i64 => 66, /* unrecovered variant at 0x2b43c0 */
                12_i64 => 79, /* unrecovered variant at 0x2b43c0 */
                13_i64 => 86, /* unrecovered variant at 0x2b43c0 */
                14_i64 => 88, /* unrecovered variant at 0x2b43c0 */
                15_i64 => 90, /* unrecovered variant at 0x2b43c0 */
                16_i64 => 95, /* unrecovered variant at 0x2b43c0 */
                23_i64 => 97, /* unrecovered variant at 0x2b43c0 */
                26_i64 => 109, /* unrecovered variant at 0x2b43c0 */
                27_i64 => 121, /* unrecovered variant at 0x2b43c0 */
                _ => 125, /* unrecovered default arm at 0x2b43c0 */
            });
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = (((l.v7 as i64).wrapping_add(88496_i64)), sub_18308d0(&[1_i64]));
            let _ = ((0_i64.wrapping_add((l.v7 as i64))), l.v51);
            let _ = sub_2dd3f0(&[(l.v7 as i64), l.v53, l.v51, l.v52]);
            let _ = sub_2df790(&[(l.v7 as i64)]);
            return Some(325);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part1(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2985f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2dd3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ddf00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ddf70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2dfb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2e9ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f2d80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ff370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ffb00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6db370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_2dd3f0(&[(l.v7 as i64), l.v15, l.v49, l.v50]);
            return Some(325);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = sub_2ddf70(&[(l.v7 as i64), l.a3]);
            return Some(325);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v542 = (0_i64 as i128);
            let _ = sub_6db370(&[l.ptr, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), l.v50]);
            return Some(if (l.ptr != -1_i64) { 45 } else { 46 });
        }
        45 => {
            l.v822 = ((l.v7 as i64).wrapping_add(89336_i64));
            l.v546 = sub_2f2d80(&[8_i64, 80_i64, l.v543, l.v544, l.v545]);
            let _ = qmemcpy(&[l.v546, l.ptr, 80_i64]);
            let _ = ((l.src.wrapping_add(40_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(32_i64)), l.v822);
            let _ = ((l.src.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(16_i64)), l.v546);
            let _ = ((l.src.wrapping_add(24_i64)), 1_i64);
            let _ = (l.src, -9223372036854775797_i64);
            let _ = sub_2cd620(&[(l.v7 as i64), l.src]);
            return Some(46);
        }
        46 => {
            return Some(if ((l.v542 as i64) != 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = free(&[((l.v542 as i64).wrapping_add(1_i64))]);
            return Some(48);
        }
        48 => {
            return Some(325);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v567 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = (((l.v7 as i64).wrapping_add(88955_i64)), (0_i64.wrapping_add(0_i64)));
            return Some(if ((l.v567 as i64) != 0_i64) { 51 } else { 54 });
        }
        51 => {
            let _ = sub_2ddf00(&[(l.v7 as i64), l.v15, l.v49, l.v50]);
            l.v568 = ((l.v7 as i64).wrapping_add(89328_i64));
            l.v569 = (l.v568.wrapping_add(16_i64));
            return Some(if (l.v568 == 0_i64) { 52 } else { 53 });
        }
        52 => {
            l.v569 = 0_i64;
            return Some(53);
        }
        53 => {
            let _ = sub_5ffb00(&[((l.v7 as i64).wrapping_add(88856_i64)), l.v569, ((l.v7 as i64).wrapping_add(89364_i64))]);
            return Some(57);
        }
        54 => {
            let _ = sub_5ff370(&[((l.v7 as i64).wrapping_add(88856_i64))]);
            return Some(if (((l.v7 as i64).wrapping_add(89364_i64)) != 0_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_2e9ed0(&[(l.v709 as i64)]);
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = ((l.src.wrapping_add(8_i64)), (l.v567 as i64));
            let _ = (l.src, -9223372036854775795_i64);
            return Some(322);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if ((l.v861 as i64) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = sub_2985f0(&[l.v14]);
            return Some(62);
        }
        61 => {
            let _ = sub_2dfb40(&[(l.v7 as i64), l.v14, l.v49, l.v50]);
            return Some(62);
        }
        62 => {
            return Some(325);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = (((l.v7 as i64).wrapping_add(89372_i64)), ((if (((0_i64.wrapping_add(0_i64)) & 4_i64) != 0_i64) { 1_i64 } else { 0_i64 }) | ((((0_i64.wrapping_add(0_i64)).wrapping_shr((4_i64 as u32))) & 2_i64) | ((((0_i64.wrapping_add(0_i64)).wrapping_shr((6_i64 as u32))) & 4_i64) | ((0_i64.wrapping_add(1_i64)) & 8_i64)))));
            return Some(325);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v566 = 1_i64;
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 0_i64) { 67 } else { 68 });
        }
        67 => {
            l.v566 = ((0_i64.wrapping_add(0_i64)).wrapping_sub(2_i64));
            return Some(68);
        }
        68 => {
            return Some(match l.v566 {
                0_i64 => 70, /* unrecovered variant at 0x2b43c0 */
                3_i64 => 71, /* unrecovered variant at 0x2b43c0 */
                1_i64 => 73, /* unrecovered variant at 0x2b43c0 */
                2_i64 => 75, /* unrecovered variant at 0x2b43c0 */
                _ => 77, /* unrecovered default arm at 0x2b43c0 */
            });
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            let _ = ((0_i64.wrapping_add((l.v7 as i64))), 0_i64);
            return Some(77);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v732 = (0_i64.wrapping_add(5_i64));
            let _ = ((l.src.wrapping_add(8_i64)), (l.v47.wrapping_add(2_i64)));
            l.v67 = ((if ((0_i64.wrapping_add(5_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((0_i64.wrapping_add((l.v7 as i64))), (if ((0_i64.wrapping_add(5_i64)) != 0_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.src.wrapping_add(24_i64)), l.v732);
            let _ = ((l.src.wrapping_add(32_i64)), (if (l.v67 as i64) == 0_i64 { 1_i64 } else { 0_i64 }));
            let _ = (l.src, -9223372036854775800_i64);
            return Some(322);
        }
        74 => {
            return Some(75);
        }
        75 => {
            let _ = ((l.src.wrapping_add(24_i64)), (l.v47.wrapping_add(4_i64)));
            let _ = ((l.src.wrapping_add(8_i64)), (l.v47.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add((l.v7 as i64))), 0_i64);
            let _ = (l.src, -9223372036854775801_i64);
            return Some(322);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(325);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v562 = (0_i64 as i128);
            l.v563 = (_mm_cvtpd_ps(&[_mm_div_pd(&[0_i64, _mm_unpacklo_pd(&[(0_i64.wrapping_add((l.v7 as i64))), (0_i64.wrapping_add((l.v7 as i64)))])])]) as i128);
            l.v564 = (((l.v7 as i64).wrapping_add(89336_i64)) as i128);
            let _ = (((l.v7 as i64).wrapping_add(89336_i64)), ((l.v563 as i64).wrapping_add(0_i64)));
            return Some(if (((l.v7 as i64).wrapping_add(89364_i64)) == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part2(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sin = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d7040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f8810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ffb00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.src.wrapping_add(8_i64)), ((l.v563 as i64).wrapping_add(0_i64)));
            l.v708 = (_mm_sub_ps(&[(l.v563 as i64), (l.v564 as i64)]) as i128);
            let _ = ((l.src.wrapping_add(16_i64)), ((l.v708 as i64).wrapping_add(0_i64)));
            let _ = ((l.src.wrapping_add(20_i64)), (_mm_shuffle_ps(&[(l.v708 as i64), (l.v708 as i64), 85_i64]).wrapping_add(0_i64)));
            let _ = (l.src, -9223372036854775806_i64);
            return Some(322);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v565 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if (l.v565 != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = sub_5f8810(&[((l.v7 as i64).wrapping_add(88856_i64)), (l.v565.wrapping_add(16_i64)), l.v49, l.v50, ((l.v562 as i64).wrapping_add(0_i64)), (_mm_unpackhi_pd(&[(l.v562 as i64), (l.v562 as i64)]).wrapping_add(0_i64)), (l.v564 as i64)]);
            return Some(84);
        }
        84 => {
            return Some(325);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = (l.src, -9223372036854775790_i64);
            return Some(322);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = (l.src, -9223372036854775789_i64);
            return Some(322);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if (((0_i64.wrapping_add(0_i64)) & 1_i64) != 0_i64) { 91 } else { 92 });
        }
        91 => {
            l.v539 = ((0_i64.wrapping_add(2_i64)) as f32);
            l.v540 = (_mm_xor_pd(&[_mm_cvtpd_ps(&[_mm_movelh_ps(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))])]), 0_i64]) as i128);
            l.v541 = (0_i64 as i8);
            return Some(93);
        }
        92 => {
            l.v540 = (_mm_xor_ps(&[_mm_shuffle_ps(&[_mm_movelh_ps(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(4_i64))]), (0_i64.wrapping_add(4_i64)), 226_i64]), 0_i64]) as i128);
            l.v541 = (1_i64 as i8);
            l.v539 = (((0_i64.wrapping_add(2_i64)).wrapping_mul(((120.0_f64).to_bits() as i64))) as f32);
            return Some(93);
        }
        93 => {
            let _ = _mm_storel_ps(&[(l.src.wrapping_add(8_i64)), (l.v540 as i64)]);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), (l.v541 as i64));
            let _ = ((l.src.wrapping_add(20_i64)), (l.v539 as i64));
            let _ = ((l.src.wrapping_add(24_i64)), ((l.v7 as i64).wrapping_add(89336_i64)));
            let _ = (l.src, -9223372036854775803_i64);
            return Some(322);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(301);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v547 = ((0_i64.wrapping_add(60_i64)) as i8);
            l.v548 = ((0_i64.wrapping_add(4_i64)) as f64);
            l.v549 = ((0_i64.wrapping_add(12_i64)) as i32);
            l.v550 = ((0_i64.wrapping_add((l.v7 as i64))) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 98 } else { 106 });
        }
        98 => {
            l.v551 = ((0_i64.wrapping_add(2_i64)) as f64);
            l.v552 = ((0_i64.wrapping_add(3_i64)) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 99 } else { 104 });
        }
        99 => {
            l.v553 = ((0_i64.wrapping_add(1_i64)) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 2_i64) { 100 } else { 103 });
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v556 = ((l.v553 as i64) as f32);
            return Some(107);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v823 = (0_i64.wrapping_add(4_i64));
            l.v799 = ((0_i64.wrapping_add((l.v7 as i64))) as f64);
            l.v554 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v555 = (sin(&[(0_i64.wrapping_add(1_i64))]) as f64);
            l.v552 = (((l.v554 as i64).wrapping_add(1_i64)) as f64);
            l.v550 = ((l.v799 as i64) as f64);
            l.v548 = (l.v823 as f64);
            l.v551 = (({ let _d = (l.v555 as i64); if _d == 0 { 0_i64 } else { (l.v554 as i64).wrapping_div(_d) } }) as f64);
            return Some(104);
        }
        104 => {
            l.v553 = (({ let _d = (l.v552 as i64); if _d == 0 { 0_i64 } else { (l.v551 as i64).wrapping_div(_d) } }) as f64);
            return Some(101);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v556 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(107);
        }
        107 => {
            let _ = ((l.src.wrapping_add(24_i64)), (l.v547 as i64));
            let _ = ((l.src.wrapping_add(8_i64)), (l.v549 as i64));
            let _ = ((l.src.wrapping_add(12_i64)), ({ let _d = (l.v550 as i64); if _d == 0 { 0_i64 } else { (l.v548 as i64).wrapping_div(_d) } }));
            let _ = ((l.src.wrapping_add(20_i64)), (l.v556 as i64));
            let _ = (l.src, -9223372036854775802_i64);
            return Some(127);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v557 = ((0_i64.wrapping_add(0_i64)) as i8);
            let _ = (((l.v7 as i64).wrapping_add(88956_i64)), (0_i64.wrapping_add(0_i64)));
            l.v558 = ((l.v7 as i64).wrapping_add(89328_i64));
            l.v559 = (l.v558.wrapping_add(16_i64));
            return Some(if (l.v558 == 0_i64) { 110 } else { 111 });
        }
        110 => {
            l.v559 = 0_i64;
            return Some(111);
        }
        111 => {
            let _ = sub_5ffb00(&[((l.v7 as i64).wrapping_add(88856_i64)), l.v559, ((l.v7 as i64).wrapping_add(89364_i64))]);
            return Some(if ((0_i64.wrapping_add((l.v7 as i64))) == 0_i64) { 112 } else { 119 });
        }
        112 => {
            let _ = ((l.src.wrapping_add(8_i64)), ((l.v557 as i64) ^ 1_i64));
            let _ = (l.src, -9223372036854775794_i64);
            let _ = sub_2cd620(&[(l.v7 as i64), l.src]);
            return Some(if ((l.v557 as i64) == 0_i64) { 113 } else { 118 });
        }
        113 => {
            let _ = (((l.v7 as i64).wrapping_add(88520_i64)), -1_i64);
            l.v560 = (l.a3.wrapping_add(6_i64));
            return Some(if (l.a3 == 0_i64) { 114 } else { 115 });
        }
        114 => {
            l.v560 = (l.a3.wrapping_add(15_i64));
            return Some(115);
        }
        115 => {
            let _ = (l.v560, 1000000000_i64);
            l.v561 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if (l.v561 != 0_i64) { 116 } else { 117 });
        }
        116 => {
            let _ = sub_2d7040(&[(l.v561.wrapping_add(16_i64))]);
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(325);
        }
        _ => None,
    }
}

// split-helper 4/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part3(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_22c210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cc500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2e0440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6009c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            let _ = sub_6009c0(&[l.ptr, ((l.v7 as i64).wrapping_add(88856_i64))]);
            return Some(if (l.ptr == 1_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = ((l.src.wrapping_add(8_i64)), _mm_unpacklo_pd(&[((l.v7 as i64).wrapping_add(89336_i64)), _mm_cvtpd_ps(&[(l.ptr.wrapping_add(8_i64))])]));
            let _ = (l.src, -9223372036854775806_i64);
            let _ = sub_2cd620(&[(l.v7 as i64), l.src]);
            return Some(123);
        }
        123 => {
            let _ = sub_2e0440(&[(l.v7 as i64), l.a3]);
            return Some(325);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(325);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(322);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v437 = 1_i64;
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 0_i64) { 130 } else { 131 });
        }
        130 => {
            l.v437 = ((0_i64.wrapping_add(0_i64)).wrapping_sub(2_i64));
            return Some(131);
        }
        131 => {
            return Some(if (l.v437 == 1_i64) { 132 } else { 136 });
        }
        132 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 133 } else { 135 });
        }
        133 => {
            l.v438 = (0_i64.wrapping_add(4_i64));
            return Some(138);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(140);
        }
        136 => {
            return Some(if ((l.v437 == 2_i64) && ((0_i64.wrapping_add(1_i64)) != 0_i64)) { 137 } else { 139 });
        }
        137 => {
            l.v438 = (0_i64.wrapping_add(2_i64));
            return Some(138);
        }
        138 => {
            let _ = free(&[l.v438]);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return None;
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(if (((0_i64.wrapping_add((l.a1 as i64))) == 0_i64) && ((l.a2 == 4_i64) && ((((if ((((l.a1 as i64).wrapping_add(88905_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) | ((((l.a1 as i64).wrapping_add(88904_i64)) | ((l.a1 as i64).wrapping_add(88906_i64))) & 1_i64)) != 0_i64) && (((l.a1 as i64).wrapping_add(89364_i64)) != 0_i64)))) { 143 } else { 147 });
        }
        143 => {
            l.v25 = ((l.a2.wrapping_add(1_i64)) as i128);
            return Some(if (((l.a1 as i64).wrapping_add(88880_i64)) == 1_i64) { 144 } else { 145 });
        }
        144 => {
            l.v26 = ((0_i64.wrapping_add((l.a1 as i64))) as i128);
            return Some(146);
        }
        145 => {
            let _ = (((l.a1 as i64).wrapping_add(88880_i64)), 1_i64);
            l.v26 = (0_i64 as i128);
            return Some(146);
        }
        146 => {
            let _ = ((0_i64.wrapping_add((l.a1 as i64))), _mm_add_pd(&[(l.v25 as i64), (l.v26 as i64)]));
            return Some(147);
        }
        147 => {
            return None;
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(if ((0_i64.wrapping_add((l.a1 as i64))) == 1_i64) { 150 } else { 153 });
        }
        150 => {
            l.v22 = (l.a2 as i128);
            l.v23 = ((_mm_cmpunord_sd(&[(l.v22 as i64), (l.v22 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = (((l.a1 as i64).wrapping_add(88328_i64)), (((!(l.v23 as i64)) & fmax(&[((l.a1 as i64).wrapping_add(88328_i64)), ((l.v22 as i64).wrapping_add(0_i64))])) | ((l.v23 as i64) & ((l.a1 as i64).wrapping_add(88328_i64)))));
            l.v24 = ((l.a1 as i64).wrapping_add(88208_i64));
            return Some(if (l.v24 == (0_i64.wrapping_add((l.a1 as i64)))) { 151 } else { 152 });
        }
        151 => {
            l.v821 = (((l.v22 as i64).wrapping_add(0_i64)) as f64);
            let _ = sub_22c210(&[(0_i64.wrapping_add((l.a1 as i64)))]);
            let _ = (((l.v22 as i64).wrapping_add(0_i64)), (l.v821 as i64));
            return Some(152);
        }
        152 => {
            let _ = ((((l.v7 as i64).wrapping_add(88200_i64)).wrapping_add((8_i64.wrapping_mul(l.v24)))), ((l.v22 as i64).wrapping_add(0_i64)));
            let _ = (((l.v7 as i64).wrapping_add(88208_i64)), (l.v24.wrapping_add(1_i64)));
            return Some(153);
        }
        153 => {
            return None;
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = (((l.a1 as i64).wrapping_add(89369_i64)), 1_i64);
            let _ = (l.src, -9223372036854775808_i64);
            let _ = sub_2cc500(&[(l.a1 as i64), l.src]);
            return None;
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if (0_i64 >= 3_i64) { 158 } else { 163 });
        }
        158 => {
            let _ = ((l.src.wrapping_add(48_i64)), 3_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(88_i64)), 37_i64);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 7799660609537_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 159 } else { 160 });
        }
        159 => {
            let _ = (0_i64, 0_i64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part4(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c802a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cc500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d7040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2de560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2df790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_516890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_764c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v39 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 161 } else { 162 });
        }
        161 => {
            l.v39 = 0_i64;
            return Some(162);
        }
        162 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v39, l.src]); 0_i64 });
            return Some(163);
        }
        163 => {
            return Some(if (((l.v7 as i64).wrapping_add(89328_i64)) != 0_i64) { 164 } else { 172 });
        }
        164 => {
            return Some(if (((l.v7 as i64).wrapping_add(89369_i64)) != 0_i64) { 165 } else { 170 });
        }
        165 => {
            let _ = (((l.v7 as i64).wrapping_add(89369_i64)), 0_i64);
            let _ = sub_2df790(&[(l.v7 as i64)]);
            let _ = (l.src, -9223372036854775807_i64);
            let _ = sub_2cc500(&[(l.v7 as i64), l.src]);
            let _ = (((l.v7 as i64).wrapping_add(88520_i64)), -1_i64);
            l.v40 = (l.v6.wrapping_add(6_i64));
            return Some(if (l.v6 == 0_i64) { 166 } else { 167 });
        }
        166 => {
            l.v40 = (l.v6.wrapping_add(15_i64));
            return Some(167);
        }
        167 => {
            let _ = (l.v40, 1000000000_i64);
            l.v41 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if (l.v41 != 0_i64) { 168 } else { 169 });
        }
        168 => {
            let _ = sub_2d7040(&[(l.v41.wrapping_add(16_i64))]);
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return None;
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v54 = -4_i64;
            return Some(if (((l.v7 as i64).wrapping_add(88852_i64)) == 1_i64) { 173 } else { 177 });
        }
        173 => {
            return Some(if ((l.v6 != 0_i64) || ({ let _ = sub_1c802a0(&[l.src, (l.v6.wrapping_add(13_i64))]); (l.src == -1_i64) })) { 174 } else { 175 });
        }
        174 => {
            let _ = (l.ptr, -2_i64);
            return Some(176);
        }
        175 => {
            let _ = qmemcpy(&[l.ptr, l.src, 0_i64]);
            return Some(176);
        }
        176 => {
            let _ = sub_2de560(&[l.src, ((l.v7 as i64).wrapping_add(88853_i64)), l.ptr]);
            l.v54 = l.src;
            let _ = memcpy(&[l.v919, (l.src.wrapping_add(8_i64)), 136_i64]);
            return Some(177);
        }
        177 => {
            l.v818 = 1_i64;
            l.v440 = malloc(&[1_i64]);
            return Some(if (l.v440 == 0_i64) { 178 } else { 179 });
        }
        178 => {
            let _ = sub_16c986(&[1_i64, 1_i64]);
            return Some(179);
        }
        179 => {
            let _ = (0_i64, l.v440);
            let _ = (l.v440, 13_i64);
            l.v4 = ((l.v7 as i64).wrapping_add(88776_i64));
            return Some(if (l.v4 != 0_i64) { 180 } else { 184 });
        }
        180 => {
            let _ = (0_i64, l.v6);
            l.v355 = ((0_i64.wrapping_add((l.v7 as i64))) as u64);
            l.v441 = malloc(&[((l.v7 as i64).wrapping_add(88776_i64))]);
            return Some(if (l.v441 == 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(1199);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v818 = l.v441;
            let _ = memcpy(&[l.v441, (l.v355 as i64), l.v4]);
            l.v6 = 0_i64;
            return Some(184);
        }
        184 => {
            l.v442 = malloc(&[7_i64]);
            return Some(if (l.v442 == 0_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(291);
        }
        186 => {
            return Some(187);
        }
        187 => {
            let _ = (0_i64, l.v442);
            l.v762 = 0_i64;
            l.v803 = l.v54;
            let _ = ((l.v442.wrapping_add(3_i64)), 1919249262_i64);
            let _ = (l.v442, 1853190763_i64);
            let _ = (l.src, 1_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 536870912_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), -1_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 24956_i64);
            let _ = ((l.v868 as i64), -1_i64);
            let _ = (BYTE8(&[(l.v868 as i64)]), 0_i64);
            let _ = (l.v905, 0_i64);
            let _ = ((l.v905.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v904.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v904.wrapping_add(1_i64)), 536870912_i64);
            let _ = sub_764c50(&[l.ptr, (l.v868 as i64), (l.src.wrapping_add(56_i64)), l.v904]);
            l.v795 = l.v4;
            l.v775 = l.v6;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 188 } else { 190 });
        }
        188 => {
            let _ = (0_i64, l.ptr);
            return Some(279);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v443 = (l.ptr.wrapping_add(8_i64));
            l.v444 = (l.ptr.wrapping_add(16_i64));
            l.v445 = ((l.ptr.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v445 as i64) < 536870913_i64) { 191 } else { 272 });
        }
        191 => {
            let _ = ((l.v904.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v904.wrapping_add(1_i64)), (536870912_i64.wrapping_sub((l.v445 as i64))));
            let _ = (l.v905, 0_i64);
            let _ = ((l.v905.wrapping_add(8_i64)), 0_i64);
            let _ = ({ let _ = l.ptr; ({ let _ = l.v443; l.v904 }) });
            return Some(if ((l.ptr.wrapping_add(0_i64)) == 255_i64) { 192 } else { 271 });
        }
        192 => {
            l.v528 = (l.v443 as u32);
            l.v530 = ((l.v529 as i64) as u32);
            return Some(match l.v443 {
                0_i64 => 194, /* unrecovered variant at 0x2b43c0 */
                1_i64 => 205, /* unrecovered variant at 0x2b43c0 */
                2_i64 => 206, /* unrecovered variant at 0x2b43c0 */
                3_i64 => 214, /* unrecovered variant at 0x2b43c0 */
                4_i64 => 222, /* unrecovered variant at 0x2b43c0 */
                5_i64 => 230, /* unrecovered variant at 0x2b43c0 */
                6_i64 => 231, /* unrecovered variant at 0x2b43c0 */
                7_i64 => 232, /* unrecovered variant at 0x2b43c0 */
                8_i64 => 240, /* unrecovered variant at 0x2b43c0 */
                9_i64 => 248, /* unrecovered variant at 0x2b43c0 */
                _ => 269, /* unrecovered default arm at 0x2b43c0 */
            });
        }
        193 => {
            return Some(194);
        }
        194 => {
            let _ = sub_516890(&[l.ptr, l.v443, l.v444]);
            l.v531 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(250);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v532 = (l.ptr.wrapping_add(8_i64));
            l.v533 = (l.ptr.wrapping_add(16_i64));
            l.v534 = (l.ptr.wrapping_add(24_i64));
            return Some(if (((l.v528 as i64).wrapping_mul((l.v530 as i64))) > (l.ptr.wrapping_add(24_i64))) { 198 } else { 200 });
        }
        198 => {
            return Some(263);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part5(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_516890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7691a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v6 = l.v775;
            return Some(if ((l.ptr.wrapping_add(8_i64)) == -1_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(267);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v535 = 0_i64;
            return Some(259);
        }
        204 => {
            return Some(205);
        }
        205 => {
            let _ = JUMPOUT(&[2868037_i64]);
            return Some(206);
        }
        206 => {
            let _ = sub_516890(&[l.ptr, l.v443, l.v444]);
            l.v531 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(250);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v532 = (l.ptr.wrapping_add(8_i64));
            l.v533 = (l.ptr.wrapping_add(16_i64));
            l.v534 = (l.ptr.wrapping_add(24_i64));
            return Some(if (((if (((l.v530 as i64).wrapping_mul((3_i64.wrapping_mul((l.v528 as i64))))) <= (l.ptr.wrapping_add(24_i64))) { 1_i64 } else { 0_i64 }) & (!(if ((((l.v530 as i64).wrapping_mul((3_i64.wrapping_mul((l.v528 as i64))))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }))) == 0_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(263);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v535 = 2_i64;
            return Some(257);
        }
        213 => {
            return Some(214);
        }
        214 => {
            let _ = sub_516890(&[l.ptr, l.v443, l.v444]);
            l.v531 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(250);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v532 = (l.ptr.wrapping_add(8_i64));
            l.v533 = (l.ptr.wrapping_add(16_i64));
            l.v534 = (l.ptr.wrapping_add(24_i64));
            return Some(if (((if (((l.v530 as i64).wrapping_mul((4_i64.wrapping_mul((l.v528 as i64))))) <= (l.ptr.wrapping_add(24_i64))) { 1_i64 } else { 0_i64 }) & (!(if ((((l.v530 as i64).wrapping_mul((4_i64.wrapping_mul((l.v528 as i64))))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }))) == 0_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(263);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v535 = 3_i64;
            return Some(257);
        }
        221 => {
            return Some(222);
        }
        222 => {
            let _ = sub_7691a0(&[l.ptr, l.v443, l.v444]);
            l.v531 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 223 } else { 225 });
        }
        223 => {
            return Some(250);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v532 = (l.ptr.wrapping_add(8_i64));
            l.v533 = (l.ptr.wrapping_add(16_i64));
            l.v534 = (l.ptr.wrapping_add(24_i64));
            return Some(if (((l.v528 as i64).wrapping_mul((l.v530 as i64))) > (l.ptr.wrapping_add(24_i64))) { 226 } else { 228 });
        }
        226 => {
            return Some(263);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v535 = 4_i64;
            return Some(257);
        }
        229 => {
            return Some(230);
        }
        230 => {
            let _ = JUMPOUT(&[2868139_i64]);
            return Some(231);
        }
        231 => {
            let _ = JUMPOUT(&[2868233_i64]);
            return Some(232);
        }
        232 => {
            let _ = sub_7691a0(&[l.ptr, l.v443, l.v444]);
            l.v531 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(250);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v532 = (l.ptr.wrapping_add(8_i64));
            l.v533 = (l.ptr.wrapping_add(16_i64));
            l.v534 = (l.ptr.wrapping_add(24_i64));
            return Some(if (((if (((l.v530 as i64).wrapping_mul((4_i64.wrapping_mul((l.v528 as i64))))) <= (l.ptr.wrapping_add(24_i64))) { 1_i64 } else { 0_i64 }) & (!(if ((((l.v530 as i64).wrapping_mul((4_i64.wrapping_mul((l.v528 as i64))))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }))) == 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(263);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v535 = 7_i64;
            return Some(257);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part6(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_516ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_654830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = sub_516ab0(&[l.ptr, l.v443, l.v444]);
            l.v531 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 241 } else { 243 });
        }
        241 => {
            return Some(250);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v532 = (l.ptr.wrapping_add(8_i64));
            l.v533 = (l.ptr.wrapping_add(16_i64));
            l.v534 = (l.ptr.wrapping_add(24_i64));
            return Some(if (((if (((l.v530 as i64).wrapping_mul((3_i64.wrapping_mul((l.v528 as i64))))) <= (l.ptr.wrapping_add(24_i64))) { 1_i64 } else { 0_i64 }) & (!(if ((((l.v530 as i64).wrapping_mul((3_i64.wrapping_mul((l.v528 as i64))))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }))) == 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(263);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v535 = 8_i64;
            return Some(257);
        }
        247 => {
            return Some(248);
        }
        248 => {
            let _ = sub_516ab0(&[l.ptr, l.v443, l.v444]);
            l.v531 = ((l.ptr.wrapping_add(0_i64)) as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 255_i64) { 249 } else { 255 });
        }
        249 => {
            return Some(250);
        }
        250 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.ptr.wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.ptr.wrapping_add(32_i64)));
            let _ = ((0_i64.wrapping_add(6_i64)), (l.ptr.wrapping_add(48_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v531 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.ptr.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.ptr.wrapping_add(24_i64)));
            l.v6 = l.v775;
            l.v4 = l.v795;
            return Some(if ((l.v531 as i64) != -1_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(279);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(282);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v532 = (l.ptr.wrapping_add(8_i64));
            l.v533 = (l.ptr.wrapping_add(16_i64));
            l.v534 = (l.ptr.wrapping_add(24_i64));
            return Some(if (((if (((l.v530 as i64).wrapping_mul((4_i64.wrapping_mul((l.v528 as i64))))) <= (l.ptr.wrapping_add(24_i64))) { 1_i64 } else { 0_i64 }) & (!(if ((((l.v530 as i64).wrapping_mul((4_i64.wrapping_mul((l.v528 as i64))))).wrapping_shr((64_i64 as u32))) != 0_i64) { 1_i64 } else { 0_i64 }))) != 0_i64) { 256 } else { 262 });
        }
        256 => {
            l.v535 = 9_i64;
            return Some(257);
        }
        257 => {
            l.v6 = l.v775;
            return Some(if (l.v532 != -1_i64) { 258 } else { 261 });
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v535);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v532);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v533);
            let _ = ((0_i64.wrapping_add(4_i64)), l.v534);
            let _ = ((0_i64.wrapping_add(5_i64)), __PAIR64__(&[(l.v530 as i64), (l.v528 as i64)]));
            let _ = ((0_i64.wrapping_add(24_i64)), 3329_i64);
            let _ = ((0_i64.wrapping_add(50_i64)), 1_i64);
            l.v4 = l.v795;
            return Some(282);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(266);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v6 = l.v775;
            return Some(if (l.v532 != 0_i64) { 264 } else { 265 });
        }
        264 => {
            let _ = free(&[l.v533]);
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(267);
        }
        267 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), -9223372036854775808_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), 0_i64);
            l.v4 = l.v795;
            return Some(269);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(279);
        }
        270 => {
            return Some(271);
        }
        271 => {
            let _ = ((0_i64.wrapping_add(6_i64)), (l.ptr.wrapping_add(48_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), _mm_loadu_si128(&[(l.ptr.wrapping_add(32_i64))]));
            let _ = qmemcpy(&[0_i64, l.ptr, 32_i64]);
            return Some(273);
        }
        272 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 7_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 3_i64);
            return Some(273);
        }
        273 => {
            return Some(if (l.v444 != 0_i64) { 274 } else { 275 });
        }
        274 => {
            let _ = l.v443;
            return Some(275);
        }
        275 => {
            l.v67 = ((if ((l.v444.wrapping_add(8_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v6 = l.v775;
            return Some(if (!((l.v67 as i64) != 0_i64)) { 276 } else { 277 });
        }
        276 => {
            let _ = free(&[l.v443]);
            return Some(277);
        }
        277 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 278 } else { 281 });
        }
        278 => {
            return Some(279);
        }
        279 => {
            let _ = sub_654830(&[0_i64]);
            l.v789 = -1_i64;
            return Some(289);
        }
        _ => None,
    }
}

// split-helper 8/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part7(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17e1380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_510070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v752 = (0_i64 as u64);
            let _ = qmemcpy(&[l.src, (0_i64.wrapping_add(1_i64)), 48_i64]);
            let _ = sub_510070(&[l.ptr, l.src]);
            l.v753 = (l.ptr.wrapping_add(8_i64));
            return Some(if (((l.ptr.wrapping_add(16_i64)) & 3_i64) != 0_i64) { 283 } else { 287 });
        }
        283 => {
            return Some(if (l.ptr != 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(285);
        }
        285 => {
            let _ = free(&[l.v753]);
            return Some(286);
        }
        286 => {
            return Some(477);
        }
        287 => {
            l.v853 = (l.ptr.wrapping_add(8_i64));
            l.v830 = (l.ptr.wrapping_add(16_i64));
            let _ = (0_i64, ((l.ptr.wrapping_add(28_i64)).wrapping_mul((l.ptr.wrapping_add(24_i64)))));
            return Some(if (((l.ptr.wrapping_add(16_i64)).wrapping_shr((2_i64 as u32))) == 0_i64) { 288 } else { 473 });
        }
        288 => {
            l.v789 = l.ptr;
            l.v856 = (l.ptr.wrapping_add(24_i64));
            let _ = (0_i64, (l.v752 as i64));
            return Some(289);
        }
        289 => {
            l.v446 = malloc(&[7_i64]);
            return Some(if (l.v446 == 0_i64) { 290 } else { 293 });
        }
        290 => {
            return Some(291);
        }
        291 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(1289);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v447 = l.v446;
            l.v448 = (0_i64 as i32);
            let _ = ((l.v447.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (l.v447, (l.v448 as i64));
            l.v863 = (2_i64 as i32);
            l.v864 = (2_i64 as i32);
            l.v810 = (0_i64 as u64);
            return Some(if (l.v6 != 0_i64) { 294 } else { 344 });
        }
        294 => {
            l.v449 = ((l.v6.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v449 as i64) >= 9223372036854775807_i64) { 295 } else { 296 });
        }
        295 => {
            let _ = sub_172700(&[0_i64]);
            return Some(296);
        }
        296 => {
            l.v450 = ((l.v7 as i64) as u64);
            let _ = ((l.v6.wrapping_add(8_i64)), ((l.v449 as i64).wrapping_add(1_i64)));
            let _ = sub_17e1380(&[l.src, (l.v6.wrapping_add(21_i64)), (l.v6.wrapping_add(22_i64))]);
            let _ = (((l.v6.wrapping_add(8_i64)).wrapping_neg()).wrapping_neg());
            l.v16 = (l.src.wrapping_add(8_i64));
            l.v7 = ((l.src.wrapping_add(24_i64)) as u64);
            return Some(if (((l.src.wrapping_add(24_i64)).wrapping_sub((l.src.wrapping_add(8_i64)))) < 0_i64) { 297 } else { 343 });
        }
        297 => {
            l.v836 = l.v447;
            l.v781 = l.src;
            l.v454 = (l.src.wrapping_add(16_i64));
            l.v455 = (((l.src.wrapping_add(24_i64)).wrapping_sub((l.src.wrapping_add(8_i64)))).wrapping_shr((6_i64 as u32)));
            l.v456 = (120_i64.wrapping_mul(l.v455));
            return Some(if ((120_i64.wrapping_mul(l.v455)) != 0_i64) { 298 } else { 333 });
        }
        298 => {
            l.v457 = ((((l.src.wrapping_add(24_i64)).wrapping_sub((l.src.wrapping_add(8_i64)))).wrapping_shr((6_i64 as u32))) as u64);
            l.v458 = sub_308640(&[(120_i64.wrapping_mul(l.v455)), 8_i64]);
            l.v459 = ((l.v457 as i64) as u64);
            l.v460 = l.v458;
            return Some(if (l.v458 == 0_i64) { 299 } else { 332 });
        }
        299 => {
            return Some(300);
        }
        300 => {
            let _ = sub_16c973(&[8_i64, l.v456]);
            return Some(301);
        }
        301 => {
            return Some(match (0_i64.wrapping_add(2_i64)) {
                0_i64 => 303, /* unrecovered variant at 0x2b43c0 */
                1_i64 => 305, /* unrecovered variant at 0x2b43c0 */
                2_i64 => 307, /* unrecovered variant at 0x2b43c0 */
                3_i64 => 309, /* unrecovered variant at 0x2b43c0 */
                4_i64 => 311, /* unrecovered variant at 0x2b43c0 */
                5_i64 => 313, /* unrecovered variant at 0x2b43c0 */
                _ => 317, /* unrecovered default arm at 0x2b43c0 */
            });
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v538 = (1_i64 as i8);
            return Some(317);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v538 = (3_i64 as i8);
            return Some(317);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v538 = (2_i64 as i8);
            return Some(317);
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v538 = (4_i64 as i8);
            return Some(317);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v538 = (5_i64 as i8);
            return Some(317);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v746 = (-6_i64 as i8);
            return Some(if ((0_i64.wrapping_add(3_i64)) < 250_i64) { 314 } else { 315 });
        }
        314 => {
            l.v746 = ((0_i64.wrapping_add(6_i64)) as i8);
            return Some(315);
        }
        315 => {
            l.v538 = (((l.v746 as i64).wrapping_add(1_i64)) as i8);
            return Some(317);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v747 = (((l.v7 as i64).wrapping_add(89372_i64)) as i8);
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v538 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), ((l.v7 as i64).wrapping_add(89336_i64)));
            let _ = ((l.ptr.wrapping_add(17_i64)), (l.v747 as i64));
            return Some(if ((0_i64.wrapping_add(8_i64)) == 0_i64) { 318 } else { 320 });
        }
        318 => {
            let _ = (l.ptr, -9223372036854775805_i64);
            l.v748 = l.ptr;
            return Some(323);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part8(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c80600 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_28de30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f43b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = (l.ptr, -9223372036854775804_i64);
            let _ = sub_2cd620(&[(l.v7 as i64), l.ptr]);
            return Some(if ((l.v538 as i64) == 3_i64) { 321 } else { 324 });
        }
        321 => {
            let _ = (l.src, -9223372036854775788_i64);
            return Some(322);
        }
        322 => {
            l.v748 = l.src;
            return Some(323);
        }
        323 => {
            let _ = sub_2cd620(&[(l.v7 as i64), l.v748]);
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v9 = ((if (l.v16 < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v749 = ((l.v16.wrapping_sub(2_i64)) as u16);
            l.v750 = (9_i64 as u16);
            return Some(if (!((l.v9 as i64) != 0_i64)) { 326 } else { 327 });
        }
        326 => {
            l.v750 = ((l.v749 as i64) as u16);
            return Some(327);
        }
        327 => {
            return Some(if (((l.v750 as i64) > 11_i64) || ({ let _ = ({ l.v751 = (2592_i64 as i32); (l.v751 as i64) }); (!(_bittest(&[(l.v751 as i64), (l.v750 as i64)]) != 0_i64)) })) { 328 } else { 330 });
        }
        328 => {
            l.p_dest = 0_i64;
            return Some(18);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return None;
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(334);
        }
        333 => {
            l.v460 = 0_i64;
            l.v459 = (0_i64 as u64);
            return Some(334);
        }
        334 => {
            return Some(if (l.v16 == (l.v7 as i64)) { 335 } else { 336 });
        }
        335 => {
            l.v355 = (0_i64 as u64);
            return Some(339);
        }
        336 => {
            l.v522 = (l.v460.wrapping_add(8_i64));
            l.v355 = (0_i64 as u64);
            return Some(337);
        }
        337 => {
            l.v523 = (l.v16 as i128);
            l.v524 = ((l.v16.wrapping_add(1_i64)) as i128);
            l.v525 = ((l.v16.wrapping_add(2_i64)) as i128);
            let _ = ((l.src.wrapping_add(48_i64)), (l.v16.wrapping_add(3_i64)));
            let _ = ((l.src.wrapping_add(32_i64)), (l.v525 as i64));
            let _ = ((l.src.wrapping_add(16_i64)), (l.v524 as i64));
            let _ = (l.src, (l.v523 as i64));
            l.v16 = (l.v16 as i64).wrapping_add(4_i64);
            let _ = ((l.v522.wrapping_sub(1_i64)), -1_i64);
            l.si128 = (_mm_load_si128(&[(l.src.wrapping_add(32_i64))]) as i128);
            l.v527 = ((l.src.wrapping_add(48_i64)) as i128);
            let _ = qmemcpy(&[l.v522, l.src, 32_i64]);
            let _ = ((l.v522.wrapping_add(2_i64)), (l.si128 as i64));
            let _ = ((l.v522.wrapping_add(3_i64)), (l.v527 as i64));
            l.v355 = (l.v355 as i64).wrapping_add(1_i64) as u64;
            l.v522 = (l.v522.wrapping_add(120_i64));
            return Some(if (l.v16 != (l.v7 as i64)) { 337 } else { 338 });
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v769 = ((l.v459 as i64) as u64);
            return Some(if (l.v454 != 0_i64) { 340 } else { 341 });
        }
        340 => {
            let _ = free(&[l.v781]);
            return Some(341);
        }
        341 => {
            return Some(377);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(471);
        }
        344 => {
            let _ = sub_1c80600(&[l.v904, (l.v6.wrapping_add(13_i64))]);
            let _ = sub_2f43b0(&[l.ptr, l.v904]);
            return Some(if (l.ptr == -2_i64) { 345 } else { 347 });
        }
        345 => {
            l.v836 = l.v447;
            let _ = sub_28de30(&[l.v904]);
            l.v460 = 0_i64;
            l.v769 = (0_i64 as u64);
            l.v355 = (0_i64 as u64);
            return Some(378);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v453 = (-1229782938247303441_i64 as u64);
            return Some(if ((l.v905.wrapping_add(8_i64)) != 0_i64) { 348 } else { 349 });
        }
        348 => {
            l.v461 = ((-1229782938247303441_i64.wrapping_mul((((l.v906.wrapping_add(8_i64)).wrapping_sub((l.v905.wrapping_add(16_i64)))).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(350);
        }
        349 => {
            l.v461 = (0_i64 as u64);
            return Some(350);
        }
        350 => {
            return Some(if ((l.v906.wrapping_add(16_i64)) != 0_i64) { 351 } else { 352 });
        }
        351 => {
            l.v536 = ((-1229782938247303441_i64.wrapping_mul(((l.v908.wrapping_sub((l.v907 as i64))).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(353);
        }
        352 => {
            l.v536 = (0_i64 as u64);
            return Some(353);
        }
        353 => {
            l.v451 = (((l.v461 as i64).wrapping_add((l.v536 as i64))) as u64);
            l.v537 = 3_i64;
            return Some(if ((l.v451 as i64) >= 4_i64) { 354 } else { 355 });
        }
        354 => {
            l.v537 = (l.v451 as i64);
            return Some(355);
        }
        355 => {
            return Some(if ((l.v451 as i64) <= 76861433640456464_i64) { 356 } else { 470 });
        }
        356 => {
            l.v836 = l.v447;
            l.v16 = (l.v537.wrapping_add(1_i64));
            l.v456 = (120_i64.wrapping_mul(l.v16));
            l.v450 = ((l.v7 as i64) as u64);
            return Some(if ((120_i64.wrapping_mul(l.v16)) != 0_i64) { 357 } else { 361 });
        }
        357 => {
            l.v460 = sub_308640(&[(120_i64.wrapping_mul(l.v16)), 8_i64]);
            return Some(if (l.v460 == 0_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(300);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part9(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16bf40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_28de30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f43b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f5300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(362);
        }
        361 => {
            l.v460 = 0_i64;
            l.v16 = 0_i64;
            return Some(362);
        }
        362 => {
            let _ = ((l.v460.wrapping_add(14_i64)), (l.ptr.wrapping_add(112_i64)));
            let _ = ((l.v460.wrapping_add(6_i64)), (l.ptr.wrapping_add(96_i64)));
            let _ = ((l.v460.wrapping_add(5_i64)), (l.ptr.wrapping_add(80_i64)));
            let _ = ((l.v460.wrapping_add(4_i64)), (l.ptr.wrapping_add(64_i64)));
            l.v648 = (l.ptr as i128);
            l.v649 = ((l.ptr.wrapping_add(16_i64)) as i128);
            l.v650 = ((l.ptr.wrapping_add(32_i64)) as i128);
            let _ = ((l.v460.wrapping_add(3_i64)), (l.ptr.wrapping_add(48_i64)));
            let _ = ((l.v460.wrapping_add(2_i64)), (l.v650 as i64));
            let _ = ((l.v460.wrapping_add(1_i64)), (l.v649 as i64));
            let _ = (l.v460, (l.v648 as i64));
            let _ = ((l.v868 as i64), l.v16);
            let _ = (((l.v868 as i64).wrapping_add(1_i64)), l.v460);
            let _ = ((l.v869 as i64), 1_i64);
            l.v859 = l.v908;
            l.v858 = ((l.v907 as i64) as i128);
            l.v651 = (_mm_loadu_si128(&[(l.v905.wrapping_add(16_i64))]) as i128);
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v906.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v651 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v905);
            let _ = (0_i64, l.v904);
            l.v355 = (1_i64 as u64);
            l.i = 0_i64;
            return Some(363);
        }
        363 => {
            return Some(if true { 364 } else { 376 });
        }
        364 => {
            let _ = sub_2f43b0(&[l.src, 0_i64]);
            return Some(if (l.src == -2_i64) { 366 } else { 368 });
        }
        365 => {
            l.i = (l.i as i64).wrapping_add(120_i64);
            return Some(363);
        }
        366 => {
            return Some(376);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(if ((l.v355 as i64) == (l.v868 as i64)) { 369 } else { 375 });
        }
        369 => {
            l.v657 = (1_i64 as u64);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 370 } else { 371 });
        }
        370 => {
            l.v657 = (((-1229782938247303441_i64.wrapping_mul((((0_i64.wrapping_add(6_i64)).wrapping_sub((0_i64.wrapping_add(4_i64)))).wrapping_shr((3_i64 as u32))))).wrapping_add(1_i64)) as u64);
            return Some(371);
        }
        371 => {
            return Some(if ((0_i64.wrapping_add(7_i64)) != 0_i64) { 372 } else { 373 });
        }
        372 => {
            l.v653 = ((-1229782938247303441_i64.wrapping_mul(((l.v859.wrapping_sub((l.v858 as i64))).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(374);
        }
        373 => {
            l.v653 = (0_i64 as u64);
            return Some(374);
        }
        374 => {
            let _ = sub_16bf40(&[(l.v868 as i64), (l.v355 as i64), ((l.v657 as i64).wrapping_add((l.v653 as i64))), 8_i64, 120_i64]);
            l.v460 = ((l.v868 as i64).wrapping_add(1_i64));
            return Some(375);
        }
        375 => {
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(232_i64)))), (l.src.wrapping_add(112_i64)));
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(216_i64)))), (l.src.wrapping_add(96_i64)));
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(200_i64)))), (l.src.wrapping_add(80_i64)));
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(184_i64)))), (l.src.wrapping_add(64_i64)));
            l.v654 = (l.src as i128);
            l.v655 = ((l.src.wrapping_add(16_i64)) as i128);
            l.v656 = (_mm_loadu_si128(&[(l.src.wrapping_add(32_i64))]) as i128);
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(168_i64)))), (l.src.wrapping_add(48_i64)));
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(152_i64)))), (l.v656 as i64));
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(136_i64)))), (l.v655 as i64));
            let _ = ((l.v460.wrapping_add((l.i.wrapping_add(120_i64)))), (l.v654 as i64));
            let _ = ((l.v869 as i64), 0_i64);
            return Some(363);
        }
        376 => {
            let _ = sub_28de30(&[0_i64]);
            l.v769 = ((l.v868 as i64) as u64);
            return Some(377);
        }
        377 => {
            l.v7 = ((l.v450 as i64) as u64);
            l.v4 = l.v795;
            return Some(378);
        }
        378 => {
            l.v787 = (l.v7 as i64);
            return Some(if ((l.v355 as i64) != 0_i64) { 379 } else { 411 });
        }
        379 => {
            let _ = (0_i64, (32_i64.wrapping_mul((l.v355 as i64))));
            l.v658 = sub_308640(&[(32_i64.wrapping_mul((l.v355 as i64))), 8_i64]);
            return Some(if (l.v658 == 0_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(1200);
        }
        381 => {
            return Some(382);
        }
        382 => {
            let _ = (l.ptr, (l.v355 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v658);
            let _ = ((l.ptr.wrapping_add(16_i64)), 0_i64);
            let _ = (l.src, (l.ptr.wrapping_add(16_i64)));
            let _ = ((l.src.wrapping_add(16_i64)), l.v658);
            l.v659 = ((l.v355 as i64) as u64);
            return Some(if ((l.v769 as i64) < (l.v355 as i64)) { 383 } else { 384 });
        }
        383 => {
            l.v659 = ((l.v769 as i64) as u64);
            return Some(384);
        }
        384 => {
            l.v660 = (120_i64.wrapping_mul(((l.v355 as i64).wrapping_sub((l.v769 as i64)))));
            l.v661 = (0_i64 as u64);
            return Some(if ((l.v355 as i64) <= (l.v769 as i64)) { 385 } else { 386 });
        }
        385 => {
            l.v660 = 0_i64;
            return Some(386);
        }
        386 => {
            return Some(if ((l.v769 as i64) != 0_i64) { 387 } else { 390 });
        }
        387 => {
            l.v783 = (l.v659 as i64);
            l.v662 = (120_i64.wrapping_mul((l.v659 as i64)));
            l.v663 = l.v460;
            return Some(388);
        }
        388 => {
            l.v664 = (l.v663.wrapping_add(120_i64));
            let _ = sub_2f5300(&[l.src]);
            l.v663 = l.v664;
            l.v662 = (l.v662 as i64).wrapping_sub(120_i64);
            return Some(if (l.v662 != 0_i64) { 388 } else { 389 });
        }
        389 => {
            l.v661 = ((((l.v783.wrapping_sub(1_i64)) & 2305843009213693951_i64).wrapping_add(1_i64)) as u64);
            return Some(390);
        }
        390 => {
            return Some(if (l.v660 != 0_i64) { 391 } else { 394 });
        }
        391 => {
            l.v665 = l.v460;
            return Some(392);
        }
        392 => {
            l.v666 = (l.v665.wrapping_add(120_i64));
            l.v661 = (l.v661 as i64).wrapping_add(1_i64) as u64;
            let _ = sub_2f5300(&[l.src]);
            l.v665 = l.v666;
            l.v660 = (l.v660 as i64).wrapping_sub(120_i64);
            return Some(if (l.v660 != 0_i64) { 392 } else { 393 });
        }
        393 => {
            return Some(394);
        }
        394 => {
            let _ = (l.src, (l.src.wrapping_add(8_i64)));
            l.v667 = (((l.v355 as i64).wrapping_sub((l.v661 as i64))) as u64);
            l.v4 = l.v795;
            return Some(if ((l.v355 as i64) != (l.v661 as i64)) { 395 } else { 410 });
        }
        395 => {
            l.v668 = (0_i64 as u64);
            l.v669 = ((l.v769 as i64) as u64);
            return Some(if ((l.v661 as i64) < (l.v769 as i64)) { 396 } else { 397 });
        }
        396 => {
            l.v669 = (0_i64 as u64);
            return Some(397);
        }
        397 => {
            return Some(if (((l.v661 as i64).wrapping_sub((l.v669 as i64))) >= (l.v769 as i64)) { 398 } else { 399 });
        }
        398 => {
            l.v668 = ((l.v769 as i64) as u64);
            return Some(399);
        }
        399 => {
            l.v670 = (((l.v661 as i64).wrapping_sub(((l.v669 as i64).wrapping_sub((l.v668 as i64))))) as u64);
            l.v671 = (((l.v670 as i64).wrapping_add((l.v667 as i64))) as u64);
            l.v784 = ((l.v769 as i64).wrapping_sub((l.v670 as i64)));
            return Some(if (((l.v769 as i64).wrapping_sub((l.v670 as i64))) < (l.v667 as i64)) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part10(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storeh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c5aa80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c88fe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a8c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2df790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2e50d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_761960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78f8d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9d6250 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v671 = ((l.v769 as i64) as u64);
            return Some(401);
        }
        401 => {
            l.v672 = (((l.v671 as i64).wrapping_sub((l.v670 as i64))) as u64);
            return Some(if ((l.v672 as i64) != 0_i64) { 402 } else { 405 });
        }
        402 => {
            l.v673 = (l.v460.wrapping_add((120_i64.wrapping_mul((l.v670 as i64)))));
            return Some(403);
        }
        403 => {
            let _ = sub_2a8c10(&[l.v673]);
            l.v673 = (l.v673 as i64).wrapping_add(120_i64);
            l.v672 = (l.v672 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v672 as i64) != 0_i64) { 403 } else { 404 });
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v4 = l.v795;
            return Some(if (l.v784 < (l.v667 as i64)) { 406 } else { 409 });
        }
        406 => {
            l.v674 = (l.v784.wrapping_add(((l.v661 as i64).wrapping_sub((l.v355 as i64)))));
            l.v675 = l.v460;
            return Some(407);
        }
        407 => {
            let _ = sub_2a8c10(&[l.v675]);
            l.v675 = (l.v675 as i64).wrapping_add(120_i64);
            l.v674 = (l.v674 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v674 != 0_i64) { 407 } else { 408 });
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(412);
        }
        411 => {
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 8_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 0_i64);
            let _ = (l.src, (l.ptr.wrapping_add(16_i64)));
            let _ = ((l.src.wrapping_add(16_i64)), 8_i64);
            return Some(412);
        }
        412 => {
            return Some(if ((l.v769 as i64) != 0_i64) { 413 } else { 414 });
        }
        413 => {
            let _ = free(&[l.v460]);
            return Some(414);
        }
        414 => {
            l.v676 = l.ptr;
            l.v677 = (l.ptr.wrapping_add(8_i64));
            return Some(if ((l.v787.wrapping_add(88704_i64)) == 2_i64) { 415 } else { 416 });
        }
        415 => {
            l.v678 = (0_i64.wrapping_add(l.v787));
            l.v679 = (l.v787.wrapping_add(88824_i64));
            l.v680 = l.v871;
            l.v681 = l.v867;
            l.v682 = (l.v863 as i64);
            l.v683 = (0_i64 as i8);
            return Some(468);
        }
        416 => {
            l.v684 = (0_i64.wrapping_add(l.v787));
            l.v685 = (l.v787.wrapping_add(88712_i64));
            l.v686 = (0_i64.wrapping_add(l.v787));
            l.v687 = ((l.v787.wrapping_add(88752_i64)) as i16);
            l.v688 = ((l.v787.wrapping_add(88754_i64)) as i8);
            let _ = (l.src, (l.v787.wrapping_add(88704_i64)));
            let _ = ((l.src.wrapping_add(8_i64)), l.v685);
            let _ = ((l.src.wrapping_add(16_i64)), l.v686);
            let _ = ((l.src.wrapping_add(24_i64)), (l.v787.wrapping_add(88728_i64)));
            let _ = ((l.src.wrapping_add(40_i64)), l.v684);
            let _ = ((l.src.wrapping_add(48_i64)), (l.v687 as i64));
            let _ = ((l.src.wrapping_add(50_i64)), (l.v688 as i64));
            let _ = sub_78f8d0(&[l.ptr, l.src, (l.ptr.wrapping_add(8_i64)), (l.ptr.wrapping_add(16_i64))]);
            l.v689 = l.ptr;
            l.v678 = (l.ptr.wrapping_add(8_i64));
            l.v690 = ((l.ptr.wrapping_add(16_i64)) as i8);
            l.v679 = (l.ptr.wrapping_add(24_i64));
            l.v683 = ((l.ptr.wrapping_add(48_i64)) as i8);
            l.v691 = ((l.ptr.wrapping_add(32_i64)) as i128);
            let _ = ((0_i64.wrapping_add(l.v787)), (l.ptr.wrapping_add(32_i64)));
            l.v863 = (1_i64 as i32);
            let _ = _mm_storel_ps(&[l.v867, (l.v691 as i64)]);
            let _ = _mm_storeh_ps(&[l.v871, (l.v691 as i64)]);
            return Some(if ((l.v689 != 1_i64) || (((l.v690 as i64) & 1_i64) == 0_i64)) { 417 } else { 467 });
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(if (l.v676 != 0_i64) { 419 } else { 420 });
        }
        419 => {
            let _ = free(&[l.v677]);
            return Some(420);
        }
        420 => {
            let _ = (l.ptr, 2_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v4);
            let _ = ((l.ptr.wrapping_add(24_i64)), l.v818);
            let _ = ((l.ptr.wrapping_add(32_i64)), l.v4);
            let _ = ((l.ptr.wrapping_add(40_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(48_i64)), l.v762);
            let _ = ((l.ptr.wrapping_add(56_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(64_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(88_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(112_i64)), 0_i64);
            let _ = ((l.v877 as i64), 7_i64);
            let _ = (((l.v877 as i64).wrapping_add(1_i64)), l.v836);
            l.v878 = 7_i64;
            l.v879 = 7_i64;
            l.v880 = ((l.v810 as i64) as u64);
            l.v881 = 7_i64;
            l.v882 = -1_i64;
            l.v883 = l.v789;
            l.v884 = l.v853;
            l.v885 = l.v830;
            l.v886 = l.v856;
            l.v889 = ((l.v863 as i64) as i32);
            l.v890 = l.v867;
            l.v891 = l.v871;
            l.v892 = (1_i64 as i32);
            l.v893 = (0_i64 as i128);
            l.v894 = (2_i64 as i32);
            l.v895 = ((l.v864 as i64) as i32);
            l.v896 = l.v911;
            l.v897 = l.v910;
            l.v898 = (2_i64 as i32);
            l.v899 = (-1_i64 as i32);
            l.v900 = (7_i64 as i32);
            l.v901 = (1_i64 as i8);
            l.v902 = ((l.v683 as i64) as i8);
            l.v903 = 72621643519754241_i64;
            l.v887 = l.v803;
            let _ = memcpy(&[l.v888, l.v919, 0_i64]);
            let _ = memcpy(&[l.src, l.ptr, 528_i64]);
            return Some(if (l.v775 != 0_i64) { 421 } else { 455 });
        }
        421 => {
            l.v692 = l.v775;
            let _ = sub_1c5aa80(&[l.ptr, l.v775, l.src]);
            l.v693 = l.ptr;
            l.v694 = (l.ptr.wrapping_add(8_i64));
            return Some(if (l.ptr != 0_i64) { 422 } else { 454 });
        }
        422 => {
            let _ = memcpy(&[0_i64, (l.ptr.wrapping_add(16_i64)), 192_i64]);
            return Some(423);
        }
        423 => {
            let _ = memcpy(&[l.v904, 0_i64, 192_i64]);
            let _ = memcpy(&[(l.v923 as i64), l.v904, 192_i64]);
            l.v699 = malloc(&[224_i64]);
            return Some(if (l.v699 == 0_i64) { 424 } else { 425 });
        }
        424 => {
            let _ = sub_16c986(&[8_i64, 224_i64]);
            return Some(425);
        }
        425 => {
            l.v700 = l.v699;
            let _ = (l.v699, 1_i64);
            let _ = ((l.v699.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v699.wrapping_add(2_i64)), l.v693);
            let _ = ((l.v699.wrapping_add(3_i64)), l.v694);
            let _ = memcpy(&[(l.v699.wrapping_add(4_i64)), (l.v923 as i64), 192_i64]);
            l.v701 = _InterlockedIncrement64(&[l.v700]);
            return Some(if ((((if (l.v701 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v637 as i64)) | (if (l.v701 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 426 } else { 428 });
        }
        426 => {
            return Some(1301);
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v702 = (l.v787.wrapping_add(89328_i64));
            return Some(if ((l.v702 != 0_i64) && (_InterlockedDecrement64(&[l.v702]) == 0_i64)) { 429 } else { 430 });
        }
        429 => {
            let _ = sub_2f1ad0(&[(l.v787.wrapping_add(89328_i64))]);
            return Some(430);
        }
        430 => {
            let _ = ((l.v787.wrapping_add(89328_i64)), l.v700);
            return Some(if ((0_i64.wrapping_add(l.v787)) == 0_i64) { 431 } else { 437 });
        }
        431 => {
            let _ = sub_761960(&[(l.v921 as i64)]);
            return Some(if ((l.v921 as i64) == -1_i64) { 432 } else { 433 });
        }
        432 => {
            l.v704 = 2_i64;
            return Some(434);
        }
        433 => {
            l.v703 = ((0_i64.wrapping_add(l.v787)) as i128);
            l.v694 = (((((l.v694 as i64) >> 8) << 8) | (((l.v787.wrapping_add(88852_i64)) as u8) as i64)));
            l.v693 = (((((l.v693 as i64) >> 8) << 8) | (((l.v787.wrapping_add(88853_i64)) as u8) as i64)));
            let _ = (((l.v870.wrapping_add(2_i64)).wrapping_add(5_i64)), (l.v922 as i64));
            let _ = ((l.v870.wrapping_add(5_i64)), (l.v921 as i64));
            l.v704 = 0_i64;
            return Some(434);
        }
        434 => {
            return Some(if (((l.v787.wrapping_add(88400_i64)) != 2_i64) && ((0_i64.wrapping_add(l.v787)) != 0_i64)) { 435 } else { 436 });
        }
        435 => {
            let _ = (l.v824, (l.v703 as i64));
            let _ = free(&[(l.v787.wrapping_add(88464_i64))]);
            l.v703 = (l.v824 as i128);
            return Some(436);
        }
        436 => {
            let _ = ((l.v787.wrapping_add(88400_i64)), l.v704);
            let _ = ((l.v787.wrapping_add(88416_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v787)), (l.v703 as i64));
            let _ = ((l.v787.wrapping_add(88448_i64)), 0_i64);
            let _ = ((l.v787.wrapping_add(88449_i64)), l.v694);
            let _ = ((l.v787.wrapping_add(88450_i64)), l.v693);
            l.v705 = (((l.v870.wrapping_add(1_i64)).wrapping_add(5_i64)) as i128);
            let _ = ((l.v787.wrapping_add(88451_i64)), l.v870);
            let _ = ((l.v787.wrapping_add(88464_i64)), (l.v705 as i64));
            let _ = ((l.v787.wrapping_add(88488_i64)), -1_i64);
            return Some(437);
        }
        437 => {
            let _ = sub_1c88fe0(&[l.src, l.v692]);
            return Some(if (l.src == 6_i64) { 438 } else { 439 });
        }
        438 => {
            let _ = sub_9d6250(&[(l.src.wrapping_add(8_i64))]);
            return Some(439);
        }
        439 => {
            let _ = sub_2df790(&[l.v787]);
            let _ = sub_2e50d0(&[l.ptr, l.v787, l.v692, l.v700]);
            return Some(if (l.ptr == -2_i64) { 440 } else { 449 });
        }
        _ => None,
    }
}

// split-helper 12/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part11(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1c46220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c80a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c80bf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2c79d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_760790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(24_i64)));
            let _ = (0_i64, (l.ptr.wrapping_add(8_i64)));
            return Some(if (0_i64 != 0_i64) { 441 } else { 446 });
        }
        441 => {
            let _ = ((l.v904.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v904.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(48_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(88_i64)), l.v904);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 4720169058305_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 442 } else { 443 });
        }
        442 => {
            let _ = (0_i64, 0_i64);
            return Some(443);
        }
        443 => {
            l.v707 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 444 } else { 445 });
        }
        444 => {
            l.v707 = 0_i64;
            return Some(445);
        }
        445 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v707, l.src]); 0_i64 });
            return Some(446);
        }
        446 => {
            let _ = sub_760790(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(l.v787))]);
            let _ = (0_i64, 1_i64);
            let _ = sub_1c80a50(&[l.v692]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 447 } else { 448 });
        }
        447 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(448);
        }
        448 => {
            return Some(450);
        }
        449 => {
            let _ = memcpy(&[l.src, l.ptr, 1056_i64]);
            let _ = sub_2c79d0(&[l.v787, l.src]);
            let _ = ((l.v787.wrapping_add(86819_i64)), (l.v787.wrapping_add(88852_i64)));
            return Some(450);
        }
        450 => {
            return Some(if (_InterlockedDecrement64(&[l.v700]) == 0_i64) { 451 } else { 452 });
        }
        451 => {
            let _ = sub_2f1ad0(&[l.v700]);
            return Some(452);
        }
        452 => {
            return None;
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.v695 = (l.ptr.wrapping_add(16_i64));
            let _ = (0_i64, (l.ptr.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(40_i64)));
            l.v696 = (l.ptr.wrapping_add(56_i64));
            return Some(459);
        }
        455 => {
            l.v692 = l.v775;
            let _ = sub_1c80bf0(&[l.ptr, (l.v775.wrapping_add(1_i64)), l.src]);
            l.v694 = l.ptr;
            return Some(if (l.ptr == -1_i64) { 456 } else { 458 });
        }
        456 => {
            l.v694 = (l.ptr.wrapping_add(8_i64));
            l.v693 = 0_i64;
            return Some(423);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v695 = (l.ptr.wrapping_add(8_i64));
            let _ = (0_i64, (l.ptr.wrapping_add(16_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(32_i64)));
            l.v696 = (l.ptr.wrapping_add(48_i64));
            return Some(459);
        }
        459 => {
            let _ = ((0_i64.wrapping_add(4_i64)), l.v696);
            l.v923 = (0_i64 as i128);
            l.v924 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v925 = l.v696;
            let _ = (l.ptr, l.v694);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v695);
            let _ = ((l.ptr.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(32_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.ptr.wrapping_add(48_i64)), l.v696);
            return Some(if (0_i64 != 0_i64) { 460 } else { 465 });
        }
        460 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(48_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(88_i64)), 0_i64);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 4548370366465_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 461 } else { 462 });
        }
        461 => {
            let _ = (0_i64, 0_i64);
            return Some(462);
        }
        462 => {
            l.v698 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 463 } else { 464 });
        }
        463 => {
            l.v698 = 0_i64;
            return Some(464);
        }
        464 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v698, l.src]); 0_i64 });
            return Some(465);
        }
        465 => {
            let _ = sub_1c80a50(&[l.v692]);
            let _ = sub_1c46220(&[l.ptr]);
            return None;
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v680 = l.v910;
            l.v681 = l.v911;
            l.v682 = (l.v864 as i64);
            return Some(468);
        }
        468 => {
            let _ = (l.v682, 1_i64);
            let _ = (l.v681, l.v678);
            let _ = (l.v680, l.v679);
            return Some(418);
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
            let _ = sub_16c9a0(&[l.v452, (l.v453 as i64), (l.v451 as i64)]);
            return Some(473);
        }
        473 => {
            l.v753 = l.v853;
            return Some(if (l.ptr != 0_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(285);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(477);
        }
        477 => {
            l.v789 = -1_i64;
            l.v830 = 0_i64;
            l.v6 = l.v775;
            let _ = (0_i64, (l.v752 as i64));
            return Some(289);
        }
        478 => {
            return Some(479);
        }
        479 => {
            l.v28 = (sub_b68380(&[(l.a1 as i64)]) as f64);
            l.v786 = ((l.v7 as i64) as u64);
            l.v774 = l.v6;
            return Some(if ((0_i64.wrapping_add((l.v7 as i64))) > (l.v28 as i64)) { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part12(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18354c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ec830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ecdf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ed3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7afc70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b5a1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(520);
        }
        481 => {
            return Some(482);
        }
        482 => {
            l.v815 = ((l.v28 as i64) as f64);
            let _ = ((0_i64.wrapping_add((l.v7 as i64))), ((l.v28 as i64).wrapping_add(((1000.0_f64).to_bits() as i64))));
            l.v30 = (sub_7afc70(&[]) as u64);
            return Some(if ((l.v31 as i64) != -1_i64) { 483 } else { 494 });
        }
        483 => {
            l.v32 = (((l.v7 as i64).wrapping_add(88536_i64)) as i32);
            return Some(if (((l.v32 as i64) == -1_i64) || (((l.v30 as i64) != (0_i64.wrapping_add((l.v7 as i64)))) || ((l.v31 as i64) != (l.v32 as i64)))) { 484 } else { 493 });
        }
        484 => {
            let _ = ((0_i64.wrapping_add((l.v7 as i64))), (l.v30 as i64));
            let _ = (((l.v7 as i64).wrapping_add(88536_i64)), (l.v31 as i64));
            let _ = (0_i64, ((l.v7 as i64).wrapping_add(89328_i64)));
            return Some(if (0_i64 != 0_i64) { 485 } else { 486 });
        }
        485 => {
            let _ = sub_2ed3c0(&[(0_i64.wrapping_add(16_i64)), (0_i64.wrapping_add(24_i64)), 0_i64]);
            let _ = sub_2ec830(&[(0_i64.wrapping_add(16_i64)), (0_i64.wrapping_add(24_i64))]);
            let _ = sub_2ecdf0(&[(0_i64.wrapping_add(16_i64)), (0_i64.wrapping_add(24_i64))]);
            return Some(486);
        }
        486 => {
            return Some(if (0_i64 >= 3_i64) { 487 } else { 492 });
        }
        487 => {
            let _ = ((l.src.wrapping_add(48_i64)), 3_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(88_i64)), 107_i64);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 3869765533697_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 488 } else { 489 });
        }
        488 => {
            let _ = (0_i64, 0_i64);
            return Some(489);
        }
        489 => {
            l.v34 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 490 } else { 491 });
        }
        490 => {
            l.v34 = 0_i64;
            return Some(491);
        }
        491 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v34, l.src]); 0_i64 });
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(if (0_i64 != 0_i64) { 495 } else { 497 });
        }
        495 => {
            return Some(509);
        }
        496 => {
            return Some(497);
        }
        497 => {
            let _ = sub_b70940(&[l.ptr]);
            let _ = (0_i64, l.ptr);
            return Some(if (l.ptr == -1_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(509);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v55 = (l.ptr.wrapping_add(8_i64));
            let _ = sub_1835770(&[l.src, (l.ptr.wrapping_add(8_i64)), (l.ptr.wrapping_add(16_i64)), 0_i64, 14_i64]);
            return Some(if (0_i64 != 0_i64) { 501 } else { 502 });
        }
        501 => {
            let _ = free(&[l.v55]);
            return Some(502);
        }
        502 => {
            l.v56 = (l.src.wrapping_add(8_i64));
            let _ = (0_i64, l.src);
            let _ = (0_i64, (l.src.wrapping_add(16_i64)));
            let _ = sub_18354c0(&[l.v919, (l.src.wrapping_add(8_i64)), (l.src.wrapping_add(16_i64)), 0_i64, 5_i64]);
            l.v57 = (l.v919.wrapping_add(1_i64));
            l.v58 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v59 = sub_1842a70(&[l.v56, 0_i64, (l.v919.wrapping_add(1_i64)), (l.n.wrapping_add(0_i64))]);
            return Some(if (l.v59 != 0_i64) { 503 } else { 1658 });
        }
        503 => {
            l.v7 = ((l.v786 as i64) as u64);
            return Some(if ((((l.v59 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v59 & 3_i64) != 0_i64)) { 504 } else { 505 });
        }
        504 => {
            let _ = (l.v59.wrapping_sub(1_i64));
            return Some(505);
        }
        505 => {
            return Some(if ((l.v919.wrapping_add(0_i64)) != 0_i64) { 506 } else { 507 });
        }
        506 => {
            let _ = free(&[l.v57]);
            return Some(507);
        }
        507 => {
            return Some(if (0_i64 == 0_i64) { 508 } else { 1657 });
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v6 = l.v774;
            return Some(if ((l.v815 as i64) >= ((l.v7 as i64).wrapping_add(89352_i64))) { 510 } else { 519 });
        }
        510 => {
            let _ = (((l.v7 as i64).wrapping_add(89352_i64)), ((l.v815 as i64).wrapping_add(((60000.0_f64).to_bits() as i64))));
            return Some(if (sub_b5a1c0(&[]) == 1_i64) { 511 } else { 518 });
        }
        511 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v35);
            return Some(if (0_i64 >= 3_i64) { 512 } else { 517 });
        }
        512 => {
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(48_i64)), 3_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(88_i64)), l.ptr);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 3904125272065_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 513 } else { 514 });
        }
        513 => {
            let _ = (0_i64, 0_i64);
            return Some(514);
        }
        514 => {
            l.v37 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 515 } else { 516 });
        }
        515 => {
            l.v37 = 0_i64;
            return Some(516);
        }
        516 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v37, l.src]); 0_i64 });
            return Some(517);
        }
        517 => {
            return Some(518);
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

// split-helper 14/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part13(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e5010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(if ((0_i64.wrapping_add((l.v7 as i64))) == -1_i64) { 521 } else { 523 });
        }
        521 => {
            return Some(1318);
        }
        522 => {
            return Some(523);
        }
        523 => {
            l.v856 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v768 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v794 = (0_i64.wrapping_add((l.v7 as i64)));
            return Some(524);
        }
        524 => {
            return Some(if ((0_i64.wrapping_add((l.v7 as i64))) != 1_i64) { 525 } else { 531 });
        }
        525 => {
            l.v329 = (l.v27 as i64);
            l.v760 = ((l.v29 as i64) as f32);
            let _ = sub_3e5010(&[l.v842, l.v856]);
            l.v29 = ((l.v760 as i64) as f32);
            l.v27 = (l.v329 as u64);
            let _ = (((0_i64 as u32) as i64), (l.v843 as i64));
            return Some(526);
        }
        526 => {
            return Some(if (((l.v7 as i64).wrapping_add(89201_i64)) != 1_i64) { 527 } else { 529 });
        }
        527 => {
            return Some(1046);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(993);
        }
        530 => {
            return Some(531);
        }
        531 => {
            l.v73 = (l.v6 as i32);
            return Some(532);
        }
        532 => {
            return Some(if true { 533 } else { 1656 });
        }
        533 => {
            l.v757 = ((l.v29 as i64) as f32);
            l.v74 = (l.v27 as i64);
            let _ = sub_3e5010(&[l.src, l.v856]);
            let _ = (0_i64, (l.src.wrapping_add(8_i64)));
            return Some(if ((l.src.wrapping_add(8_i64)) == -1_i64) { 534 } else { 536 });
        }
        534 => {
            let _ = (((0_i64 as u32) as i64), -1_i64);
            let _ = ((l.v93 as i64), (l.v815 as i64));
            l.v27 = (l.v74 as u64);
            l.v78 = (l.v853 as i32);
            return Some(912);
        }
        535 => {
            return Some(536);
        }
        536 => {
            l.v27 = ((l.src.wrapping_add(16_i64)) as u64);
            return Some(if ((l.src.wrapping_add(16_i64)) >= ((l.v7 as i64).wrapping_add(88992_i64))) { 537 } else { 539 });
        }
        537 => {
            return Some(1630);
        }
        538 => {
            return Some(539);
        }
        539 => {
            l.v77 = (((l.v7 as i64).wrapping_add(89120_i64)) as u64);
            return Some(if ((l.src.wrapping_add(16_i64)) >= (l.v77 as i64)) { 540 } else { 542 });
        }
        540 => {
            return Some(968);
        }
        541 => {
            return Some(542);
        }
        542 => {
            l.v809 = l.src;
            l.v835 = ((l.src.wrapping_add(12_i64)) as i32);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | (((l.src.wrapping_add(24_i64)) as u16) as i64)));
            l.v788 = ((l.src.wrapping_add(26_i64)) as u16);
            l.v78 = ((l.src.wrapping_add(28_i64)) as i32);
            l.v815 = ((l.src.wrapping_add(32_i64)) as f64);
            l.v79 = ((l.v7 as i64).wrapping_add(89112_i64));
            l.v80 = (160_i64.wrapping_mul((l.src.wrapping_add(16_i64))));
            l.v81 = ((l.v79.wrapping_add(((160_i64.wrapping_mul((l.src.wrapping_add(16_i64)))).wrapping_add(73_i64)))) as i32);
            l.v82 = ((160_i64.wrapping_mul((l.src.wrapping_add(16_i64)))).wrapping_add(l.v79));
            return Some(if ((l.v81 as i64) != 15_i64) { 543 } else { 637 });
        }
        543 => {
            return Some(if ((l.v81 as i64) != 0_i64) { 544 } else { 546 });
        }
        544 => {
            return Some(915);
        }
        545 => {
            return Some(546);
        }
        546 => {
            l.v83 = (l.v82.wrapping_add(8_i64));
            return Some(if (l.v83 != 0_i64) { 547 } else { 636 });
        }
        547 => {
            l.v84 = (l.v82.wrapping_add(5_i64));
            let _ = (0_i64, (l.v82.wrapping_add(6_i64)));
            let _ = (0_i64, 0_i64);
            l.v85 = -5935253414379427483_i64;
            return Some(548);
        }
        548 => {
            return Some(if true { 549 } else { 624 });
        }
        549 => {
            l.v86 = ((0_i64 & l.v85) as u64);
            l.v87 = (_mm_loadu_si128(&[(l.v84.wrapping_add((l.v86 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v87 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 550 } else { 552 });
        }
        550 => {
            return Some(624);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v87 as i64), -1_i64])]) != 0_i64) { 554 } else { 623 });
        }
        554 => {
            let _ = (0_i64, 0_i64);
            l.v94 = -5936214387542294672_i64;
            return Some(555);
        }
        555 => {
            return Some(if true { 556 } else { 613 });
        }
        556 => {
            l.v95 = ((0_i64 & l.v94) as u64);
            l.v96 = (_mm_loadu_si128(&[(l.v84.wrapping_add((l.v95 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v96 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 557 } else { 559 });
        }
        557 => {
            return Some(613);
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

// split-helper 15/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part14(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v96 as i64), -1_i64])]) != 0_i64) { 561 } else { 612 });
        }
        561 => {
            let _ = (0_i64, 0_i64);
            l.v100 = -5937170962658649017_i64;
            return Some(562);
        }
        562 => {
            return Some(if true { 563 } else { 602 });
        }
        563 => {
            l.v101 = ((0_i64 & l.v100) as u64);
            l.v102 = (_mm_loadu_si128(&[(l.v84.wrapping_add((l.v101 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v102 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 564 } else { 566 });
        }
        564 => {
            return Some(602);
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v102 as i64), -1_i64])]) != 0_i64) { 568 } else { 601 });
        }
        568 => {
            l.v89 = (0_i64 as u64);
            l.v90 = (l.v27 as i64);
            let _ = (0_i64, 0_i64);
            l.v106 = -5938123139728490518_i64;
            return Some(569);
        }
        569 => {
            return Some(if true { 570 } else { 591 });
        }
        570 => {
            let _ = (0_i64, (0_i64 & l.v106));
            l.v108 = (_mm_loadu_si128(&[(l.v84.wrapping_add(0_i64))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v108 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 571 } else { 573 });
        }
        571 => {
            return Some(591);
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(574);
        }
        574 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v108 as i64), -1_i64])]) != 0_i64) { 575 } else { 590 });
        }
        575 => {
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v84])])));
            let _ = (0_i64, (l.v84.wrapping_add(1_i64)));
            let _ = (0_i64, (l.v89 as i64));
            return Some(576);
        }
        576 => {
            return Some(if true { 577 } else { 588 });
        }
        577 => {
            return Some(578);
        }
        578 => {
            return Some(if (0_i64 == 0_i64) { 579 } else { 581 });
        }
        579 => {
            l.v111 = (_mm_load_si128(&[0_i64]) as i128);
            l.v84 = (l.v84 as i64).wrapping_sub(8_i64);
            let _ = (0_i64, 16_i64);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v111 as i64)]));
            return Some(578);
        }
        580 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(578);
        }
        581 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((((l.v84.wrapping_add(-2_i64)).wrapping_sub((8_i64.wrapping_mul(0_i64)))) != 0_i64) && ((l.v84.wrapping_add(((-4_i64.wrapping_mul(0_i64)).wrapping_sub(1_i64)))) == 19_i64)) { 582 } else { 584 });
        }
        582 => {
            return Some(588);
        }
        583 => {
            return Some(584);
        }
        584 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v83 = (l.v83 as i64).wrapping_sub(1_i64) as i64;
            l.v27 = (l.v90 as u64);
            let _ = (0_i64, (l.src.wrapping_add(8_i64)));
            return Some(if (l.v83 == 0_i64) { 585 } else { 587 });
        }
        585 => {
            return Some(638);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(576);
        }
        588 => {
            l.v27 = (l.v90 as u64);
            let _ = (((0_i64 as u32) as i64), (l.src.wrapping_add(8_i64)));
            return Some(915);
        }
        589 => {
            return Some(590);
        }
        590 => {
            l.v106 = (0_i64.wrapping_add((0_i64.wrapping_add(16_i64))));
            let _ = (0_i64, 16_i64);
            return Some(569);
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(if true { 593 } else { 600 });
        }
        593 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (8_i64.wrapping_mul((0_i64 & (0_i64.wrapping_add(0_i64))))));
            return Some(if ((((l.v84.wrapping_add(-4_i64)).wrapping_sub(0_i64)) == 1_i64) && (((l.v84.wrapping_add(-3_i64)).wrapping_sub(0_i64)) == 544_i64)) { 594 } else { 596 });
        }
        594 => {
            return Some(634);
        }
        595 => {
            return Some(596);
        }
        596 => {
            l.v110 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v110 = ((((((l.v110 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v110 as i64));
            return Some(if ((l.v110 as i64) == 0_i64) { 597 } else { 599 });
        }
        597 => {
            return Some(574);
        }
        598 => {
            return Some(599);
        }
        599 => {
            return Some(592);
        }
        _ => None,
    }
}

// split-helper 16/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part15(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            l.v100 = (0_i64.wrapping_add(((l.v101 as i64).wrapping_add(16_i64))));
            let _ = (0_i64, 16_i64);
            return Some(562);
        }
        602 => {
            return Some(603);
        }
        603 => {
            return Some(if true { 604 } else { 611 });
        }
        604 => {
            l.v89 = (0_i64 as u64);
            l.v90 = (l.v27 as i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v104 = (8_i64.wrapping_mul((0_i64 & ((l.v101 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v84.wrapping_add((({ let _d = -2_i64; if _d == 0 { 0_i64 } else { l.v104.wrapping_div(_d) } }).wrapping_sub(4_i64)))) == 1_i64) && ((l.v84.wrapping_add((({ let _d = -2_i64; if _d == 0 { 0_i64 } else { l.v104.wrapping_div(_d) } }).wrapping_sub(3_i64)))) == 545_i64)) { 605 } else { 607 });
        }
        605 => {
            return Some(634);
        }
        606 => {
            return Some(607);
        }
        607 => {
            l.v105 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v105 = ((((((l.v105 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v67 = ((if ((l.v105 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v105 as i64));
            l.v27 = (l.v90 as u64);
            let _ = (0_i64, (l.v89 as i64));
            return Some(if ((l.v67 as i64) != 0_i64) { 608 } else { 610 });
        }
        608 => {
            return Some(567);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(603);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.v94 = (0_i64.wrapping_add(((l.v95 as i64).wrapping_add(16_i64))));
            let _ = (0_i64, 16_i64);
            return Some(555);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(if true { 615 } else { 622 });
        }
        615 => {
            l.v89 = (0_i64 as u64);
            l.v90 = (l.v27 as i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v98 = (8_i64.wrapping_mul((0_i64 & ((l.v95 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v84.wrapping_add((({ let _d = -2_i64; if _d == 0 { 0_i64 } else { l.v98.wrapping_div(_d) } }).wrapping_sub(4_i64)))) == 1_i64) && ((l.v84.wrapping_add((({ let _d = -2_i64; if _d == 0 { 0_i64 } else { l.v98.wrapping_div(_d) } }).wrapping_sub(3_i64)))) == 546_i64)) { 616 } else { 618 });
        }
        616 => {
            return Some(634);
        }
        617 => {
            return Some(618);
        }
        618 => {
            l.v99 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v99 = ((((((l.v99 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v67 = ((if ((l.v99 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v99 as i64));
            l.v27 = (l.v90 as u64);
            let _ = (0_i64, (l.v89 as i64));
            return Some(if ((l.v67 as i64) != 0_i64) { 619 } else { 621 });
        }
        619 => {
            return Some(560);
        }
        620 => {
            return Some(621);
        }
        621 => {
            return Some(614);
        }
        622 => {
            return Some(623);
        }
        623 => {
            l.v85 = (0_i64.wrapping_add(((l.v86 as i64).wrapping_add(16_i64))));
            let _ = (0_i64, 16_i64);
            return Some(548);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(if true { 626 } else { 633 });
        }
        626 => {
            l.v89 = (0_i64 as u64);
            l.v90 = (l.v27 as i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v91 = (8_i64.wrapping_mul((0_i64 & ((l.v86 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v84.wrapping_add((({ let _d = -2_i64; if _d == 0 { 0_i64 } else { l.v91.wrapping_div(_d) } }).wrapping_sub(4_i64)))) == 1_i64) && ((l.v84.wrapping_add((({ let _d = -2_i64; if _d == 0 { 0_i64 } else { l.v91.wrapping_div(_d) } }).wrapping_sub(3_i64)))) == 547_i64)) { 627 } else { 629 });
        }
        627 => {
            return Some(633);
        }
        628 => {
            return Some(629);
        }
        629 => {
            l.v92 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v92 = ((((((l.v92 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v67 = ((if ((l.v92 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v92 as i64));
            l.v27 = (l.v90 as u64);
            let _ = (0_i64, (l.v89 as i64));
            return Some(if ((l.v67 as i64) != 0_i64) { 630 } else { 632 });
        }
        630 => {
            return Some(553);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(625);
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v27 = (l.v90 as u64);
            let _ = (((0_i64 as u32) as i64), (l.src.wrapping_add(8_i64)));
            let _ = (0_i64, (l.v89 as i64));
            return Some(915);
        }
        635 => {
            return Some(636);
        }
        636 => {
            return Some(637);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(if ((l.src.wrapping_add(24_i64)) != 4_i64) { 639 } else { 641 });
        }
        639 => {
            l.v93 = ((l.src.wrapping_add(32_i64)) as u64);
            return Some(912);
        }
        _ => None,
    }
}

// split-helper 17/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part16(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            l.v93 = (((l.src.wrapping_add(32_i64)) & -4294967296_i64) as u64);
            return Some(if ((l.src.wrapping_add(26_i64)) == 8_i64) { 642 } else { 773 });
        }
        642 => {
            return Some(if ((l.src.wrapping_add(28_i64)) == ((1.0_f64).to_bits() as i64)) { 643 } else { 689 });
        }
        643 => {
            return Some(if ((l.v82.wrapping_add(13_i64)) != 0_i64) { 644 } else { 667 });
        }
        644 => {
            l.v132 = (l.v82.wrapping_add(10_i64));
            l.v133 = (l.v82.wrapping_add(11_i64));
            l.v134 = 0_i64;
            l.v135 = -5937170962658649017_i64;
            return Some(645);
        }
        645 => {
            return Some(if true { 646 } else { 654 });
        }
        646 => {
            l.v136 = (l.v133 & l.v135);
            l.v137 = (_mm_loadu_si128(&[(l.v132.wrapping_add(l.v136))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v137 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 647 } else { 649 });
        }
        647 => {
            return Some(654);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(650);
        }
        650 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v137 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 651 } else { 653 });
        }
        651 => {
            return Some(668);
        }
        652 => {
            return Some(653);
        }
        653 => {
            l.v135 = (l.v134.wrapping_add((l.v136.wrapping_add(16_i64))));
            l.v134 = (l.v134 as i64).wrapping_add(16_i64);
            return Some(645);
        }
        654 => {
            return Some(655);
        }
        655 => {
            return Some(if true { 656 } else { 663 });
        }
        656 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v133 & (l.v136.wrapping_add(0_i64))))));
            return Some(if (((l.v132.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == 1_i64) && ((l.v132.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(38_i64)))) == 545_i64)) { 657 } else { 659 });
        }
        657 => {
            return Some(663);
        }
        658 => {
            return Some(659);
        }
        659 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 660 } else { 662 });
        }
        660 => {
            return Some(650);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(655);
        }
        663 => {
            l.v155 = ((l.v132.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) as i8);
            l.v156 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v157 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v157 == (l.v156 as i64)) { 664 } else { 666 });
        }
        664 => {
            return Some(665);
        }
        665 => {
            l.v187 = (l.v27 as i64);
            l.v188 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v188 as i64));
            l.v27 = (l.v187 as u64);
            l.v156 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v157 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(666);
        }
        666 => {
            return Some(672);
        }
        667 => {
            return Some(668);
        }
        668 => {
            l.v155 = (0_i64 as i8);
            l.v156 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v157 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v157 == (l.v156 as i64)) { 669 } else { 671 });
        }
        669 => {
            return Some(665);
        }
        670 => {
            return Some(671);
        }
        671 => {
            return Some(672);
        }
        672 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v157.wrapping_add(1_i64)));
            l.v158 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v157)) as u64);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((0_i64 as u16) as i64)));
            l.v159 = (0_i64 as u64);
            return Some(if ((l.v158 as i64) >= (l.v156 as i64)) { 673 } else { 674 });
        }
        673 => {
            l.v159 = ((l.v156 as i64) as u64);
            return Some(674);
        }
        674 => {
            l.v160 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v161 = (5_i64.wrapping_mul(((l.v158 as i64).wrapping_sub((l.v159 as i64)))));
            let _ = ((l.v160.wrapping_add((8_i64.wrapping_mul(l.v161)))), l.v809);
            let _ = ((l.v160.wrapping_add(((8_i64.wrapping_mul(l.v161)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v160.wrapping_add(((8_i64.wrapping_mul(l.v161)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v160.wrapping_add(((8_i64.wrapping_mul(l.v161)).wrapping_add(24_i64)))), 4575657221409472515_i64);
            let _ = ((l.v160.wrapping_add(((8_i64.wrapping_mul(l.v161)).wrapping_add(32_i64)))), 0_i64);
            l.v788 = (1_i64 as u16);
            return Some(if ((l.v155 as i64) != 0_i64) { 675 } else { 688 });
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v162 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v163 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v163 == (l.v162 as i64)) { 677 } else { 678 });
        }
        677 => {
            l.v313 = (l.v27 as i64);
            l.v314 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v314 as i64));
            l.v27 = (l.v313 as u64);
            l.v162 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v163 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(678);
        }
        678 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v163.wrapping_add(1_i64)));
            l.v164 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v163)) as u64);
            l.v165 = (0_i64 as u64);
            return Some(if ((l.v164 as i64) >= (l.v162 as i64)) { 679 } else { 680 });
        }
        679 => {
            l.v165 = ((l.v162 as i64) as u64);
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part17(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v166 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v167 = (5_i64.wrapping_mul(((l.v164 as i64).wrapping_sub((l.v165 as i64)))));
            let _ = ((l.v166.wrapping_add((8_i64.wrapping_mul(l.v167)))), l.v809);
            let _ = ((l.v166.wrapping_add(((8_i64.wrapping_mul(l.v167)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v166.wrapping_add(((8_i64.wrapping_mul(l.v167)).wrapping_add(12_i64)))), (l.v835 as i64));
            let _ = ((l.v166.wrapping_add(((8_i64.wrapping_mul(l.v167)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v166.wrapping_add(((8_i64.wrapping_mul(l.v167)).wrapping_add(24_i64)))), l.v794);
            let _ = ((l.v166.wrapping_add(((8_i64.wrapping_mul(l.v167)).wrapping_add(26_i64)))), 0_i64);
            let _ = ((l.v166.wrapping_add(((8_i64.wrapping_mul(l.v167)).wrapping_add(30_i64)))), 16_i64);
            let _ = ((l.v166.wrapping_add(((8_i64.wrapping_mul(l.v167)).wrapping_add(32_i64)))), (l.v93 as i64));
            return Some(681);
        }
        681 => {
            l.v151 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v152 = ((l.v7 as i64).wrapping_add(89096_i64));
            l.v153 = (545_i64 as i16);
            l.v154 = (17_i64 as i16);
            l.v78 = (1114657_i64 as i32);
            return Some(682);
        }
        682 => {
            return Some(if (l.v152 == (l.v151 as i64)) { 683 } else { 684 });
        }
        683 => {
            l.v853 = (((((l.v853 as i64) >> 32) << 32) | (((l.v78 as i64) as u32) as i64)));
            l.v243 = (l.v27 as i64);
            l.v244 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            l.v78 = (l.v853 as i32);
            let _ = (((0_i64 as u32) as i64), (l.v244 as i64));
            l.v27 = (l.v243 as u64);
            l.v151 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v152 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(684);
        }
        684 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v152.wrapping_add(1_i64)));
            l.v168 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v152)) as u64);
            l.v169 = (0_i64 as u64);
            return Some(if ((l.v168 as i64) >= (l.v151 as i64)) { 685 } else { 686 });
        }
        685 => {
            l.v169 = ((l.v151 as i64) as u64);
            return Some(686);
        }
        686 => {
            l.v170 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v171 = (5_i64.wrapping_mul(((l.v168 as i64).wrapping_sub((l.v169 as i64)))));
            let _ = ((l.v170.wrapping_add((8_i64.wrapping_mul(l.v171)))), l.v809);
            let _ = ((l.v170.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v170.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v170.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(24_i64)))), 3_i64);
            let _ = ((l.v170.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(26_i64)))), (l.v154 as i64));
            let _ = ((l.v170.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(28_i64)))), 0_i64);
            let _ = ((l.v170.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(32_i64)))), 1_i64);
            let _ = ((l.v170.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(34_i64)))), (l.v153 as i64));
            l.v788 = (1_i64 as u16);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((2_i64 as u16) as i64)));
            return Some(912);
        }
        687 => {
            return Some(688);
        }
        688 => {
            return Some(771);
        }
        689 => {
            return Some(if ((l.v82.wrapping_add(13_i64)) != 0_i64) { 690 } else { 745 });
        }
        690 => {
            l.v178 = (l.v82.wrapping_add(10_i64));
            l.v179 = (l.v82.wrapping_add(11_i64));
            let _ = (0_i64, 0_i64);
            l.v180 = -5938123139728490518_i64;
            return Some(691);
        }
        691 => {
            return Some(if true { 692 } else { 703 });
        }
        692 => {
            let _ = (0_i64, (l.v179 & l.v180));
            l.v181 = (_mm_loadu_si128(&[(l.v178.wrapping_add(0_i64))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v181 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 693 } else { 695 });
        }
        693 => {
            return Some(703);
        }
        694 => {
            return Some(695);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v181 as i64), -1_i64])]) != 0_i64) { 697 } else { 702 });
        }
        697 => {
            l.v189 = (0_i64 as i8);
            return Some(if ((l.src.wrapping_add(28_i64)) == ((-1.0_f64).to_bits() as i64)) { 698 } else { 700 });
        }
        698 => {
            return Some(751);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(714);
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v180 = (0_i64.wrapping_add((0_i64.wrapping_add(16_i64))));
            let _ = (0_i64, 16_i64);
            return Some(691);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(if true { 705 } else { 712 });
        }
        705 => {
            l.v183 = (0_i64 as u32);
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v179 & (0_i64.wrapping_add(0_i64))))));
            return Some(if (((l.v178.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == 1_i64) && ((l.v178.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(38_i64)))) == 544_i64)) { 706 } else { 708 });
        }
        706 => {
            return Some(712);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v184 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v184 = ((((((l.v184 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v67 = ((if ((l.v184 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v184 as i64));
            let _ = (0_i64, (l.v183 as i64));
            return Some(if ((l.v67 as i64) != 0_i64) { 709 } else { 711 });
        }
        709 => {
            return Some(696);
        }
        710 => {
            return Some(711);
        }
        711 => {
            return Some(704);
        }
        712 => {
            l.v189 = ((l.v178.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) as i8);
            let _ = (((0_i64 as u32) as i64), (l.v183 as i64));
            return Some(if ((l.src.wrapping_add(28_i64)) != ((-1.0_f64).to_bits() as i64)) { 713 } else { 744 });
        }
        713 => {
            return Some(714);
        }
        714 => {
            l.v237 = (l.v82.wrapping_add(10_i64));
            l.v238 = (l.v82.wrapping_add(11_i64));
            l.v239 = 0_i64;
            l.v240 = -5937170962658649017_i64;
            return Some(715);
        }
        715 => {
            return Some(if true { 716 } else { 727 });
        }
        716 => {
            l.v241 = (l.v238 & l.v240);
            l.v242 = (_mm_loadu_si128(&[(l.v237.wrapping_add(l.v241))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v242 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 717 } else { 719 });
        }
        717 => {
            return Some(727);
        }
        718 => {
            return Some(719);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part18(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v242 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 721 } else { 726 });
        }
        721 => {
            return Some(if ((l.v189 as i64) == 0_i64) { 722 } else { 724 });
        }
        722 => {
            return Some(747);
        }
        723 => {
            return Some(724);
        }
        724 => {
            l.v227 = (0_i64 as i8);
            return Some(763);
        }
        725 => {
            return Some(726);
        }
        726 => {
            l.v240 = (l.v239.wrapping_add((l.v241.wrapping_add(16_i64))));
            l.v239 = (l.v239 as i64).wrapping_add(16_i64);
            return Some(715);
        }
        727 => {
            return Some(728);
        }
        728 => {
            return Some(if true { 729 } else { 736 });
        }
        729 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v238 & (l.v241.wrapping_add(0_i64))))));
            return Some(if (((l.v237.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == 1_i64) && ((l.v237.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(38_i64)))) == 545_i64)) { 730 } else { 732 });
        }
        730 => {
            return Some(736);
        }
        731 => {
            return Some(732);
        }
        732 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 733 } else { 735 });
        }
        733 => {
            return Some(720);
        }
        734 => {
            return Some(735);
        }
        735 => {
            return Some(728);
        }
        736 => {
            l.v227 = ((l.v237.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) as i8);
            return Some(if ((l.v189 as i64) != 0_i64) { 737 } else { 739 });
        }
        737 => {
            return Some(763);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(if ((l.v227 as i64) != 0_i64) { 740 } else { 742 });
        }
        740 => {
            return Some(681);
        }
        741 => {
            return Some(742);
        }
        742 => {
            return Some(747);
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(750);
        }
        745 => {
            return Some(if ((l.src.wrapping_add(28_i64)) != ((-1.0_f64).to_bits() as i64)) { 746 } else { 749 });
        }
        746 => {
            return Some(747);
        }
        747 => {
            l.v788 = (1_i64 as u16);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((7_i64 as u16) as i64)));
            l.v78 = (1114657_i64 as i32);
            return Some(912);
        }
        748 => {
            return Some(749);
        }
        749 => {
            l.v189 = (0_i64 as i8);
            return Some(750);
        }
        750 => {
            return Some(751);
        }
        751 => {
            l.v218 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v219 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v219 == (l.v218 as i64)) { 752 } else { 753 });
        }
        752 => {
            l.v319 = (l.v27 as i64);
            l.v320 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v320 as i64));
            l.v27 = (l.v319 as u64);
            l.v218 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v219 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(753);
        }
        753 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v219.wrapping_add(1_i64)));
            l.v220 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v219)) as u64);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((0_i64 as u16) as i64)));
            l.v221 = (0_i64 as u64);
            return Some(if ((l.v220 as i64) >= (l.v218 as i64)) { 754 } else { 755 });
        }
        754 => {
            l.v221 = ((l.v218 as i64) as u64);
            return Some(755);
        }
        755 => {
            l.v222 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v223 = (5_i64.wrapping_mul(((l.v220 as i64).wrapping_sub((l.v221 as i64)))));
            let _ = ((l.v222.wrapping_add((8_i64.wrapping_mul(l.v223)))), l.v809);
            let _ = ((l.v222.wrapping_add(((8_i64.wrapping_mul(l.v223)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v222.wrapping_add(((8_i64.wrapping_mul(l.v223)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v222.wrapping_add(((8_i64.wrapping_mul(l.v223)).wrapping_add(24_i64)))), 4575657221409538051_i64);
            let _ = ((l.v222.wrapping_add(((8_i64.wrapping_mul(l.v223)).wrapping_add(32_i64)))), 0_i64);
            return Some(if ((l.v189 as i64) == 0_i64) { 756 } else { 758 });
        }
        756 => {
            l.v788 = (1_i64 as u16);
            l.v78 = (1114657_i64 as i32);
            return Some(912);
        }
        757 => {
            return Some(758);
        }
        758 => {
            l.v224 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v225 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v225 == (l.v224 as i64)) { 759 } else { 760 });
        }
        759 => {
            l.v327 = (l.v27 as i64);
            l.v328 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v328 as i64));
            l.v27 = (l.v327 as u64);
            l.v224 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v225 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part19(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v225.wrapping_add(1_i64)));
            l.v226 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v225)) as u64);
            l.v227 = (0_i64 as i8);
            l.v228 = (0_i64 as u64);
            return Some(if ((l.v226 as i64) >= (l.v224 as i64)) { 761 } else { 762 });
        }
        761 => {
            l.v228 = ((l.v224 as i64) as u64);
            return Some(762);
        }
        762 => {
            l.v229 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v230 = (5_i64.wrapping_mul(((l.v226 as i64).wrapping_sub((l.v228 as i64)))));
            let _ = ((l.v229.wrapping_add((8_i64.wrapping_mul(l.v230)))), l.v809);
            let _ = ((l.v229.wrapping_add(((8_i64.wrapping_mul(l.v230)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v229.wrapping_add(((8_i64.wrapping_mul(l.v230)).wrapping_add(12_i64)))), (l.v835 as i64));
            let _ = ((l.v229.wrapping_add(((8_i64.wrapping_mul(l.v230)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v229.wrapping_add(((8_i64.wrapping_mul(l.v230)).wrapping_add(24_i64)))), 4787415361323008_i64);
            let _ = ((l.v229.wrapping_add(((8_i64.wrapping_mul(l.v230)).wrapping_add(32_i64)))), (l.v93 as i64));
            return Some(763);
        }
        763 => {
            l.v231 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v232 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v232 == (l.v231 as i64)) { 764 } else { 765 });
        }
        764 => {
            l.v321 = (l.v27 as i64);
            l.v322 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v322 as i64));
            l.v27 = (l.v321 as u64);
            l.v231 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v232 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(765);
        }
        765 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v232.wrapping_add(1_i64)));
            l.v233 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v232)) as u64);
            l.v234 = (0_i64 as u64);
            return Some(if ((l.v233 as i64) >= (l.v231 as i64)) { 766 } else { 767 });
        }
        766 => {
            l.v234 = ((l.v231 as i64) as u64);
            return Some(767);
        }
        767 => {
            l.v235 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v236 = (5_i64.wrapping_mul(((l.v233 as i64).wrapping_sub((l.v234 as i64)))));
            let _ = ((l.v235.wrapping_add((8_i64.wrapping_mul(l.v236)))), l.v809);
            let _ = ((l.v235.wrapping_add(((8_i64.wrapping_mul(l.v236)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v235.wrapping_add(((8_i64.wrapping_mul(l.v236)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v235.wrapping_add(((8_i64.wrapping_mul(l.v236)).wrapping_add(24_i64)))), 1048579_i64);
            let _ = ((l.v235.wrapping_add(((8_i64.wrapping_mul(l.v236)).wrapping_add(32_i64)))), 0_i64);
            l.v788 = (1_i64 as u16);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((2_i64 as u16) as i64)));
            return Some(if ((l.v227 as i64) != 0_i64) { 768 } else { 770 });
        }
        768 => {
            return Some(676);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(771);
        }
        771 => {
            l.v78 = (1049120_i64 as i32);
            return Some(912);
        }
        772 => {
            return Some(773);
        }
        773 => {
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((4_i64 as u16) as i64)));
            return Some(if ((l.src.wrapping_add(26_i64)) == 7_i64) { 774 } else { 914 });
        }
        774 => {
            return Some(if ((l.src.wrapping_add(28_i64)) == ((1.0_f64).to_bits() as i64)) { 775 } else { 817 });
        }
        775 => {
            return Some(if ((l.v82.wrapping_add(13_i64)) != 0_i64) { 776 } else { 799 });
        }
        776 => {
            l.v112 = (l.v82.wrapping_add(10_i64));
            l.v113 = (l.v82.wrapping_add(11_i64));
            l.v114 = 0_i64;
            l.v115 = -5936214387542294672_i64;
            return Some(777);
        }
        777 => {
            return Some(if true { 778 } else { 786 });
        }
        778 => {
            l.v116 = (l.v113 & l.v115);
            l.v117 = (_mm_loadu_si128(&[(l.v112.wrapping_add(l.v116))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v117 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 779 } else { 781 });
        }
        779 => {
            return Some(786);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(782);
        }
        782 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v117 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 783 } else { 785 });
        }
        783 => {
            return Some(800);
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v115 = (l.v114.wrapping_add((l.v116.wrapping_add(16_i64))));
            l.v114 = (l.v114 as i64).wrapping_add(16_i64);
            return Some(777);
        }
        786 => {
            return Some(787);
        }
        787 => {
            return Some(if true { 788 } else { 795 });
        }
        788 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v113 & (l.v116.wrapping_add(0_i64))))));
            return Some(if (((l.v112.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == 1_i64) && ((l.v112.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(38_i64)))) == 546_i64)) { 789 } else { 791 });
        }
        789 => {
            return Some(795);
        }
        790 => {
            return Some(791);
        }
        791 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 792 } else { 794 });
        }
        792 => {
            return Some(782);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(787);
        }
        795 => {
            l.v138 = ((l.v112.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) as i8);
            l.v139 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v140 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v140 == (l.v139 as i64)) { 796 } else { 798 });
        }
        796 => {
            return Some(797);
        }
        797 => {
            l.v185 = (l.v27 as i64);
            l.v186 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v186 as i64));
            l.v27 = (l.v185 as u64);
            l.v139 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v140 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(798);
        }
        798 => {
            return Some(804);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part20(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v138 = (0_i64 as i8);
            l.v139 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v140 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v140 == (l.v139 as i64)) { 801 } else { 803 });
        }
        801 => {
            return Some(797);
        }
        802 => {
            return Some(803);
        }
        803 => {
            return Some(804);
        }
        804 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v140.wrapping_add(1_i64)));
            l.v141 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v140)) as u64);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((0_i64 as u16) as i64)));
            l.v142 = (0_i64 as u64);
            return Some(if ((l.v141 as i64) >= (l.v139 as i64)) { 805 } else { 806 });
        }
        805 => {
            l.v142 = ((l.v139 as i64) as u64);
            return Some(806);
        }
        806 => {
            l.v143 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v144 = (5_i64.wrapping_mul(((l.v141 as i64).wrapping_sub((l.v142 as i64)))));
            let _ = ((l.v143.wrapping_add((8_i64.wrapping_mul(l.v144)))), l.v809);
            let _ = ((l.v143.wrapping_add(((8_i64.wrapping_mul(l.v144)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v143.wrapping_add(((8_i64.wrapping_mul(l.v144)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v143.wrapping_add(((8_i64.wrapping_mul(l.v144)).wrapping_add(24_i64)))), 4575657221409669123_i64);
            let _ = ((l.v143.wrapping_add(((8_i64.wrapping_mul(l.v144)).wrapping_add(32_i64)))), 0_i64);
            l.v788 = (1_i64 as u16);
            return Some(if ((l.v138 as i64) != 0_i64) { 807 } else { 815 });
        }
        807 => {
            return Some(808);
        }
        808 => {
            l.v145 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v146 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v146 == (l.v145 as i64)) { 809 } else { 810 });
        }
        809 => {
            l.v315 = (l.v27 as i64);
            l.v316 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v316 as i64));
            l.v27 = (l.v315 as u64);
            l.v145 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v146 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(810);
        }
        810 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v146.wrapping_add(1_i64)));
            l.v147 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v146)) as u64);
            l.v148 = (0_i64 as u64);
            return Some(if ((l.v147 as i64) >= (l.v145 as i64)) { 811 } else { 812 });
        }
        811 => {
            l.v148 = ((l.v145 as i64) as u64);
            return Some(812);
        }
        812 => {
            l.v149 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v150 = (5_i64.wrapping_mul(((l.v147 as i64).wrapping_sub((l.v148 as i64)))));
            let _ = ((l.v149.wrapping_add((8_i64.wrapping_mul(l.v150)))), l.v809);
            let _ = ((l.v149.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v149.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(12_i64)))), (l.v835 as i64));
            let _ = ((l.v149.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v149.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(24_i64)))), l.v794);
            let _ = ((l.v149.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(26_i64)))), 0_i64);
            let _ = ((l.v149.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(30_i64)))), 19_i64);
            let _ = ((l.v149.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(32_i64)))), (l.v93 as i64));
            return Some(813);
        }
        813 => {
            l.v151 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v152 = ((l.v7 as i64).wrapping_add(89096_i64));
            l.v153 = (546_i64 as i16);
            l.v154 = (18_i64 as i16);
            l.v78 = (1180194_i64 as i32);
            return Some(682);
        }
        814 => {
            return Some(815);
        }
        815 => {
            return Some(816);
        }
        816 => {
            l.v78 = (1245731_i64 as i32);
            return Some(911);
        }
        817 => {
            return Some(if ((l.src.wrapping_add(28_i64)) == ((-1.0_f64).to_bits() as i64)) { 818 } else { 861 });
        }
        818 => {
            return Some(if ((l.v82.wrapping_add(13_i64)) != 0_i64) { 819 } else { 839 });
        }
        819 => {
            l.v172 = (l.v82.wrapping_add(10_i64));
            l.v173 = (l.v82.wrapping_add(11_i64));
            l.v174 = 0_i64;
            l.v175 = -5935253414379427483_i64;
            return Some(820);
        }
        820 => {
            return Some(if true { 821 } else { 829 });
        }
        821 => {
            l.v176 = (l.v173 & l.v175);
            l.v177 = (_mm_loadu_si128(&[(l.v172.wrapping_add(l.v176))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v177 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 822 } else { 824 });
        }
        822 => {
            return Some(829);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(825);
        }
        825 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v177 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 826 } else { 828 });
        }
        826 => {
            return Some(840);
        }
        827 => {
            return Some(828);
        }
        828 => {
            l.v175 = (l.v174.wrapping_add((l.v176.wrapping_add(16_i64))));
            l.v174 = (l.v174 as i64).wrapping_add(16_i64);
            return Some(820);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(if true { 831 } else { 838 });
        }
        831 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v173 & (l.v176.wrapping_add(0_i64))))));
            return Some(if (((l.v172.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == 1_i64) && ((l.v172.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(38_i64)))) == 547_i64)) { 832 } else { 834 });
        }
        832 => {
            return Some(838);
        }
        833 => {
            return Some(834);
        }
        834 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 835 } else { 837 });
        }
        835 => {
            return Some(825);
        }
        836 => {
            return Some(837);
        }
        837 => {
            return Some(830);
        }
        838 => {
            l.v190 = ((l.v172.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) as i8);
            return Some(841);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part21(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            l.v190 = (0_i64 as i8);
            return Some(841);
        }
        841 => {
            l.v199 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v200 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v200 == (l.v199 as i64)) { 842 } else { 843 });
        }
        842 => {
            l.v317 = (l.v27 as i64);
            l.v318 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v318 as i64));
            l.v27 = (l.v317 as u64);
            l.v199 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v200 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(843);
        }
        843 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v200.wrapping_add(1_i64)));
            l.v201 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v200)) as u64);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((0_i64 as u16) as i64)));
            l.v202 = (0_i64 as u64);
            return Some(if ((l.v201 as i64) >= (l.v199 as i64)) { 844 } else { 845 });
        }
        844 => {
            l.v202 = ((l.v199 as i64) as u64);
            return Some(845);
        }
        845 => {
            l.v203 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v204 = (5_i64.wrapping_mul(((l.v201 as i64).wrapping_sub((l.v202 as i64)))));
            let _ = ((l.v203.wrapping_add((8_i64.wrapping_mul(l.v204)))), l.v809);
            let _ = ((l.v203.wrapping_add(((8_i64.wrapping_mul(l.v204)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v203.wrapping_add(((8_i64.wrapping_mul(l.v204)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v203.wrapping_add(((8_i64.wrapping_mul(l.v204)).wrapping_add(24_i64)))), 4575657221409603587_i64);
            let _ = ((l.v203.wrapping_add(((8_i64.wrapping_mul(l.v204)).wrapping_add(32_i64)))), 0_i64);
            return Some(if ((l.v190 as i64) != 0_i64) { 846 } else { 860 });
        }
        846 => {
            l.v205 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v206 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v206 == (l.v205 as i64)) { 847 } else { 848 });
        }
        847 => {
            l.v325 = (l.v27 as i64);
            l.v326 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v326 as i64));
            l.v27 = (l.v325 as u64);
            l.v205 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v206 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(848);
        }
        848 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v206.wrapping_add(1_i64)));
            l.v207 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v206)) as u64);
            l.v208 = (0_i64 as i8);
            l.v209 = (0_i64 as u64);
            return Some(if ((l.v207 as i64) >= (l.v205 as i64)) { 849 } else { 850 });
        }
        849 => {
            l.v209 = ((l.v205 as i64) as u64);
            return Some(850);
        }
        850 => {
            l.v210 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v211 = (5_i64.wrapping_mul(((l.v207 as i64).wrapping_sub((l.v209 as i64)))));
            let _ = ((l.v210.wrapping_add((8_i64.wrapping_mul(l.v211)))), l.v809);
            let _ = ((l.v210.wrapping_add(((8_i64.wrapping_mul(l.v211)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v210.wrapping_add(((8_i64.wrapping_mul(l.v211)).wrapping_add(12_i64)))), (l.v835 as i64));
            let _ = ((l.v210.wrapping_add(((8_i64.wrapping_mul(l.v211)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v210.wrapping_add(((8_i64.wrapping_mul(l.v211)).wrapping_add(24_i64)))), 5068894633000960_i64);
            let _ = ((l.v210.wrapping_add(((8_i64.wrapping_mul(l.v211)).wrapping_add(32_i64)))), (l.v93 as i64));
            return Some(851);
        }
        851 => {
            l.v212 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v213 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v213 == (l.v212 as i64)) { 852 } else { 853 });
        }
        852 => {
            l.v323 = (l.v27 as i64);
            l.v324 = (0_i64 as i32);
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            let _ = (((0_i64 as u32) as i64), (l.v324 as i64));
            l.v27 = (l.v323 as u64);
            l.v212 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v213 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(853);
        }
        853 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v213.wrapping_add(1_i64)));
            l.v214 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v213)) as u64);
            l.v215 = (0_i64 as u64);
            return Some(if ((l.v214 as i64) >= (l.v212 as i64)) { 854 } else { 855 });
        }
        854 => {
            l.v215 = ((l.v212 as i64) as u64);
            return Some(855);
        }
        855 => {
            l.v216 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v217 = (5_i64.wrapping_mul(((l.v214 as i64).wrapping_sub((l.v215 as i64)))));
            let _ = ((l.v216.wrapping_add((8_i64.wrapping_mul(l.v217)))), l.v809);
            let _ = ((l.v216.wrapping_add(((8_i64.wrapping_mul(l.v217)).wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v216.wrapping_add(((8_i64.wrapping_mul(l.v217)).wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v216.wrapping_add(((8_i64.wrapping_mul(l.v217)).wrapping_add(24_i64)))), 1245187_i64);
            let _ = ((l.v216.wrapping_add(((8_i64.wrapping_mul(l.v217)).wrapping_add(32_i64)))), 0_i64);
            l.v788 = (1_i64 as u16);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((2_i64 as u16) as i64)));
            return Some(if ((l.v208 as i64) != 0_i64) { 856 } else { 858 });
        }
        856 => {
            return Some(808);
        }
        857 => {
            return Some(858);
        }
        858 => {
            return Some(816);
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v788 = (1_i64 as u16);
            l.v78 = (1180194_i64 as i32);
            return Some(910);
        }
        861 => {
            return Some(if ((l.v82.wrapping_add(13_i64)) != 0_i64) { 862 } else { 909 });
        }
        862 => {
            l.v191 = (l.v82.wrapping_add(10_i64));
            l.v192 = (l.v82.wrapping_add(11_i64));
            l.v193 = 0_i64;
            l.v194 = -5936214387542294672_i64;
            return Some(863);
        }
        863 => {
            return Some(if true { 864 } else { 872 });
        }
        864 => {
            let _ = (0_i64, (l.v192 & l.v194));
            l.v195 = (_mm_loadu_si128(&[(l.v191.wrapping_add(0_i64))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v195 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 865 } else { 867 });
        }
        865 => {
            return Some(872);
        }
        866 => {
            return Some(867);
        }
        867 => {
            return Some(868);
        }
        868 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v195 as i64), -1_i64])]) != 0_i64) { 869 } else { 871 });
        }
        869 => {
            l.v208 = (0_i64 as i8);
            return Some(882);
        }
        870 => {
            return Some(871);
        }
        871 => {
            l.v194 = (l.v193.wrapping_add((0_i64.wrapping_add(16_i64))));
            l.v193 = (l.v193 as i64).wrapping_add(16_i64);
            return Some(863);
        }
        872 => {
            return Some(873);
        }
        873 => {
            return Some(if true { 874 } else { 881 });
        }
        874 => {
            l.v197 = (0_i64 as u32);
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v192 & (0_i64.wrapping_add(0_i64))))));
            return Some(if (((l.v191.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == 1_i64) && ((l.v191.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(38_i64)))) == 546_i64)) { 875 } else { 877 });
        }
        875 => {
            return Some(881);
        }
        876 => {
            return Some(877);
        }
        877 => {
            l.v198 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v198 = ((((((l.v198 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v67 = ((if ((l.v198 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v198 as i64));
            let _ = (0_i64, (l.v197 as i64));
            return Some(if ((l.v67 as i64) != 0_i64) { 878 } else { 880 });
        }
        878 => {
            return Some(868);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part22(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(873);
        }
        881 => {
            l.v208 = ((l.v191.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) as i8);
            let _ = (((0_i64 as u32) as i64), (l.v197 as i64));
            return Some(882);
        }
        882 => {
            l.v245 = (l.v82.wrapping_add(10_i64));
            l.v246 = (l.v82.wrapping_add(11_i64));
            l.v247 = 0_i64;
            l.v248 = -5935253414379427483_i64;
            return Some(883);
        }
        883 => {
            return Some(if true { 884 } else { 892 });
        }
        884 => {
            l.v249 = (l.v246 & l.v248);
            l.v250 = (_mm_loadu_si128(&[(l.v245.wrapping_add(l.v249))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v250 as i64), 0_i64])]));
            return Some(if (0_i64 != 0_i64) { 885 } else { 887 });
        }
        885 => {
            return Some(892);
        }
        886 => {
            return Some(887);
        }
        887 => {
            return Some(888);
        }
        888 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v250 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(905);
        }
        890 => {
            return Some(891);
        }
        891 => {
            l.v248 = (l.v247.wrapping_add((l.v249.wrapping_add(16_i64))));
            l.v247 = (l.v247 as i64).wrapping_add(16_i64);
            return Some(883);
        }
        892 => {
            return Some(893);
        }
        893 => {
            return Some(if true { 894 } else { 901 });
        }
        894 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v246 & (l.v249.wrapping_add(0_i64))))));
            return Some(if (((l.v245.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == 1_i64) && ((l.v245.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(38_i64)))) == 547_i64)) { 895 } else { 897 });
        }
        895 => {
            return Some(901);
        }
        896 => {
            return Some(897);
        }
        897 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 898 } else { 900 });
        }
        898 => {
            return Some(888);
        }
        899 => {
            return Some(900);
        }
        900 => {
            return Some(893);
        }
        901 => {
            return Some(if ((l.v245.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) != 0_i64) { 902 } else { 904 });
        }
        902 => {
            return Some(851);
        }
        903 => {
            return Some(904);
        }
        904 => {
            return Some(905);
        }
        905 => {
            return Some(if ((l.v208 as i64) != 0_i64) { 906 } else { 908 });
        }
        906 => {
            return Some(813);
        }
        907 => {
            return Some(908);
        }
        908 => {
            return Some(909);
        }
        909 => {
            l.v788 = (1_i64 as u16);
            l.v794 = (((((l.v794 as i64) >> 16) << 16) | ((7_i64 as u16) as i64)));
            l.v78 = (1180194_i64 as i32);
            return Some(910);
        }
        910 => {
            return Some(911);
        }
        911 => {
            return Some(912);
        }
        912 => {
            l.v6 = (((((l.v6 as i64) >> 32) << 32) | (((((((l.v93 as i64) as u64) >> 16) as u16) as i64) as u32) as i64)));
            l.v128 = ((l.v93 as i64) as i16);
            return Some(958);
        }
        913 => {
            return Some(914);
        }
        914 => {
            return Some(915);
        }
        915 => {
            l.v6 = ((l.src.wrapping_add(32_i64)).wrapping_shr((16_i64 as u32)));
            return Some(if ((l.v794 == 4_i64) && (0_i64 != -1_i64)) { 916 } else { 957 });
        }
        916 => {
            return Some(if ((l.v27 as i64) >= ((l.v7 as i64).wrapping_add(88992_i64))) { 917 } else { 919 });
        }
        917 => {
            return Some(1630);
        }
        918 => {
            return Some(919);
        }
        919 => {
            l.v77 = (((l.v7 as i64).wrapping_add(89120_i64)) as u64);
            return Some(if ((l.v27 as i64) >= (l.v77 as i64)) { 920 } else { 922 });
        }
        _ => None,
    }
}

// split-helper 24/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part23(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(968);
        }
        921 => {
            return Some(922);
        }
        922 => {
            l.v118 = ((l.v7 as i64).wrapping_add(89112_i64));
            return Some(if ((l.v118.wrapping_add((l.v80.wrapping_add(136_i64)))) == 0_i64) { 923 } else { 925 });
        }
        923 => {
            return Some(947);
        }
        924 => {
            return Some(925);
        }
        925 => {
            l.v119 = (l.v80.wrapping_add(l.v118));
            let _ = (0_i64, 0_i64);
            l.v120 = (1099511628211_i64.wrapping_mul(((((((l.src.wrapping_add(32_i64)) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((l.src.wrapping_add(33_i64)) ^ (1099511628211_i64.wrapping_mul(((l.src.wrapping_add(32_i64)) ^ -3750763034362895579_i64)))))) ^ (l.src.wrapping_add(34_i64))))))));
            l.v121 = (l.v119.wrapping_add(112_i64));
            l.v122 = (l.v119.wrapping_add(120_i64));
            l.v123 = (_mm_cvtsi32_si128(&[((((l.v120 as u64) >> 32) as i64).wrapping_shr((25_i64 as u32)))]) as i128);
            l.v124 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v123 as i64), (l.v123 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = 0_i64;
            return Some(926);
        }
        926 => {
            return Some(if true { 927 } else { 936 });
        }
        927 => {
            l.v126 = (l.v122 & l.v120);
            l.v127 = (_mm_loadu_si128(&[(l.v121.wrapping_add(l.v126))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v127 as i64), (l.v124 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 929 } else { 931 });
        }
        928 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(926);
        }
        929 => {
            return Some(936);
        }
        930 => {
            return Some(931);
        }
        931 => {
            return Some(932);
        }
        932 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v127 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 933 } else { 935 });
        }
        933 => {
            return Some(947);
        }
        934 => {
            return Some(935);
        }
        935 => {
            l.v120 = (l.j.wrapping_add((l.v126.wrapping_add(16_i64))));
            return Some(926);
        }
        936 => {
            return Some(937);
        }
        937 => {
            return Some(if true { 938 } else { 945 });
        }
        938 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v122 & (l.v126.wrapping_add(0_i64))))));
            return Some(if ((l.v121.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(40_i64)))) == (l.src.wrapping_add(32_i64))) { 939 } else { 941 });
        }
        939 => {
            return Some(945);
        }
        940 => {
            return Some(941);
        }
        941 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 942 } else { 944 });
        }
        942 => {
            return Some(932);
        }
        943 => {
            return Some(944);
        }
        944 => {
            return Some(937);
        }
        945 => {
            return Some(if (((l.src.wrapping_add(28_i64)) == ((0.0_f64).to_bits() as i64)) || (fabs(&[((l.src.wrapping_add(28_i64)).wrapping_sub((l.v121.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(8_i64))))))]) >= ((0.0099999998_f64).to_bits() as i64))) { 946 } else { 951 });
        }
        946 => {
            return Some(947);
        }
        947 => {
            let _ = (0_i64, ((((l.src.wrapping_add(32_i64)) as u64) >> 32) as i64));
            l.v131 = (4_i64 as i16);
            let _ = (0_i64, l.src);
            l.v830 = (((((l.v830 as i64) >> 32) << 32) | (((l.src.wrapping_add(12_i64)) as u32) as i64)));
            l.v768 = (((((l.v768 as i64) >> 32) << 32) | (((l.src.wrapping_add(26_i64)) as u32) as i64)));
            l.v29 = ((l.src.wrapping_add(28_i64)) as f32);
            l.v801 = (((((l.v801 as i64) >> 16) << 16) | (((l.src.wrapping_add(32_i64)) as u16) as i64)));
            l.v853 = (((((l.v853 as i64) >> 32) << 32) | (((l.src.wrapping_add(28_i64)) as u32) as i64)));
            return Some(if (0_i64 == -1_i64) { 948 } else { 950 });
        }
        948 => {
            return Some(1580);
        }
        949 => {
            return Some(950);
        }
        950 => {
            return Some(955);
        }
        951 => {
            l.v6 = (l.v27 as i64);
            l.v853 = (((((l.v853 as i64) >> 32) << 32) | (((l.src.wrapping_add(28_i64)) as u32) as i64)));
            l.v129 = sub_18308d0(&[0_i64]);
            l.v27 = (l.v6 as u64);
            let _ = (0_i64, l.v129);
            let _ = (((0_i64 as u32) as i64), (l.v130 as i64));
            l.v131 = (7_i64 as i16);
            l.v6 = (((((l.v6 as i64) >> 32) << 32) | (((l.v73 as i64) as u32) as i64)));
            l.v29 = ((l.v757 as i64) as f32);
            return Some(if ((l.v130 as i64) == -1_i64) { 952 } else { 954 });
        }
        952 => {
            return Some(1580);
        }
        953 => {
            return Some(954);
        }
        954 => {
            return Some(955);
        }
        955 => {
            return Some(962);
        }
        956 => {
            return Some(957);
        }
        957 => {
            l.v93 = ((l.src.wrapping_add(32_i64)) as u64);
            l.v128 = ((l.src.wrapping_add(32_i64)) as i16);
            return Some(958);
        }
        958 => {
            l.v801 = (((((l.v801 as i64) >> 16) << 16) | (((l.v128 as i64) as u16) as i64)));
            let _ = (0_i64, ((((l.v93 as i64) as u64) >> 32) as i64));
            l.v815 = ((l.v93 as i64) as f64);
            let _ = (0_i64, l.v809);
            l.v830 = (((((l.v830 as i64) >> 32) << 32) | (((l.v835 as i64) as u32) as i64)));
            l.v131 = (l.v794 as i16);
            l.v768 = (((((l.v768 as i64) >> 32) << 32) | (((l.v788 as i64) as u32) as i64)));
            l.v29 = ((l.v78 as i64) as f32);
            l.v853 = (((((l.v853 as i64) >> 32) << 32) | (((l.v78 as i64) as u32) as i64)));
            return Some(if (0_i64 == -1_i64) { 959 } else { 961 });
        }
        959 => {
            return Some(1580);
        }
        _ => None,
    }
}

// split-helper 25/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part24(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtepi32_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e86d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            return Some(962);
        }
        962 => {
            return Some(if ((l.v131 as i64) == 3_i64) { 963 } else { 1578 });
        }
        963 => {
            return Some(if ((l.v27 as i64) >= ((l.v7 as i64).wrapping_add(88992_i64))) { 964 } else { 966 });
        }
        964 => {
            return Some(1630);
        }
        965 => {
            return Some(966);
        }
        966 => {
            l.v77 = (((l.v7 as i64).wrapping_add(89120_i64)) as u64);
            return Some(if ((l.v27 as i64) >= (l.v77 as i64)) { 967 } else { 969 });
        }
        967 => {
            return Some(968);
        }
        968 => {
            let _ = sub_172658(&[(l.v27 as i64), (l.v77 as i64), 0_i64]);
            return Some(969);
        }
        969 => {
            return Some(if (l.v801 == 3_i64) { 970 } else { 988 });
        }
        970 => {
            l.v276 = (0_i64.wrapping_add((l.v7 as i64)));
            return Some(if ((l.v276.wrapping_add((((l.v27 as i64).wrapping_shl((8_i64 as u32))).wrapping_add(16_i64)))) > l.v6) { 971 } else { 987 });
        }
        971 => {
            l.v277 = (l.v276.wrapping_add((((l.v27 as i64).wrapping_shl((8_i64 as u32))).wrapping_add(8_i64))));
            l.v278 = (16_i64.wrapping_mul(l.v6));
            l.v279 = ((l.v277.wrapping_add(l.v278)) as i32);
            return Some(if ((l.v279 as i64) != 2_i64) { 972 } else { 986 });
        }
        972 => {
            l.v280 = (l.v278.wrapping_add(l.v277));
            l.v281 = (_mm_cvtepi32_ps(&[(l.v280.wrapping_add(8_i64))]) as i128);
            l.v282 = (((_mm_shuffle_ps(&[(l.v281 as i64), (l.v281 as i64), 85_i64]).wrapping_add(0_i64)).wrapping_sub(((l.v281 as i64).wrapping_add(0_i64)))) as f32);
            l.v283 = (((0.0_f64).to_bits() as i64) as f32);
            l.v284 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.v282 as i64) != ((0.0_f64).to_bits() as i64)) { 973 } else { 976 });
        }
        973 => {
            l.v284 = (((0.1_f64).to_bits() as i64) as f32);
            return Some(if ((l.v279 as i64) == 1_i64) { 974 } else { 975 });
        }
        974 => {
            l.v284 = ((({ let _d = (l.v282 as i64); if _d == 0 { 0_i64 } else { (l.v280.wrapping_add(4_i64)).wrapping_div(_d) } }).wrapping_add(({ let _d = (l.v282 as i64); if _d == 0 { 0_i64 } else { (l.v280.wrapping_add(4_i64)).wrapping_div(_d) } }))) as f32);
            return Some(975);
        }
        975 => {
            return Some(976);
        }
        976 => {
            l.v285 = (0_i64 as i32);
            l.v286 = (fminf(&[((1.0_f64).to_bits() as i64), fsqrt(&[((l.v29 as i64).wrapping_mul((l.v29 as i64)))])]) as f32);
            return Some(if ((l.v284 as i64) < (l.v286 as i64)) { 977 } else { 978 });
        }
        977 => {
            l.v283 = ((({ let _d = (l.v286 as i64); if _d == 0 { 0_i64 } else { ({ let _d = (((1.0_f64).to_bits() as i64).wrapping_sub((l.v284 as i64))); if _d == 0 { 0_i64 } else { ((l.v286 as i64).wrapping_sub((l.v284 as i64))).wrapping_div(_d) } }).wrapping_div(_d) } }).wrapping_mul((l.v29 as i64))) as f32);
            return Some(978);
        }
        978 => {
            l.v777 = ((l.v283 as i64) as f32);
            l.v759 = ((l.v29 as i64) as f32);
            l.v287 = (l.v27 as i64);
            l.v288 = (sub_3e86d0(&[(((l.v7 as i64).wrapping_add(89112_i64)).wrapping_add(((160_i64.wrapping_mul((l.v27 as i64))).wrapping_add(80_i64)))), 3_i64, l.v6]) as f32);
            l.v289 = ((l.v777 as i64) as f32);
            return Some(if ((l.v288 as i64) == (l.v777 as i64)) { 979 } else { 980 });
        }
        979 => {
            l.v290 = sub_18308d0(&[0_i64]);
            l.v289 = ((l.v777 as i64) as f32);
            let _ = (0_i64, l.v290);
            let _ = (((0_i64 as u32) as i64), (l.v291 as i64));
            l.v131 = (7_i64 as i16);
            return Some(981);
        }
        980 => {
            l.v131 = (3_i64 as i16);
            let _ = (((0_i64 as u32) as i64), (l.v285 as i64));
            return Some(981);
        }
        981 => {
            l.v842 = 0_i64;
            l.v843 = (0_i64 as i32);
            l.v27 = (l.v287 as u64);
            l.v845 = (l.v287 as u64);
            l.v846 = ((l.v131 as i64) as i16);
            l.v847 = (l.v768 as u16);
            l.v848 = ((l.v289 as i64) as f32);
            l.v849 = (3_i64 as u16);
            l.v850 = (l.v6 as u16);
            l.v29 = ((l.v759 as i64) as f32);
            return Some(if (0_i64 == -1_i64) { 982 } else { 984 });
        }
        982 => {
            return Some(526);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(1652);
        }
        985 => {
            return Some(986);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(988);
        }
        988 => {
            l.v842 = 0_i64;
            l.v843 = (0_i64 as i32);
            l.v844 = (l.v830 as i32);
            l.v845 = ((l.v27 as i64) as u64);
            l.v846 = (3_i64 as i16);
            return Some(989);
        }
        989 => {
            l.v847 = (l.v768 as u16);
            l.v848 = ((l.v29 as i64) as f32);
            l.v849 = (l.v801 as u16);
            l.v850 = (l.v6 as u16);
            l.v851 = (0_i64 as i32);
            return Some(if (((l.v7 as i64).wrapping_add(89201_i64)) != 1_i64) { 990 } else { 992 });
        }
        990 => {
            return Some(1046);
        }
        991 => {
            return Some(992);
        }
        992 => {
            return Some(993);
        }
        993 => {
            return Some(if ((0_i64 == -1_i64) || ((l.v845 as i64) >= ((l.v7 as i64).wrapping_add(89120_i64)))) { 994 } else { 996 });
        }
        994 => {
            return Some(1046);
        }
        995 => {
            return Some(996);
        }
        996 => {
            l.v330 = (((l.v7 as i64).wrapping_add(89112_i64)).wrapping_add((160_i64.wrapping_mul((l.v845 as i64)))));
            return Some(match (l.v846 as i64) {
                0_i64 => 998, /* unrecovered variant at 0x2b43c0 */
                1_i64 => 999, /* unrecovered variant at 0x2b43c0 */
                2_i64 => 1002, /* unrecovered variant at 0x2b43c0 */
                3_i64 => 1003, /* unrecovered variant at 0x2b43c0 */
                4_i64 => 1006, /* unrecovered variant at 0x2b43c0 */
                5_i64 => 1010, /* unrecovered variant at 0x2b43c0 */
                6_i64 => 1011, /* unrecovered variant at 0x2b43c0 */
                7_i64 => 1012, /* unrecovered variant at 0x2b43c0 */
                8_i64 => 1013, /* unrecovered variant at 0x2b43c0 */
                _ => 1015, /* unrecovered default arm at 0x2b43c0 */
            });
        }
        997 => {
            return Some(998);
        }
        998 => {
            let _ = JUMPOUT(&[2845888_i64]);
            return Some(999);
        }
        999 => {
            l.v855 = (0_i64 as u64);
            l.v334 = (_mm_cvtsi32_si128(&[(((1099511628211_i64.wrapping_mul(((((((((l.v848 as i64) as u16) as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((((((l.v847 as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((l.v847 as i64) ^ -3750763034362895579_i64)))))) ^ (((l.v848 as i64) as u8) as i64))))))).wrapping_shr((32_i64 as u32))).wrapping_shr((25_i64 as u32)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(((l.v330.wrapping_add(5_i64)).wrapping_add(0_i64)).wrapping_add((((l.v330.wrapping_add(5_i64)).wrapping_add(1_i64)) & (1099511628211_i64.wrapping_mul(((((((((l.v848 as i64) as u16) as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((((((l.v847 as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((l.v847 as i64) ^ -3750763034362895579_i64)))))) ^ (((l.v848 as i64) as u8) as i64))))))))))]), _mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v334 as i64), (l.v334 as i64)]), 0_i64]), 68_i64])])]));
            return Some(if (0_i64 != 0_i64) { 1000 } else { 1001 });
        }
        _ => None,
    }
}

// split-helper 26/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part25(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = JUMPOUT(&[2846422_i64]);
            return Some(1001);
        }
        1001 => {
            let _ = JUMPOUT(&[2846466_i64]);
            return Some(1002);
        }
        1002 => {
            let _ = JUMPOUT(&[2846531_i64]);
            return Some(1003);
        }
        1003 => {
            l.v855 = (0_i64 as u64);
            l.v331 = (_mm_cvtsi32_si128(&[(((1099511628211_i64.wrapping_mul(((((((l.v850 as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((((((l.v849 as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((l.v849 as i64) ^ -3750763034362895579_i64)))))) ^ (l.v850 as i64))))))).wrapping_shr((32_i64 as u32))).wrapping_shr((25_i64 as u32)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(((l.v330.wrapping_add(5_i64)).wrapping_add(0_i64)).wrapping_add((((l.v330.wrapping_add(5_i64)).wrapping_add(1_i64)) & (1099511628211_i64.wrapping_mul(((((((l.v850 as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((((((l.v849 as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul(((l.v849 as i64) ^ -3750763034362895579_i64)))))) ^ (l.v850 as i64))))))))))]), _mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v331 as i64), (l.v331 as i64)]), 0_i64]), 68_i64])])]));
            return Some(if (0_i64 != 0_i64) { 1004 } else { 1005 });
        }
        1004 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = JUMPOUT(&[2846137_i64]);
            return Some(1005);
        }
        1005 => {
            let _ = JUMPOUT(&[2846181_i64]);
            return Some(1006);
        }
        1006 => {
            l.v779 = ((l.v7 as i64).wrapping_add(89184_i64));
            l.v855 = (0_i64 as u64);
            l.v841 = (0_i64 as i32);
            l.v337 = ((((l.v848 as i64) as u32) as i64) as i32);
            l.v338 = ((l.v849 as i64) as u32);
            l.v339 = ((l.v850 as i64) as u32);
            let _ = (0_i64, l.v842);
            return Some(if (((l.v330.wrapping_add(8_i64)).wrapping_add(0_i64)) == 0_i64) { 1007 } else { 1008 });
        }
        1007 => {
            l.v862 = l.v330;
            l.v347 = l.v842;
            l.v348 = (l.v27 as i64);
            l.v761 = ((l.v29 as i64) as f32);
            l.v827 = ((((l.v848 as i64) as u32) as i64) as i32);
            let _ = sub_17a080(&[(l.v330.wrapping_add(7_i64)), (l.v330.wrapping_add(9_i64))]);
            l.v337 = ((l.v827 as i64) as i32);
            l.v29 = ((l.v761 as i64) as f32);
            l.v27 = (l.v348 as u64);
            let _ = (0_i64, l.v347);
            l.v330 = l.v862;
            return Some(1008);
        }
        1008 => {
            l.v852 = (l.v27 as i64);
            l.v70 = ((1099511628211_i64.wrapping_mul((((l.v339 as i64).wrapping_shr((8_i64 as u32))) ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul((((l.v338 as i64).wrapping_shr((8_i64 as u32))) ^ (1099511628211_i64.wrapping_mul(((l.v338 as i64) ^ -3750763034362895579_i64)))))) ^ (l.v339 as i64))))))) as u64);
            l.v340 = ((l.v330.wrapping_add(7_i64)).wrapping_add(0_i64));
            l.v341 = ((l.v330.wrapping_add(7_i64)).wrapping_add(1_i64));
            l.v342 = (((l.v70 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v343 = (_mm_cvtsi32_si128(&[((l.v70 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v344 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v343 as i64), (l.v343 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v69 = 0_i64;
            l.v71 = 0_i64;
            return Some(1015);
        }
        1009 => {
            return Some(1010);
        }
        1010 => {
            return Some(1011);
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            return Some(1013);
        }
        1013 => {
            return Some(1046);
        }
        1014 => {
            return Some(1015);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            return Some(if (2_i64 != 0_i64) { 1017 } else { 1035 });
        }
        1017 => {
            l.v62 = ((l.v341 & (l.v70 as i64)) as u64);
            l.v63 = (_mm_loadu_si128(&[(l.v340.wrapping_add((l.v62 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v63 as i64), (l.v344 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 1018 } else { 1033 });
        }
        1018 => {
            return Some(1019);
        }
        1019 => {
            l.v27 = (l.v852 as u64);
            return Some(if (l.v69 == 1_i64) { 1020 } else { 1022 });
        }
        1020 => {
            return Some(1024);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v63 as i64)]));
            return Some(if (0_i64 != 0_i64) { 1023 } else { 1030 });
        }
        1023 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v341 & ((l.v62 as i64).wrapping_add(0_i64))));
            return Some(1024);
        }
        1024 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v63 as i64), -1_i64])]) != 0_i64) { 1025 } else { 1029 });
        }
        1025 => {
            l.v345 = ((l.v340.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v345 as i64) >= 0_i64) { 1026 } else { 1027 });
        }
        1026 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v340])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v345 = ((l.v340.wrapping_add(0_i64)) as i8);
            return Some(1027);
        }
        1027 => {
            let _ = ((l.v340.wrapping_add(0_i64)), (l.v342 as i64));
            let _ = (((l.v340.wrapping_add(1_i64)).wrapping_add((l.v341 & (0_i64.wrapping_sub(16_i64))))), (l.v342 as i64));
            let _ = ((l.v330.wrapping_add(8_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v330.wrapping_add(8_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v345 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v346 = (-5_i64.wrapping_mul(0_i64));
            let _ = (((l.v340.wrapping_add(-2_i64)).wrapping_add(((4_i64.wrapping_mul(l.v346)).wrapping_sub(4_i64)))), (l.v338 as i64));
            let _ = (((l.v340.wrapping_add(-2_i64)).wrapping_add(((4_i64.wrapping_mul(l.v346)).wrapping_sub(3_i64)))), (l.v339 as i64));
            let _ = (((l.v340.wrapping_add(-2_i64)).wrapping_add(l.v346)), 0_i64);
            let _ = (((l.v340.wrapping_add(-1_i64)).wrapping_add(((2_i64.wrapping_mul(l.v346)).wrapping_sub(2_i64)))), (l.v841 as i64));
            let _ = (((l.v340.wrapping_add(-1_i64)).wrapping_add(l.v346)), l.v779);
            let _ = ((l.v340.wrapping_add(((2_i64.wrapping_mul(l.v346)).wrapping_sub(2_i64)))), (l.v337 as i64));
            return Some(1045);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            l.v69 = 1_i64;
            return Some(1031);
        }
        1030 => {
            l.v69 = 0_i64;
            return Some(1031);
        }
        1031 => {
            l.v70 = ((l.v71.wrapping_add(((l.v62 as i64).wrapping_add(16_i64)))) as u64);
            l.v71 = (l.v71 as i64).wrapping_add(16_i64);
            return Some(1016);
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            return Some(1035);
        }
        1034 => {
            return Some(1016);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            return Some(if true { 1037 } else { 1044 });
        }
        1037 => {
            l.v65 = 0_i64;
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (-5_i64.wrapping_mul((l.v341 & ((l.v62 as i64).wrapping_add(0_i64))))));
            return Some(if (((l.v338 as i64) == ((l.v340.wrapping_add(-2_i64)).wrapping_add(((4_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64))))) && ((l.v339 as i64) == ((l.v340.wrapping_add(-2_i64)).wrapping_add(((4_i64.wrapping_mul(0_i64)).wrapping_sub(3_i64)))))) { 1038 } else { 1040 });
        }
        1038 => {
            return Some(1044);
        }
        1039 => {
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part26(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v66 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v66 = ((((((l.v66 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v67 = ((if ((l.v66 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v66 as i64));
            let _ = (0_i64, l.v65);
            return Some(if ((l.v67 as i64) != 0_i64) { 1041 } else { 1043 });
        }
        1041 => {
            return Some(1019);
        }
        1042 => {
            return Some(1043);
        }
        1043 => {
            return Some(1036);
        }
        1044 => {
            l.v72 = (l.v340.wrapping_add((8_i64.wrapping_mul(0_i64))));
            let _ = ((l.v72.wrapping_sub(4_i64)), l.v65);
            let _ = ((l.v72.wrapping_sub(6_i64)), (l.v841 as i64));
            let _ = ((l.v72.wrapping_sub(2_i64)), l.v779);
            let _ = ((l.v72.wrapping_sub(2_i64)), (l.v337 as i64));
            l.v27 = (l.v852 as u64);
            return Some(1045);
        }
        1045 => {
            let _ = (0_i64, (l.v855 as i64));
            return Some(1046);
        }
        1046 => {
            return Some(if ((l.v843 as i64) != -1_i64) { 1047 } else { 1049 });
        }
        1047 => {
            return Some(524);
        }
        1048 => {
            return Some(1049);
        }
        1049 => {
            let _ = ((l.v904.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v904.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v905, 0_i64);
            l.v816 = (0_i64 as i32);
            l.v780 = 0_i64;
            l.v350 = (((l.v7 as i64).wrapping_add(88992_i64)) as u64);
            l.v4 = 0_i64;
            l.v351 = (0_i64 as u64);
            return Some(1050);
        }
        1050 => {
            return Some(if ((l.v351 as i64) != (l.v350 as i64)) { 1051 } else { 1211 });
        }
        1051 => {
            l.v352 = (((l.v7 as i64).wrapping_add(89120_i64)) as u64);
            return Some(if ((l.v350 as i64) < (l.v352 as i64)) { 1052 } else { 1053 });
        }
        1052 => {
            l.v352 = ((l.v350 as i64) as u64);
            return Some(1053);
        }
        1053 => {
            l.v353 = (((l.v351 as i64).wrapping_shl((8_i64 as u32))) as u64);
            return Some(1054);
        }
        1054 => {
            return Some(if true { 1055 } else { 1064 });
        }
        1055 => {
            return Some(if ((l.v351 as i64) < (l.v352 as i64)) { 1056 } else { 1060 });
        }
        1056 => {
            l.v354 = (0_i64.wrapping_add((l.v7 as i64)));
            return Some(if ((l.v354.wrapping_add(((l.v353 as i64).wrapping_add(249_i64)))) == 1_i64) { 1057 } else { 1059 });
        }
        1057 => {
            return Some(1064);
        }
        1058 => {
            return Some(1059);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            l.v351 = (l.v351 as i64).wrapping_add(1_i64) as u64;
            l.v353 = ((l.v353 as i64).wrapping_add(256_i64) as u64);
            return Some(if ((l.v350 as i64) == (l.v351 as i64)) { 1061 } else { 1063 });
        }
        1061 => {
            return Some(1212);
        }
        1062 => {
            return Some(1063);
        }
        1063 => {
            return Some(1054);
        }
        1064 => {
            l.v355 = (((l.v351 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v923 as i64), (((l.v7 as i64).wrapping_add(89112_i64)).wrapping_add((160_i64.wrapping_mul((l.v351 as i64))))));
            l.v356 = ((l.v351 as i64) as u32);
            let _ = ((l.v919.wrapping_add(0_i64)), ((l.v353 as i64).wrapping_add(l.v354)));
            l.v357 = (l.v923 as i64);
            return Some(if ((l.v923 as i64) == 0_i64) { 1065 } else { 1067 });
        }
        1065 => {
            return Some(1213);
        }
        1066 => {
            return Some(1067);
        }
        1067 => {
            return Some(if ((l.v351 as i64) <= 31_i64) { 1068 } else { 1209 });
        }
        1068 => {
            l.v768 = l.v4;
            l.v358 = (l.v919.wrapping_add(0_i64));
            l.v359 = (((l.v919.wrapping_add(0_i64)).wrapping_add(249_i64)) as i8);
            let _ = (l.v362, sub_b68380(&[(l.v353 as i64)]));
            l.v363 = ((l.v358.wrapping_add(248_i64)) as i8);
            l.v877 = (0_i64 as i128);
            l.v879 = (l.v356 as i64);
            l.v880 = ((((((l.v880 as i64) >> 8) << 8) | (((l.v359 as i64) as u8) as i64))) as u64);
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 1_i64);
            let _ = memset(&[(l.ptr.wrapping_add(16_i64)), 0_i64, 104_i64]);
            let _ = ((((((l.v880 as i64) as u64) >> 8) as u8) as i64), 1_i64);
            let _ = (((l.v880 as i64).wrapping_add(3_i64)), 1041_i64);
            l.v878 = l.v362;
            let _ = ((((((l.v880 as i64) as u64) >> 16) as u8) as i64), (l.v363 as i64));
            let _ = ((l.src.wrapping_add(8_i64)), 17_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), _mm_loadu_si128(&[0_i64]));
            let _ = ((l.src.wrapping_add(48_i64)), 13_i64);
            l.k = 0_i64;
            return Some(1069);
        }
        1069 => {
            return Some(if (l.k != 17_i64) { 1070 } else { 1120 });
        }
        1070 => {
            l.v372 = ((l.src.wrapping_add(((2_i64.wrapping_mul(l.k)).wrapping_add(16_i64)))) as i32);
            l.v373 = (((l.v372 as i64).wrapping_sub(1_i64)) as u32);
            return Some(if (((l.v372 as i64).wrapping_sub(1_i64)) < 19_i64) { 1072 } else { 1119 });
        }
        1071 => {
            l.k = (l.k as i64).wrapping_add(1_i64) as i64;
            return Some(1069);
        }
        1072 => {
            l.v374 = (524251_i64 as i32);
            return Some(if (_bittest(&[(l.v374 as i64), (l.v373 as i64)]) != 0_i64) { 1073 } else { 1118 });
        }
        1073 => {
            l.v375 = (0_i64.wrapping_add((l.v373 as i64)));
            let _ = (0_i64, (l.v357.wrapping_add(64_i64)));
            return Some(if (0_i64 == 0_i64) { 1074 } else { 1076 });
        }
        1074 => {
            return Some(1116);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            l.v376 = (l.v357.wrapping_add(40_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v376])])));
            l.v378 = (l.v376.wrapping_add(1_i64));
            return Some(1077);
        }
        1077 => {
            return Some(if true { 1078 } else { 1091 });
        }
        1078 => {
            return Some(1079);
        }
        1079 => {
            return Some(if (0_i64 == 0_i64) { 1080 } else { 1082 });
        }
        _ => None,
    }
}

// split-helper 28/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part27(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            l.v379 = (_mm_load_si128(&[l.v378]) as i128);
            l.v376 = (l.v376 as i64).wrapping_sub(8_i64);
            l.v378 = (l.v378 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v379 as i64)]));
            return Some(1079);
        }
        1081 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1079);
        }
        1082 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v376.wrapping_sub((8_i64.wrapping_mul(0_i64)))));
            return Some(if ((0_i64.wrapping_sub(4_i64)) != 0_i64) { 1083 } else { 1087 });
        }
        1083 => {
            let _ = (0_i64, (0_i64.wrapping_neg()));
            return Some(if ((l.v376.wrapping_add(((4_i64.wrapping_mul(0_i64)).wrapping_sub(1_i64)))) == (l.v372 as i64)) { 1084 } else { 1086 });
        }
        1084 => {
            return Some(1091);
        }
        1085 => {
            return Some(1086);
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(if (((0_i64.wrapping_neg()).wrapping_neg()) == 0_i64) { 1088 } else { 1090 });
        }
        1088 => {
            return Some(1116);
        }
        1089 => {
            return Some(1090);
        }
        1090 => {
            return Some(1077);
        }
        1091 => {
            return Some(if ((l.v357.wrapping_add(104_i64)) != 0_i64) { 1092 } else { 1115 });
        }
        1092 => {
            l.v380 = ((l.v376.wrapping_add(((4_i64.wrapping_mul(0_i64)).wrapping_sub(4_i64)))) as u32);
            l.v381 = ((l.v376.wrapping_add(((4_i64.wrapping_mul(0_i64)).wrapping_sub(3_i64)))) as u32);
            l.v369 = (1099511628211_i64.wrapping_mul((((l.v381 as i64).wrapping_shr((8_i64 as u32))) ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul((((l.v380 as i64).wrapping_shr((8_i64 as u32))) ^ (1099511628211_i64.wrapping_mul(((l.v380 as i64) ^ -3750763034362895579_i64)))))) ^ (l.v381 as i64)))))));
            l.v382 = (l.v357.wrapping_add(80_i64));
            l.v383 = (l.v357.wrapping_add(88_i64));
            l.v384 = (_mm_cvtsi32_si128(&[((((l.v369 as u64) >> 32) as i64).wrapping_shr((25_i64 as u32)))]) as i128);
            l.v385 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v384 as i64), (l.v384 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            return Some(1093);
        }
        1093 => {
            return Some(if true { 1094 } else { 1103 });
        }
        1094 => {
            let _ = (0_i64, (l.v383 & l.v369));
            l.v365 = (_mm_loadu_si128(&[(l.v382.wrapping_add(0_i64))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v365 as i64), (l.v385 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1096 } else { 1098 });
        }
        1095 => {
            let _ = (0_i64, 16_i64);
            return Some(1093);
        }
        1096 => {
            return Some(1103);
        }
        1097 => {
            return Some(1098);
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v365 as i64), -1_i64])]) != 0_i64) { 1100 } else { 1102 });
        }
        1100 => {
            return Some(1116);
        }
        1101 => {
            return Some(1102);
        }
        1102 => {
            l.v369 = (0_i64.wrapping_add((0_i64.wrapping_add(16_i64))));
            return Some(1093);
        }
        1103 => {
            return Some(1104);
        }
        1104 => {
            return Some(if true { 1105 } else { 1112 });
        }
        1105 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v367 = (-5_i64.wrapping_mul((l.v383 & (0_i64.wrapping_add(0_i64)))));
            return Some(if (((l.v380 as i64) == (l.v382.wrapping_add(((8_i64.wrapping_mul(l.v367)).wrapping_sub(40_i64))))) && ((l.v381 as i64) == (l.v382.wrapping_add(((8_i64.wrapping_mul(l.v367)).wrapping_sub(38_i64)))))) { 1106 } else { 1108 });
        }
        1106 => {
            return Some(1112);
        }
        1107 => {
            return Some(1108);
        }
        1108 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1109 } else { 1111 });
        }
        1109 => {
            return Some(1099);
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            return Some(1104);
        }
        1112 => {
            l.v370 = (l.v382.wrapping_add((8_i64.wrapping_mul(l.v367))));
            l.v371 = ((l.v370.wrapping_sub(4_i64)) as i8);
            let _ = ((l.ptr.wrapping_add(((4_i64.wrapping_mul(l.v375)).wrapping_add(24_i64)))), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[(l.v370.wrapping_sub(8_i64))])]));
            return Some(if ((l.v371 as i64) == 1_i64) { 1113 } else { 1114 });
        }
        1113 => {
            let _ = ((((l.v879 as u64) >> 32) as i64), (1_i64.wrapping_shl((l.v375 as u32))));
            return Some(1114);
        }
        1114 => {
            return Some(1117);
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            let _ = ((l.ptr.wrapping_add(((4_i64.wrapping_mul(l.v375)).wrapping_add(24_i64)))), 0_i64);
            return Some(1117);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            return Some(1119);
        }
        1119 => {
            return Some(1069);
        }
        _ => None,
    }
}

// split-helper 29/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part28(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e86d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            l.v386 = (l.v357.wrapping_add(64_i64));
            return Some(if (l.v386 != 0_i64) { 1121 } else { 1177 });
        }
        1121 => {
            l.v387 = (l.v357.wrapping_add(40_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v387])])));
            l.v389 = (l.v387.wrapping_add(1_i64));
            l.v390 = (l.v357.wrapping_add(64_i64));
            return Some(1122);
        }
        1122 => {
            return Some(1123);
        }
        1123 => {
            return Some(if (0_i64 == 0_i64) { 1124 } else { 1126 });
        }
        1124 => {
            l.v391 = (_mm_load_si128(&[l.v389]) as i128);
            l.v387 = (l.v387 as i64).wrapping_sub(8_i64);
            l.v389 = (l.v389 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v391 as i64)]));
            return Some(1123);
        }
        1125 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1123);
        }
        1126 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v387.wrapping_add((((8_i64.wrapping_mul(0_i64)).wrapping_neg()).wrapping_sub(4_i64)))) == 0_i64) { 1127 } else { 1131 });
        }
        1127 => {
            l.v392 = (0_i64.wrapping_neg());
            return Some(if ((l.v387.wrapping_add(((4_i64.wrapping_mul(l.v392)).wrapping_sub(1_i64)))) == 1_i64) { 1128 } else { 1130 });
        }
        1128 => {
            let _ = ((l.v393 as i64), sub_3e86d0(&[(l.v357.wrapping_add(80_i64)), ({ let _ = (l.v387.wrapping_add(((4_i64.wrapping_mul(l.v392)).wrapping_sub(4_i64)))); (l.v387.wrapping_add(((4_i64.wrapping_mul(l.v392)).wrapping_sub(3_i64)))) })]));
            return Some(1133);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            return Some(1131);
        }
        1131 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v390 = (l.v390 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v390 != 0_i64) { 1122 } else { 1132 });
        }
        1132 => {
            l.v393 = (0_i64 as i128);
            return Some(1133);
        }
        1133 => {
            let _ = ((l.ptr.wrapping_add(104_i64)), _mm_cvtsi128_si32(&[(l.v393 as i64)]));
            l.v394 = (l.v357.wrapping_add(40_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v394])])));
            l.v396 = (l.v394.wrapping_add(1_i64));
            l.m = l.v386;
            return Some(1134);
        }
        1134 => {
            return Some(if (l.m != 0_i64) { 1135 } else { 1146 });
        }
        1135 => {
            return Some(1137);
        }
        1136 => {
            l.m = (l.m as i64).wrapping_sub(1_i64) as i64;
            return Some(1134);
        }
        1137 => {
            return Some(if (0_i64 == 0_i64) { 1138 } else { 1140 });
        }
        1138 => {
            l.v398 = (_mm_load_si128(&[l.v396]) as i128);
            l.v394 = (l.v394 as i64).wrapping_sub(8_i64);
            l.v396 = (l.v396 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v398 as i64)]));
            return Some(1137);
        }
        1139 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1137);
        }
        1140 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v394.wrapping_add((((8_i64.wrapping_mul(0_i64)).wrapping_neg()).wrapping_sub(4_i64)))) == 0_i64) { 1141 } else { 1145 });
        }
        1141 => {
            l.v399 = (0_i64.wrapping_neg());
            return Some(if ((l.v394.wrapping_add(((4_i64.wrapping_mul(l.v399)).wrapping_sub(1_i64)))) == 2_i64) { 1142 } else { 1144 });
        }
        1142 => {
            let _ = ((l.v400 as i64), sub_3e86d0(&[(l.v357.wrapping_add(80_i64)), ({ let _ = (l.v394.wrapping_add(((4_i64.wrapping_mul(l.v399)).wrapping_sub(4_i64)))); (l.v394.wrapping_add(((4_i64.wrapping_mul(l.v399)).wrapping_sub(3_i64)))) })]));
            return Some(1147);
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(1134);
        }
        1146 => {
            l.v400 = (0_i64 as i128);
            return Some(1147);
        }
        1147 => {
            let _ = ((l.ptr.wrapping_add(108_i64)), _mm_cvtsi128_si32(&[_mm_xor_si128(&[(l.v400 as i64), 0_i64])]));
            l.v401 = (l.v357.wrapping_add(40_i64));
            let _ = (((0_i64 as u32) as i64), (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v401])])));
            l.v403 = (l.v401.wrapping_add(1_i64));
            l.ii = l.v386;
            return Some(1148);
        }
        1148 => {
            return Some(if (l.ii != 0_i64) { 1149 } else { 1160 });
        }
        1149 => {
            return Some(1151);
        }
        1150 => {
            l.ii = (l.ii as i64).wrapping_sub(1_i64) as i64;
            return Some(1148);
        }
        1151 => {
            return Some(if (0_i64 == 0_i64) { 1152 } else { 1154 });
        }
        1152 => {
            l.v405 = (_mm_load_si128(&[l.v403]) as i128);
            l.v401 = (l.v401 as i64).wrapping_sub(8_i64);
            l.v403 = (l.v403 as i64).wrapping_add(1_i64) as i64;
            let _ = (((0_i64 as u32) as i64), _mm_movemask_epi8(&[(l.v405 as i64)]));
            return Some(1151);
        }
        1153 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1151);
        }
        1154 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v401.wrapping_add((((8_i64.wrapping_mul(0_i64)).wrapping_neg()).wrapping_sub(4_i64)))) == 0_i64) { 1155 } else { 1159 });
        }
        1155 => {
            l.v406 = (0_i64.wrapping_neg());
            return Some(if ((l.v401.wrapping_add(((4_i64.wrapping_mul(l.v406)).wrapping_sub(1_i64)))) == 4_i64) { 1156 } else { 1158 });
        }
        1156 => {
            let _ = ((l.v407 as i64), sub_3e86d0(&[(l.v357.wrapping_add(80_i64)), ({ let _ = (l.v401.wrapping_add(((4_i64.wrapping_mul(l.v406)).wrapping_sub(4_i64)))); (l.v401.wrapping_add(((4_i64.wrapping_mul(l.v406)).wrapping_sub(3_i64)))) })]));
            return Some(1161);
        }
        1157 => {
            return Some(1158);
        }
        1158 => {
            return Some(1159);
        }
        1159 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(1148);
        }
        _ => None,
    }
}

// split-helper 30/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part29(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e86d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            l.v407 = (0_i64 as i128);
            return Some(1161);
        }
        1161 => {
            let _ = ((l.ptr.wrapping_add(112_i64)), _mm_cvtsi128_si32(&[(l.v407 as i64)]));
            l.v424 = (l.v357.wrapping_add(40_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v424])])));
            l.v426 = (l.v424.wrapping_add(1_i64));
            return Some(1162);
        }
        1162 => {
            return Some(if true { 1163 } else { 1176 });
        }
        1163 => {
            return Some(1164);
        }
        1164 => {
            return Some(if (0_i64 == 0_i64) { 1165 } else { 1167 });
        }
        1165 => {
            l.v427 = (_mm_load_si128(&[l.v426]) as i128);
            l.v424 = (l.v424 as i64).wrapping_sub(8_i64);
            l.v426 = (l.v426 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v427 as i64)]));
            return Some(1164);
        }
        1166 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1164);
        }
        1167 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v424.wrapping_add((((8_i64.wrapping_mul(0_i64)).wrapping_neg()).wrapping_sub(4_i64)))) == 0_i64) { 1168 } else { 1172 });
        }
        1168 => {
            l.v428 = (0_i64.wrapping_neg());
            return Some(if ((l.v424.wrapping_add(((4_i64.wrapping_mul(l.v428)).wrapping_sub(1_i64)))) == 5_i64) { 1169 } else { 1171 });
        }
        1169 => {
            return Some(1176);
        }
        1170 => {
            return Some(1171);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(if (((l.v386.wrapping_neg()).wrapping_neg()) == 0_i64) { 1173 } else { 1175 });
        }
        1173 => {
            return Some(1178);
        }
        1174 => {
            return Some(1175);
        }
        1175 => {
            return Some(1162);
        }
        1176 => {
            let _ = ((l.v408 as i64), sub_3e86d0(&[(l.v357.wrapping_add(80_i64)), ({ let _ = (l.v424.wrapping_add(((4_i64.wrapping_mul(l.v428)).wrapping_sub(4_i64)))); (l.v424.wrapping_add(((4_i64.wrapping_mul(l.v428)).wrapping_sub(3_i64)))) })]));
            return Some(1179);
        }
        1177 => {
            let _ = ((l.ptr.wrapping_add(104_i64)), -9223372036854775808_i64);
            let _ = ((l.ptr.wrapping_add(112_i64)), 0_i64);
            return Some(1178);
        }
        1178 => {
            l.v408 = (0_i64 as i128);
            return Some(1179);
        }
        1179 => {
            l.v816 = (((l.v816 as i64) | (1_i64.wrapping_shl(((l.v356 as i64) as u32)))) as i32);
            let _ = ((l.ptr.wrapping_add(116_i64)), _mm_cvtsi128_si32(&[_mm_xor_si128(&[(l.v408 as i64), 0_i64])]));
            l.v409 = ((l.v786 as i64).wrapping_add(89240_i64));
            l.v410 = (l.v409.wrapping_sub(160_i64));
            l.v411 = ((160_i64.wrapping_mul((0_i64.wrapping_add((l.v786 as i64))))) as u64);
            l.v412 = (l.v409.wrapping_add(24_i64));
            l.v4 = l.v768;
            return Some(1180);
        }
        1180 => {
            return Some(if ((l.v411 as i64) == 0_i64) { 1181 } else { 1185 });
        }
        1181 => {
            l.v418 = (l.v358.wrapping_add(64_i64));
            l.v419 = (l.v358.wrapping_add(72_i64));
            return Some(if ((l.v357.wrapping_add(72_i64)) == 0_i64) { 1182 } else { 1183 });
        }
        1182 => {
            l.v418 = (l.v357.wrapping_add(24_i64));
            l.v419 = (l.v357.wrapping_add(32_i64));
            return Some(1183);
        }
        1183 => {
            l.v420 = l.v419;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v418);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v420);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.src]);
            l.v7 = ((l.v786 as i64) as u64);
            return Some(1205);
        }
        1184 => {
            return Some(1185);
        }
        1185 => {
            l.v413 = l.v412;
            l.v414 = (l.v410.wrapping_add(160_i64));
            l.v411 = ((l.v411 as i64).wrapping_sub(160_i64) as u64);
            l.v412 = (l.v412 as i64).wrapping_add(40_i64);
            l.v67 = ((if ((l.v410.wrapping_add(304_i64)) == l.v879) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v410 = (l.v410 as i64).wrapping_add(160_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1180 } else { 1186 });
        }
        1186 => {
            l.v415 = 6_i64;
            return Some(1187);
        }
        1187 => {
            l.v416 = (l.v413 as f32);
            l.v417 = ((l.ptr.wrapping_add((4_i64.wrapping_mul(l.v415)))) as f32);
            return Some(if (l.v413 != (l.v417 as i64)) { 1188 } else { 1190 });
        }
        1188 => {
            return Some(1191);
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            l.v413 = (l.v413 as i64).wrapping_add(1_i64) as i64;
            l.v67 = ((if (0_i64 == 25_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1187 } else { 1191 });
        }
        1191 => {
            return Some(if (((l.v416 as i64) == (l.v417 as i64)) && (((l.v414.wrapping_add(104_i64)) == (l.ptr.wrapping_add(104_i64))) && (((l.v414.wrapping_add(108_i64)) == (l.ptr.wrapping_add(108_i64))) && (((l.v414.wrapping_add(112_i64)) == (l.ptr.wrapping_add(112_i64))) && (((l.v414.wrapping_add(116_i64)) == (l.ptr.wrapping_add(116_i64))) && (((l.v414.wrapping_add(120_i64)) == (l.v877 as i64)) && (((l.v414.wrapping_add(124_i64)) == ((l.v877 as i64).wrapping_add(1_i64))) && (((l.v414.wrapping_add(128_i64)) == ((l.v877 as i64).wrapping_add(2_i64))) && (((l.v414.wrapping_add(132_i64)) == ((l.v877 as i64).wrapping_add(3_i64))) && ((l.v414.wrapping_add(148_i64)) == (((l.v879 as u64) >> 32) as i64))))))))))) { 1192 } else { 1194 });
        }
        1192 => {
            l.v7 = ((l.v786 as i64) as u64);
            return Some(1208);
        }
        1193 => {
            return Some(1194);
        }
        1194 => {
            l.v4 = (l.v414.wrapping_add(16_i64));
            return Some(if (l.v4 != 0_i64) { 1195 } else { 1203 });
        }
        1195 => {
            l.v421 = (l.v414.wrapping_add(8_i64));
            l.v422 = malloc(&[(l.v414.wrapping_add(16_i64))]);
            return Some(if (l.v422 != 0_i64) { 1196 } else { 1198 });
        }
        1196 => {
            l.v423 = l.v422;
            let _ = memcpy(&[l.v422, l.v421, l.v4]);
            return Some(1204);
        }
        1197 => {
            return Some(1198);
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            let _ = sub_16c973(&[1_i64, l.v4]);
            return Some(1200);
        }
        _ => None,
    }
}

// split-helper 31/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part30(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_178920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a8a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            let _ = sub_16c973(&[8_i64, 0_i64]);
            return Some(1201);
        }
        1201 => {
            l.v754 = ((((((l.v754 as i64) >> 8) << 8) | (((0_i64.wrapping_add(8_i64)) as u8) as i64))) as i32);
            let _ = free(&[(l.v355 as i64)]);
            l.v755 = (4_i64 as u64);
            l.v604 = (-2_i64 as u64);
            l.v605 = 0_i64;
            return Some(1458);
        }
        1202 => {
            return Some(1203);
        }
        1203 => {
            l.v423 = 1_i64;
            return Some(1204);
        }
        1204 => {
            let _ = (l.ptr, l.v4);
            let _ = ((l.ptr.wrapping_add(8_i64)), l.v423);
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v4);
            l.v7 = ((l.v786 as i64) as u64);
            l.v4 = l.v768;
            return Some(1205);
        }
        1205 => {
            return Some(if (l.v4 == (l.v904.wrapping_add(0_i64))) { 1206 } else { 1207 });
        }
        1206 => {
            let _ = sub_17a8a0(&[l.v904]);
            l.v780 = (l.v904.wrapping_add(1_i64));
            return Some(1207);
        }
        1207 => {
            let _ = memmove(&[(l.v780.wrapping_add((160_i64.wrapping_mul(0_i64)))), l.ptr, 160_i64]);
            let _ = (l.v905, l.v4);
            return Some(1208);
        }
        1208 => {
            l.v350 = (((l.v7 as i64).wrapping_add(88992_i64)) as u64);
            l.v351 = ((l.v355 as i64) as u64);
            return Some(1210);
        }
        1209 => {
            l.v351 = (l.v351 as i64).wrapping_add(1_i64) as u64;
            return Some(1210);
        }
        1210 => {
            return Some(1050);
        }
        1211 => {
            return Some(1212);
        }
        1212 => {
            let _ = ((l.v923 as i64), 0_i64);
            return Some(1213);
        }
        1213 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 4_i64);
            l.v429 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v430 = ((l.v816 as i64) as i32);
            return Some(if (l.v429 != 0_i64) { 1214 } else { 1268 });
        }
        1214 => {
            l.v768 = l.v4;
            l.v431 = ((l.v7 as i64).wrapping_add(89240_i64));
            l.v432 = (160_i64.wrapping_mul(l.v429));
            l.v433 = 4_i64;
            l.v434 = 0_i64;
            l.v435 = 0_i64;
            return Some(1215);
        }
        1215 => {
            l.v436 = ((l.v431.wrapping_add((l.v434.wrapping_add(144_i64)))) as u32);
            return Some(if (!(_bittest(&[(l.v430 as i64), (l.v436 as i64)]) != 0_i64)) { 1216 } else { 1219 });
        }
        1216 => {
            return Some(if (l.v435 == (0_i64.wrapping_add(0_i64))) { 1217 } else { 1218 });
        }
        1217 => {
            let _ = sub_178920(&[0_i64]);
            l.v430 = ((l.v816 as i64) as i32);
            l.v433 = (0_i64.wrapping_add(1_i64));
            return Some(1218);
        }
        1218 => {
            let _ = ((l.v433.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v436 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v435);
            return Some(1219);
        }
        1219 => {
            l.v434 = (l.v434 as i64).wrapping_add(160_i64);
            return Some(if (l.v432 != l.v434) { 1215 } else { 1220 });
        }
        1220 => {
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v802 = (0_i64.wrapping_add(0_i64));
            l.v7 = ((l.v786 as i64) as u64);
            return Some(if (l.v435 != 0_i64) { 1221 } else { 1265 });
        }
        1221 => {
            l.v817 = ((0_i64.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v435))));
            l.v439 = (0_i64.wrapping_add(1_i64));
            return Some(1222);
        }
        1222 => {
            l.v462 = (l.v439 as i32);
            l.v463 = ((0_i64.wrapping_add((l.v7 as i64))) as u64);
            return Some(if ((l.v463 as i64) != 0_i64) { 1223 } else { 1262 });
        }
        1223 => {
            l.v464 = ((l.v786 as i64).wrapping_add(89240_i64));
            return Some(if ((l.v463 as i64) >= 4_i64) { 1224 } else { 1242 });
        }
        1224 => {
            l.v466 = (l.v464.wrapping_add(320_i64));
            l.v465 = (0_i64 as u64);
            return Some(1225);
        }
        1225 => {
            return Some(if ((l.v466.wrapping_sub(176_i64)) == (l.v462 as i64)) { 1226 } else { 1228 });
        }
        1226 => {
            l.v467 = (l.v466.wrapping_sub(320_i64));
            return Some(1250);
        }
        1227 => {
            return Some(1228);
        }
        1228 => {
            return Some(if ((l.v466.wrapping_sub(16_i64)) == (l.v462 as i64)) { 1229 } else { 1231 });
        }
        1229 => {
            l.v465 = (l.v465 as i64).wrapping_add(1_i64) as u64;
            l.v467 = (l.v464.wrapping_add((160_i64.wrapping_mul((l.v465 as i64)))));
            return Some(1250);
        }
        1230 => {
            return Some(1231);
        }
        1231 => {
            return Some(if ((l.v466.wrapping_add(144_i64)) == (l.v462 as i64)) { 1232 } else { 1234 });
        }
        1232 => {
            l.v467 = (l.v464.wrapping_add((160_i64.wrapping_mul(((l.v465 as i64).wrapping_add(2_i64))))));
            l.v465 = ((l.v465 as i64).wrapping_add(2_i64) as u64);
            return Some(1250);
        }
        1233 => {
            return Some(1234);
        }
        1234 => {
            return Some(if ((l.v466.wrapping_add(304_i64)) == (l.v462 as i64)) { 1235 } else { 1237 });
        }
        1235 => {
            l.v467 = (l.v464.wrapping_add((160_i64.wrapping_mul(((l.v465 as i64).wrapping_add(3_i64))))));
            l.v465 = ((l.v465 as i64).wrapping_add(3_i64) as u64);
            return Some(1250);
        }
        1236 => {
            return Some(1237);
        }
        1237 => {
            l.v465 = ((l.v465 as i64).wrapping_add(4_i64) as u64);
            l.v466 = (l.v466 as i64).wrapping_add(640_i64);
            return Some(if (((l.v463 as i64) & 72057594037927932_i64) != (l.v465 as i64)) { 1225 } else { 1238 });
        }
        1238 => {
            return Some(if (((l.v463 as i64) & 3_i64) == 0_i64) { 1239 } else { 1241 });
        }
        1239 => {
            return Some(1263);
        }
        _ => None,
    }
}

// split-helper 32/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part31(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE12 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            return Some(1241);
        }
        1241 => {
            return Some(1243);
        }
        1242 => {
            l.v465 = (0_i64 as u64);
            return Some(1243);
        }
        1243 => {
            l.v467 = (l.v464.wrapping_add((160_i64.wrapping_mul((l.v465 as i64)))));
            l.v468 = 0_i64;
            return Some(1244);
        }
        1244 => {
            return Some(if ((l.v467.wrapping_add(144_i64)) != (l.v462 as i64)) { 1245 } else { 1249 });
        }
        1245 => {
            l.v468 = (l.v468 as i64).wrapping_sub(1_i64) as i64;
            l.v467 = (l.v467 as i64).wrapping_add(160_i64);
            return Some(if ((((l.v463 as i64) & 3_i64).wrapping_neg()) == l.v468) { 1246 } else { 1248 });
        }
        1246 => {
            return Some(1263);
        }
        1247 => {
            return Some(1248);
        }
        1248 => {
            return Some(1244);
        }
        1249 => {
            l.v465 = ((l.v465 as i64).wrapping_sub(l.v468) as u64);
            return Some(1250);
        }
        1250 => {
            l.v796 = ((l.v786 as i64).wrapping_add(89240_i64));
            return Some(if (l.v467 != 0_i64) { 1251 } else { 1252 });
        }
        1251 => {
            let _ = free(&[(l.v467.wrapping_add(8_i64))]);
            l.v464 = l.v796;
            return Some(1252);
        }
        1252 => {
            l.v763 = 0_i64;
            return Some(if (((l.v465 as i64).wrapping_add(1_i64)) < (l.v463 as i64)) { 1253 } else { 1261 });
        }
        1253 => {
            l.v469 = (((l.v463 as i64).wrapping_add((!(l.v465 as i64)))) as u64);
            l.v470 = (l.v464.wrapping_add(((160_i64.wrapping_mul((l.v465 as i64))).wrapping_add(160_i64))));
            return Some(1254);
        }
        1254 => {
            return Some(if ((l.v470.wrapping_add(36_i64)) == (l.v462 as i64)) { 1255 } else { 1258 });
        }
        1255 => {
            return Some(if (l.v470 != 0_i64) { 1256 } else { 1257 });
        }
        1256 => {
            let _ = free(&[(l.v470.wrapping_add(1_i64))]);
            l.v464 = l.v796;
            return Some(1257);
        }
        1257 => {
            return Some(1259);
        }
        1258 => {
            let _ = memcpy(&[(l.v464.wrapping_add((160_i64.wrapping_mul((l.v465 as i64))))), l.v470, 160_i64]);
            l.v464 = l.v796;
            l.v465 = (l.v465 as i64).wrapping_add(1_i64) as u64;
            return Some(1259);
        }
        1259 => {
            l.v470 = (l.v470 as i64).wrapping_add(20_i64);
            l.v469 = (l.v469 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v469 as i64) != 0_i64) { 1254 } else { 1260 });
        }
        1260 => {
            return Some(1261);
        }
        1261 => {
            let _ = ((0_i64.wrapping_add((l.v786 as i64))), (l.v465 as i64));
            let _ = (0_i64, l.v763);
            return Some(1262);
        }
        1262 => {
            return Some(1263);
        }
        1263 => {
            l.v439 = (l.v439 as i64).wrapping_add(1_i64) as i64;
            let _ = (l.src, 0_i64);
            l.v873 = (0_i64 as i128);
            let _ = ((l.src.wrapping_add(8_i64)), 1_i64);
            let _ = memset(&[(l.src.wrapping_add(16_i64)), 0_i64, 104_i64]);
            let _ = (0_i64, 0_i64);
            l.v875 = ((((((l.v875 as i64) >> 32) << 32) | (((l.v462 as i64) as u32) as i64))) as i128);
            let _ = (((l.v875 as i64).wrapping_add(4_i64)), 1224980198156402688_i64);
            let _ = (BYTE12(&[(l.v875 as i64)]), 4_i64);
            l.v7 = ((l.v786 as i64) as u64);
            let _ = sub_2cd620(&[(l.v786 as i64), l.src]);
            return Some(if (l.v439 != l.v817) { 1222 } else { 1264 });
        }
        1264 => {
            return Some(1265);
        }
        1265 => {
            l.v4 = l.v768;
            return Some(if (l.v802 != 0_i64) { 1266 } else { 1267 });
        }
        1266 => {
            let _ = free(&[0_i64]);
            return Some(1267);
        }
        1267 => {
            return Some(1268);
        }
        1268 => {
            l.v828 = (l.v904.wrapping_add(0_i64));
            l.v471 = l.v780;
            l.v856 = (l.v780.wrapping_add((160_i64.wrapping_mul(l.v4))));
            return Some(if (l.v4 != 0_i64) { 1269 } else { 1309 });
        }
        1269 => {
            l.v855 = (((l.v7 as i64).wrapping_add(89232_i64)) as u64);
            l.v472 = l.v780;
            return Some(1270);
        }
        1270 => {
            l.v471 = (l.v472.wrapping_add(160_i64));
            l.v484 = l.v472;
            l.v819 = (l.v472.wrapping_add(1_i64));
            l.v485 = ((l.v472.wrapping_add(2_i64)) as u64);
            l.v918 = ((l.v472.wrapping_add(120_i64)) as i128);
            l.v917 = ((l.v472.wrapping_add(104_i64)) as i128);
            l.v916 = ((l.v472.wrapping_add(88_i64)) as i128);
            l.v915 = ((l.v472.wrapping_add(72_i64)) as i128);
            l.v914 = ((l.v472.wrapping_add(56_i64)) as i128);
            l.v913 = ((l.v472.wrapping_add(40_i64)) as i128);
            l.v912 = (_mm_loadu_si128(&[(l.v472.wrapping_add(24_i64))]) as i128);
            return Some(if (l.v484 == -1_i64) { 1271 } else { 1273 });
        }
        1271 => {
            return Some(1308);
        }
        1272 => {
            return Some(1273);
        }
        1273 => {
            l.v486 = (l.v472.wrapping_add(17_i64));
            let _ = (((0_i64 as u32) as i64), (l.v472.wrapping_add(36_i64)));
            l.v487 = ((l.v472.wrapping_add(37_i64)) as u32);
            l.v488 = ((l.v472.wrapping_add(152_i64)) as i8);
            l.v489 = ((l.v472.wrapping_add(153_i64)) as i8);
            l.v490 = ((l.v472.wrapping_add(154_i64)) as i8);
            l.v491 = ((l.v472.wrapping_add(155_i64)) as i32);
            l.v492 = ((l.v472.wrapping_add(156_i64)) as i8);
            let _ = ((((((l.v923 as i64) as u64) >> 16) as u8) as i64), (l.v472.wrapping_add(159_i64)));
            l.v923 = ((((((l.v923 as i64) >> 16) << 16) | (((l.v472.wrapping_add(157_i64)) as u16) as i64))) as i128);
            let _ = (0_i64, ((l.v7 as i64).wrapping_add(89240_i64)));
            l.v4 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v493 = ((0_i64.wrapping_sub(160_i64)) as u64);
            l.v494 = (160_i64.wrapping_mul(l.v4));
            l.v797 = ((l.v485 as i64) as u64);
            l.v768 = (((((l.v768 as i64) >> 8) << 8) | (((l.v492 as i64) as u8) as i64)));
            return Some(1274);
        }
        1274 => {
            return Some(if (l.v494 == 0_i64) { 1275 } else { 1291 });
        }
        1275 => {
            return Some(if ((l.v485 as i64) == 0_i64) { 1276 } else { 1281 });
        }
        1276 => {
            l.v473 = 1_i64;
            l.v7 = ((l.v786 as i64) as u64);
            return Some(if (l.v4 == ((l.v786 as i64).wrapping_add(89232_i64))) { 1277 } else { 1279 });
        }
        1277 => {
            return Some(1284);
        }
        1278 => {
            return Some(1279);
        }
        1279 => {
            return Some(1286);
        }
        _ => None,
    }
}

// split-helper 33/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part32(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let BYTE10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let BYTE11 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let BYTE12 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let BYTE9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_17a8a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            return Some(1281);
        }
        1281 => {
            l.v838 = ((l.v491 as i64) as i8);
            l.v812 = ((l.v490 as i64) as i8);
            l.v853 = (((((l.v853 as i64) >> 8) << 8) | (((l.v489 as i64) as u8) as i64)));
            l.v791 = ((l.v488 as i64) as i8);
            l.v765 = ((l.v487 as i64) as u32);
            l.v805 = l.v486;
            l.v832 = l.v484;
            l.v7 = ((l.v485 as i64) as u64);
            l.v503 = malloc(&[(l.v485 as i64)]);
            return Some(if (l.v503 != 0_i64) { 1282 } else { 1288 });
        }
        1282 => {
            l.v473 = l.v503;
            let _ = memcpy(&[l.v503, l.v819, (l.v7 as i64)]);
            l.v7 = ((l.v786 as i64) as u64);
            l.v484 = l.v832;
            l.v486 = l.v805;
            l.v487 = ((l.v765 as i64) as u32);
            l.v488 = ((l.v791 as i64) as i8);
            l.v489 = (l.v853 as i8);
            l.v490 = ((l.v812 as i64) as i8);
            l.v491 = ((((((l.v491 as i64) >> 8) << 8) | (((l.v838 as i64) as u8) as i64))) as i32);
            return Some(if (l.v4 == ((l.v786 as i64).wrapping_add(89232_i64))) { 1283 } else { 1285 });
        }
        1283 => {
            return Some(1284);
        }
        1284 => {
            l.v766 = ((l.v487 as i64) as u32);
            l.v833 = l.v484;
            l.v806 = l.v486;
            l.v792 = ((l.v488 as i64) as i8);
            l.v504 = ((l.v489 as i64) as i8);
            l.v813 = ((l.v490 as i64) as i8);
            l.v839 = ((l.v491 as i64) as i8);
            let _ = sub_17a8a0(&[(l.v855 as i64)]);
            l.v491 = ((((((l.v491 as i64) >> 8) << 8) | (((l.v839 as i64) as u8) as i64))) as i32);
            l.v490 = ((l.v813 as i64) as i8);
            l.v489 = ((l.v504 as i64) as i8);
            l.v488 = ((l.v792 as i64) as i8);
            l.v487 = ((l.v766 as i64) as u32);
            l.v486 = l.v806;
            l.v484 = l.v833;
            let _ = (0_i64, ((l.v7 as i64).wrapping_add(89240_i64)));
            return Some(1285);
        }
        1285 => {
            return Some(1286);
        }
        1286 => {
            l.v474 = (160_i64.wrapping_mul(l.v4));
            l.v475 = ((l.v797 as i64) as u64);
            let _ = ((0_i64.wrapping_add(l.v474)), (l.v797 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(8_i64)))), l.v473);
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(16_i64)))), (l.v797 as i64));
            l.v476 = ((l.v913 as i64) as i128);
            l.v477 = ((l.v914 as i64) as i128);
            l.v478 = ((l.v915 as i64) as i128);
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(24_i64)))), (l.v912 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(40_i64)))), (l.v476 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(56_i64)))), (l.v477 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(72_i64)))), (l.v478 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(88_i64)))), (l.v916 as i64));
            l.v479 = ((l.v918 as i64) as i128);
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(104_i64)))), (l.v917 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(120_i64)))), (l.v479 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(136_i64)))), l.v486);
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(144_i64)))), 0_i64);
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(148_i64)))), (l.v487 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(152_i64)))), (l.v488 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(153_i64)))), (l.v489 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(154_i64)))), (l.v490 as i64));
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(155_i64)))), (l.v491 as i64));
            l.v480 = (l.v768 as i8);
            let _ = ((0_i64.wrapping_add((l.v474.wrapping_add(156_i64)))), l.v768);
            let _ = ((0_i64.wrapping_add((l.v7 as i64))), 0_i64);
            return Some(1307);
        }
        1287 => {
            return Some(1288);
        }
        1288 => {
            return Some(1289);
        }
        1289 => {
            let _ = sub_16c973(&[1_i64, (l.v7 as i64)]);
            return Some(1300);
        }
        1290 => {
            return Some(1291);
        }
        1291 => {
            l.v495 = (((l.v493 as i64).wrapping_add(160_i64)) as u64);
            l.v494 = (l.v494 as i64).wrapping_sub(160_i64);
            l.v67 = ((if (((l.v493 as i64).wrapping_add(304_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v493 = ((l.v493 as i64).wrapping_add(160_i64) as u64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1274 } else { 1292 });
        }
        1292 => {
            l.v804 = l.v486;
            l.v764 = ((l.v487 as i64) as u32);
            l.v790 = ((l.v488 as i64) as i8);
            l.v811 = ((l.v490 as i64) as i8);
            return Some(if ((l.v485 as i64) != 0_i64) { 1293 } else { 1302 });
        }
        1293 => {
            l.v837 = ((l.v491 as i64) as u8);
            l.v853 = (((((l.v853 as i64) >> 8) << 8) | (((l.v489 as i64) as u8) as i64)));
            l.v4 = l.v484;
            let _ = (0_i64, (l.v485 as i64));
            l.v496 = malloc(&[(l.v485 as i64)]);
            return Some(if (l.v496 != 0_i64) { 1294 } else { 1299 });
        }
        1294 => {
            l.v497 = l.v496;
            let _ = memcpy(&[l.v496, l.v819, 0_i64]);
            l.v484 = l.v4;
            l.v486 = l.v804;
            l.v487 = ((l.v764 as i64) as u32);
            l.v488 = ((l.v790 as i64) as i8);
            l.v489 = (l.v853 as i8);
            l.v490 = ((l.v811 as i64) as i8);
            l.v491 = ((l.v837 as i64) as i32);
            return Some(if ((l.v495 as i64) != 0_i64) { 1295 } else { 1297 });
        }
        1295 => {
            return Some(1304);
        }
        1296 => {
            return Some(1297);
        }
        1297 => {
            return Some(1306);
        }
        1298 => {
            return Some(1299);
        }
        1299 => {
            return Some(1300);
        }
        1300 => {
            let _ = sub_16c973(&[1_i64, 0_i64]);
            return Some(1301);
        }
        1301 => {
            let _ = BUG(&[]);
            return Some(1302);
        }
        1302 => {
            l.v497 = 1_i64;
            return Some(if ((l.v495 as i64) != 0_i64) { 1303 } else { 1305 });
        }
        1303 => {
            return Some(1304);
        }
        1304 => {
            l.v831 = l.v484;
            l.v498 = ((l.v489 as i64) as i8);
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | (((l.v491 as i64) as u32) as i64)));
            let _ = free(&[((l.v495 as i64).wrapping_add(8_i64))]);
            l.v491 = ((((((l.v491 as i64) >> 8) << 8) | ((l.v4 as u8) as i64))) as i32);
            l.v490 = ((l.v811 as i64) as i8);
            l.v489 = ((l.v498 as i64) as i8);
            l.v488 = ((l.v790 as i64) as i8);
            l.v487 = ((l.v764 as i64) as u32);
            l.v486 = l.v804;
            l.v484 = l.v831;
            return Some(1305);
        }
        1305 => {
            return Some(1306);
        }
        1306 => {
            l.v475 = ((l.v797 as i64) as u64);
            let _ = ((l.v495 as i64), (l.v797 as i64));
            let _ = (((l.v495 as i64).wrapping_add(8_i64)), l.v497);
            let _ = (((l.v495 as i64).wrapping_add(16_i64)), (l.v797 as i64));
            l.v499 = ((l.v913 as i64) as i128);
            l.v500 = ((l.v914 as i64) as i128);
            l.v501 = ((l.v915 as i64) as i128);
            let _ = (((l.v495 as i64).wrapping_add(24_i64)), (l.v912 as i64));
            let _ = (((l.v495 as i64).wrapping_add(40_i64)), (l.v499 as i64));
            let _ = (((l.v495 as i64).wrapping_add(56_i64)), (l.v500 as i64));
            let _ = (((l.v495 as i64).wrapping_add(72_i64)), (l.v501 as i64));
            let _ = (((l.v495 as i64).wrapping_add(88_i64)), (l.v916 as i64));
            l.v502 = ((l.v918 as i64) as i128);
            let _ = (((l.v495 as i64).wrapping_add(104_i64)), (l.v917 as i64));
            let _ = (((l.v495 as i64).wrapping_add(120_i64)), (l.v502 as i64));
            let _ = (((l.v495 as i64).wrapping_add(136_i64)), l.v486);
            let _ = (((l.v495 as i64).wrapping_add(144_i64)), 0_i64);
            let _ = (((l.v495 as i64).wrapping_add(148_i64)), (l.v487 as i64));
            let _ = (((l.v495 as i64).wrapping_add(152_i64)), (l.v488 as i64));
            let _ = (((l.v495 as i64).wrapping_add(153_i64)), (l.v489 as i64));
            let _ = (((l.v495 as i64).wrapping_add(154_i64)), (l.v490 as i64));
            let _ = (((l.v495 as i64).wrapping_add(155_i64)), (l.v491 as i64));
            l.v480 = (l.v768 as i8);
            let _ = (((l.v495 as i64).wrapping_add(156_i64)), l.v768);
            l.v7 = ((l.v786 as i64) as u64);
            return Some(1307);
        }
        1307 => {
            let _ = (l.src, l.v484);
            let _ = ((l.src.wrapping_add(8_i64)), l.v819);
            let _ = ((l.src.wrapping_add(16_i64)), (l.v475 as i64));
            l.v873 = ((l.v918 as i64) as i128);
            let _ = ((l.src.wrapping_add(104_i64)), (l.v917 as i64));
            let _ = ((l.src.wrapping_add(88_i64)), (l.v916 as i64));
            l.v481 = (_mm_load_si128(&[(l.v912 as i64)]) as i128);
            l.v482 = (_mm_load_si128(&[(l.v913 as i64)]) as i128);
            l.v483 = (_mm_load_si128(&[(l.v914 as i64)]) as i128);
            let _ = ((l.src.wrapping_add(72_i64)), (l.v915 as i64));
            let _ = ((l.src.wrapping_add(56_i64)), (l.v483 as i64));
            let _ = ((l.src.wrapping_add(40_i64)), (l.v482 as i64));
            let _ = ((l.src.wrapping_add(24_i64)), (l.v481 as i64));
            let _ = (0_i64, l.v486);
            let _ = ((l.v875 as i64), __PAIR64__(&[(l.v487 as i64), 0_i64]));
            let _ = (BYTE8(&[(l.v875 as i64)]), (l.v488 as i64));
            let _ = (BYTE9(&[(l.v875 as i64)]), (l.v489 as i64));
            let _ = (BYTE10(&[(l.v875 as i64)]), (l.v490 as i64));
            let _ = (BYTE11(&[(l.v875 as i64)]), (l.v491 as i64));
            let _ = (BYTE12(&[(l.v875 as i64)]), (l.v480 as i64));
            let _ = ((((((l.v875 as i64) as u64) >> 8) as u8) as i64), (((((l.v923 as i64) as u64) >> 16) as u8) as i64));
            let _ = (((l.v875 as i64).wrapping_add(13_i64)), (l.v923 as i64));
            let _ = sub_2cd620(&[(l.v7 as i64), l.src]);
            l.v472 = l.v471;
            return Some(if (l.v471 != l.v856) { 1270 } else { 1308 });
        }
        1308 => {
            return Some(1309);
        }
        1309 => {
            return Some(if (l.v856 != l.v471) { 1310 } else { 1315 });
        }
        1310 => {
            l.v505 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v856.wrapping_sub(l.v471)).wrapping_div(_d) } }) as u64);
            l.v506 = (l.v471.wrapping_add(8_i64));
            return Some(1311);
        }
        1311 => {
            return Some(if ((l.v506.wrapping_sub(1_i64)) != 0_i64) { 1312 } else { 1313 });
        }
        1312 => {
            return Some(1313);
        }
        1313 => {
            l.v506 = (l.v506 as i64).wrapping_add(20_i64);
            l.v505 = (l.v505 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v505 as i64) != 0_i64) { 1311 } else { 1314 });
        }
        1314 => {
            return Some(1315);
        }
        1315 => {
            return Some(if (l.v828 != 0_i64) { 1316 } else { 1317 });
        }
        1316 => {
            let _ = free(&[l.v780]);
            return Some(1317);
        }
        1317 => {
            l.v6 = l.v774;
            return Some(1318);
        }
        1318 => {
            l.v507 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if (l.v507 != 0_i64) { 1319 } else { 1549 });
        }
        1319 => {
            l.v820 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if (_InterlockedIncrement64(&[l.v507]) <= 0_i64) { 1320 } else { 1322 });
        }
        _ => None,
    }
}

// split-helper 34/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part33(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d7040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ec090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ecdf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ed3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            return Some(1301);
        }
        1321 => {
            return Some(1322);
        }
        1322 => {
            l.v508 = ((l.v7 as i64).wrapping_add(87056_i64));
            l.v509 = ((l.v7 as i64) as u64);
            return Some(if (l.v508 != -2_i64) { 1323 } else { 1324 });
        }
        1323 => {
            l.v768 = (((((l.v768 as i64) >> 32) << 32) | ((sub_2ec090(&[(l.v820.wrapping_add(2_i64)), (l.v820.wrapping_add(3_i64))]) as u32) as i64)));
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | (((l.v510 as i64) as u32) as i64)));
            l.v7 = ((((((l.v7 as i64) >> 32) << 32) | ((((l.v7 as i64).wrapping_add(87228_i64)) as u32) as i64))) as u64);
            let _ = (((0_i64 as u32) as i64), (0_i64.wrapping_add((l.v509 as i64))));
            return Some(1324);
        }
        1324 => {
            l.v511 = (1_i64 as i8);
            return Some(if (((l.v509 as i64).wrapping_add(86820_i64)) == 0_i64) { 1325 } else { 1326 });
        }
        1325 => {
            l.v511 = ((((l.v509 as i64).wrapping_add(86816_i64)) ^ 1_i64) as i8);
            return Some(1326);
        }
        1326 => {
            l.v867 = (((((l.v867 as i64) >> 8) << 8) | (((l.v511 as i64) as u8) as i64)));
            l.v512 = ((0_i64.wrapping_add((l.v509 as i64))) as u32);
            return Some(if ((l.v512 as i64) != -1_i64) { 1327 } else { 1545 });
        }
        1327 => {
            let _ = sub_2d7040(&[(l.v820.wrapping_add(2_i64))]);
            l.v513 = sub_18308d0(&[1_i64]);
            return Some(if (l.v513 == ((l.v786 as i64).wrapping_add(88544_i64))) { 1328 } else { 1332 });
        }
        1328 => {
            return Some(if ((l.v514 as i64) < (l.v512 as i64)) { 1329 } else { 1331 });
        }
        1329 => {
            return Some(1546);
        }
        1330 => {
            return Some(1331);
        }
        1331 => {
            return Some(1336);
        }
        1332 => {
            return Some(if (l.v513 < ((l.v786 as i64).wrapping_add(88544_i64))) { 1333 } else { 1335 });
        }
        1333 => {
            return Some(1546);
        }
        1334 => {
            return Some(1335);
        }
        1335 => {
            return Some(1336);
        }
        1336 => {
            l.v516 = sub_18308d0(&[1_i64]);
            l.v518 = ((0_i64.wrapping_add((l.v786 as i64))) as i8);
            l.v519 = ((l.v515 as i64) as u32);
            return Some(match (l.v518 as i64) {
                0_i64 => 1338, /* unrecovered variant at 0x2b43c0 */
                1_i64 => 1340, /* unrecovered variant at 0x2b43c0 */
                2_i64 => 1349, /* unrecovered variant at 0x2b43c0 */
                3_i64 => 1358, /* unrecovered variant at 0x2b43c0 */
                4_i64 => 1359, /* unrecovered variant at 0x2b43c0 */
                _ => 1389, /* unrecovered default arm at 0x2b43c0 */
            });
        }
        1337 => {
            return Some(1338);
        }
        1338 => {
            l.v782 = l.v516;
            l.v829 = ((l.v515 as i64) as u32);
            l.v572 = ((l.v786 as i64) as u64);
            l.v573 = (((l.v786 as i64).wrapping_add(88608_i64)) ^ ((((l.v786 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ ((((l.v786 as i64).wrapping_add(88608_i64)) ^ (((l.v786 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32)))));
            let _ = (((l.v786 as i64).wrapping_add(88608_i64)), (l.v573 ^ (l.v573.wrapping_shl((17_i64 as u32)))));
            l.v574 = (((l.v573 & 3_i64).wrapping_add(1_i64)) as i32);
            l.v575 = l.v820;
            return Some(1391);
        }
        1339 => {
            return Some(1340);
        }
        1340 => {
            l.v633 = l.v516;
            return Some(if (0_i64 > 2_i64) { 1341 } else { 1342 });
        }
        1341 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (((l.v786 as i64).wrapping_add(88636_i64)).wrapping_add(1_i64)));
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 0_i64);
            let _ = sub_600450(&[0_i64, l.ptr, 3_i64, l.src]);
            return Some(1342);
        }
        1342 => {
            let _ = sub_2ed3c0(&[(l.v820.wrapping_add(2_i64)), (l.v820.wrapping_add(3_i64)), 1_i64]);
            return Some(if ((l.v519 as i64) < 600000000_i64) { 1343 } else { 1344 });
        }
        1343 => {
            l.v638 = (((l.v519 as i64).wrapping_add(400000000_i64)) as u32);
            return Some(1347);
        }
        1344 => {
            l.v637 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v637 as i64) != 0_i64) { 1345 } else { 1346 });
        }
        1345 => {
            let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, l.v634, l.v635, l.v636]);
            return Some(1346);
        }
        1346 => {
            l.v638 = (((l.v519 as i64).wrapping_sub(600000000_i64)) as u32);
            return Some(1347);
        }
        1347 => {
            let _ = (((l.v786 as i64).wrapping_add(88544_i64)), l.v633);
            let _ = ((0_i64.wrapping_add((l.v786 as i64))), (l.v638 as i64));
            let _ = ((0_i64.wrapping_add((l.v786 as i64))), 2_i64);
            return Some(1546);
        }
        1348 => {
            return Some(1349);
        }
        1349 => {
            l.v570 = l.v516;
            l.v571 = ((((l.v786 as i64).wrapping_add(88636_i64)).wrapping_add(1_i64)) as i32);
            return Some(if (0_i64 > 2_i64) { 1350 } else { 1351 });
        }
        1350 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (((l.v786 as i64).wrapping_add(88636_i64)).wrapping_add(1_i64)));
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 0_i64);
            let _ = sub_600450(&[0_i64, l.ptr, 3_i64, l.src]);
            return Some(1351);
        }
        1351 => {
            let _ = sub_2ed3c0(&[(l.v820.wrapping_add(2_i64)), (l.v820.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_2ecdf0(&[(l.v820.wrapping_add(2_i64)), (l.v820.wrapping_add(3_i64))]);
            let _ = (((l.v786 as i64).wrapping_add(88636_i64)), (l.v571 as i64));
            return Some(if ((l.v519 as i64) < 300000000_i64) { 1352 } else { 1353 });
        }
        1352 => {
            l.v713 = (((l.v519 as i64).wrapping_add(700000000_i64)) as u32);
            return Some(1356);
        }
        1353 => {
            l.v637 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v637 as i64) != 0_i64) { 1354 } else { 1355 });
        }
        1354 => {
            let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, l.v710, l.v711, l.v712]);
            return Some(1355);
        }
        1355 => {
            l.v713 = (((l.v519 as i64).wrapping_sub(300000000_i64)) as u32);
            return Some(1356);
        }
        1356 => {
            let _ = (((l.v786 as i64).wrapping_add(88544_i64)), l.v570);
            let _ = ((0_i64.wrapping_add((l.v786 as i64))), (l.v713 as i64));
            let _ = ((0_i64.wrapping_add((l.v786 as i64))), 3_i64);
            return Some(1546);
        }
        1357 => {
            return Some(1358);
        }
        1358 => {
            return Some(1359);
        }
        1359 => {
            l.v520 = 0_i64;
            l.v521 = ((l.v786 as i64).wrapping_add(88616_i64));
            let _ = ((l.v870.wrapping_add(0_i64)), (0_i64.wrapping_sub(l.v521)));
            let _ = (((l.v786 as i64).wrapping_add(88616_i64)), 0_i64);
            return Some(if (l.v508 == -2_i64) { 1360 } else { 1361 });
        }
        _ => None,
    }
}

// split-helper 35/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part34(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            let _ = ((l.v919.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v923 as i64), 0_i64);
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = (((0_i64 as u32) as i64), 0_i64);
            return Some(1365);
        }
        1361 => {
            let _ = ((l.v919.wrapping_add(0_i64)), __PAIR64__(&[0_i64, (l.v7 as i64)]));
            let _ = ((l.v923 as i64), __PAIR64__(&[l.v4, l.v768]));
            return Some(if ((l.v7 as i64) != l.v768) { 1362 } else { 1364 });
        }
        1362 => {
            l.v641 = (0_i64 as u8);
            l.v640 = ((l.v786 as i64) as u64);
            return Some(1369);
        }
        1363 => {
            return Some(1364);
        }
        1364 => {
            return Some(1365);
        }
        1365 => {
            l.v639 = ((if ((0_i64 == l.v4) && (l.v520 != l.v521)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v640 = ((l.v786 as i64) as u64);
            return Some(if ((l.v639 as i64) != 0_i64) { 1366 } else { 1367 });
        }
        1366 => {
            l.v641 = (((l.v511 as i64) ^ 1_i64) as u8);
            return Some(1368);
        }
        1367 => {
            l.v641 = (0_i64 as u8);
            return Some(1368);
        }
        1368 => {
            return Some(1369);
        }
        1369 => {
            l.v714 = 0_i64;
            return Some(if (0_i64 >= 3_i64) { 1370 } else { 1379 });
        }
        1370 => {
            l.v785 = l.v516;
            l.v715 = (((l.v640 as i64).wrapping_add(88632_i64)) as u64);
            l.v716 = (((l.v640 as i64).wrapping_add(88636_i64)) as u64);
            l.v717 = 0_i64;
            return Some(if ((l.v641 as i64) != 0_i64) { 1371 } else { 1372 });
        }
        1371 => {
            l.v717 = 0_i64;
            return Some(1372);
        }
        1372 => {
            let _ = ((l.v904.wrapping_add(0_i64)), l.v717);
            let _ = ((l.v904.wrapping_add(1_i64)), ((l.v641 as i64) ^ 3_i64));
            let _ = sub_75f320(&[0_i64]);
            let _ = (l.src, (l.v715 as i64));
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), (l.v716 as i64));
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), l.v919);
            let _ = ((l.src.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(48_i64)), (l.v919.wrapping_add(4_i64)));
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), (l.v923 as i64));
            let _ = ((l.src.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(80_i64)), ((l.v923 as i64).wrapping_add(4_i64)));
            let _ = ((l.src.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(96_i64)), l.v870);
            let _ = ((l.src.wrapping_add(104_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(112_i64)), l.v867);
            let _ = ((l.v873 as i64), 0_i64);
            let _ = (((l.v873 as i64).wrapping_add(1_i64)), l.v904);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v875 as i64), 0_i64);
            let _ = (((l.v875 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(48_i64)), 3_i64);
            let _ = ((l.ptr.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.ptr.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(88_i64)), l.src);
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.ptr.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.ptr.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.ptr.wrapping_add(72_i64)), 3646427234305_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1373 } else { 1374 });
        }
        1373 => {
            let _ = (0_i64, 0_i64);
            return Some(1374);
        }
        1374 => {
            l.v719 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1375 } else { 1376 });
        }
        1375 => {
            l.v719 = 0_i64;
            return Some(1376);
        }
        1376 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v719, l.ptr]); 0_i64 });
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1377 } else { 1378 });
        }
        1377 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1378);
        }
        1378 => {
            l.v640 = ((l.v786 as i64) as u64);
            l.v518 = ((0_i64.wrapping_add((l.v786 as i64))) as i8);
            l.v516 = l.v785;
            return Some(1379);
        }
        1379 => {
            return Some(if ((l.v518 as i64) == 4_i64) { 1380 } else { 1381 });
        }
        1380 => {
            let _ = (((l.v640 as i64).wrapping_add(88592_i64)), l.v516);
            let _ = ((0_i64.wrapping_add((l.v640 as i64))), (l.v519 as i64));
            let _ = (((l.v640 as i64).wrapping_add(89370_i64)), 1_i64);
            return Some(1387);
        }
        1381 => {
            return Some(if ((l.v519 as i64) < 950000000_i64) { 1382 } else { 1383 });
        }
        1382 => {
            l.v720 = (((l.v519 as i64).wrapping_add(50000000_i64)) as u32);
            return Some(1386);
        }
        1383 => {
            l.v637 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v637 as i64) != 0_i64) { 1384 } else { 1385 });
        }
        1384 => {
            let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, l.v714, l.v516, l.v517]);
            return Some(1385);
        }
        1385 => {
            l.v720 = (((l.v519 as i64).wrapping_sub(950000000_i64)) as u32);
            return Some(1386);
        }
        1386 => {
            let _ = (((l.v640 as i64).wrapping_add(88544_i64)), l.v516);
            let _ = ((0_i64.wrapping_add((l.v640 as i64))), (l.v720 as i64));
            let _ = ((0_i64.wrapping_add((l.v640 as i64))), 0_i64);
            return Some(1387);
        }
        1387 => {
            return Some(1546);
        }
        1388 => {
            return Some(1389);
        }
        1389 => {
            return Some(1546);
        }
        1390 => {
            return Some(1391);
        }
        1391 => {
            return Some(1392);
        }
        1392 => {
            return Some(if true { 1393 } else { 1544 });
        }
        1393 => {
            l.v577 = ((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ (((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ (((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ (((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))).wrapping_shl((13_i64 as u32))))))) as u64);
            l.v578 = (((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ (((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))).wrapping_sub((1600_i64.wrapping_mul(((737869762948382065_i64.wrapping_mul(((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ (((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))).wrapping_shr((6_i64 as u32))))).wrapping_shr((64_i64 as u32))))))).wrapping_add(320_i64));
            l.v579 = ((l.v572 as i64) as u64);
            l.v580 = (((l.v577 as i64) ^ (((l.v577 as i64).wrapping_shr((7_i64 as u32))) ^ (((l.v577 as i64) ^ ((l.v577 as i64).wrapping_shr((7_i64 as u32)))).wrapping_shl((17_i64 as u32))))) as u64);
            let _ = (((l.v579 as i64).wrapping_add(88608_i64)), (l.v580 as i64));
            l.v581 = ((({ let _d = 860_i64; if _d == 0 { 0_i64 } else { (l.v580 as i64).wrapping_rem(_d) } }).wrapping_add(240_i64)) as i32);
            return Some(if ((l.v820.wrapping_add(2_i64)) == 0_i64) { 1394 } else { 1509 });
        }
        1394 => {
            l.v584 = (l.v575.wrapping_add(3_i64));
            l.v585 = (l.v584.wrapping_add(136_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v584.wrapping_add(136_i64)), 1_i64, 0_i64]) != 0_i64) { 1395 } else { 1399 });
        }
        1395 => {
            l.v618 = (l.v578 as i32);
            let _ = sub_220730(&[(l.v584.wrapping_add(136_i64))]);
            l.v578 = (((((l.v578 as i64) >> 32) << 32) | (((l.v618 as i64) as u32) as i64)));
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 1396 } else { 1398 });
        }
        1396 => {
            return Some(1401);
        }
        1397 => {
            return Some(1398);
        }
        1398 => {
            return Some(1504);
        }
        1399 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 1400 } else { 1503 });
        }
        _ => None,
    }
}

// split-helper 36/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part35(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            return Some(1401);
        }
        1401 => {
            l.v586 = (0_i64 as i8);
            return Some(if ((l.v584.wrapping_add(140_i64)) != 0_i64) { 1402 } else { 1404 });
        }
        1402 => {
            return Some(1426);
        }
        1403 => {
            return Some(1404);
        }
        1404 => {
            return Some(1405);
        }
        1405 => {
            l.v587 = ((l.v584.wrapping_add(240_i64)) as f64);
            return Some(if (((l.v586 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 1406 } else { 1409 });
        }
        1406 => {
            l.v625 = (l.v578 as i32);
            l.v773 = ((l.v584.wrapping_add(240_i64)) as f64);
            l.v626 = (sub_220540(&[(l.v577 as i64)]) as i8);
            l.v587 = ((l.v773 as i64) as f64);
            l.v578 = (((((l.v578 as i64) >> 32) << 32) | (((l.v625 as i64) as u32) as i64)));
            return Some(if ((l.v626 as i64) == 0_i64) { 1407 } else { 1408 });
        }
        1407 => {
            let _ = ((l.v584.wrapping_add(140_i64)), 1_i64);
            return Some(1408);
        }
        1408 => {
            return Some(1409);
        }
        1409 => {
            return Some(if (_InterlockedExchange(&[l.v585, 0_i64]) == 2_i64) { 1410 } else { 1414 });
        }
        1410 => {
            l.v621 = (l.v578 as i32);
            let _ = (l.v772, (l.v587 as i64));
            let _ = syscall(&[202_i64, (l.v584.wrapping_add(136_i64)), 129_i64, 1_i64]);
            l.v587 = (l.v772 as f64);
            l.v578 = (((((l.v578 as i64) >> 32) << 32) | (((l.v621 as i64) as u32) as i64)));
            l.v588 = (l.v772 as f64);
            return Some(if (l.v772 < 0_i64) { 1411 } else { 1413 });
        }
        1411 => {
            return Some(1412);
        }
        1412 => {
            let _ = sub_172620(&[0_i64, 53_i64, 0_i64]);
            return Some(1413);
        }
        1413 => {
            return Some(1418);
        }
        1414 => {
            l.v588 = ((l.v587 as i64) as f64);
            return Some(if ((l.v587 as i64) < ((0.0_f64).to_bits() as i64)) { 1415 } else { 1417 });
        }
        1415 => {
            return Some(1412);
        }
        1416 => {
            return Some(1417);
        }
        1417 => {
            return Some(1418);
        }
        1418 => {
            return Some(if ((((l.v588 as i64) & 0_i64).wrapping_sub(1_i64)) >= 9218868437227405311_i64) { 1419 } else { 1421 });
        }
        1419 => {
            return Some(1412);
        }
        1420 => {
            return Some(1421);
        }
        1421 => {
            l.v770 = (((l.v581 as i64).wrapping_mul((l.v587 as i64))) as f64);
            l.v589 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa1e30(&[(l.v578.wrapping_mul((l.v587 as i64)))])])]) as i32);
            l.v590 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa1e30(&[(l.v770 as i64)])])]) as i32);
            l.v594 = fmin(&[fmax(&[(l.v589 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]);
            l.v595 = (fmin(&[fmax(&[(l.v590 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as u32);
            return Some(if (_InterlockedCompareExchange(&[l.v585, 1_i64, 0_i64]) != 0_i64) { 1422 } else { 1423 });
        }
        1422 => {
            l.v622 = (l.v594 as u32);
            let _ = sub_220730(&[(l.v584.wrapping_add(136_i64))]);
            l.v594 = (l.v622 as i64);
            return Some(1423);
        }
        1423 => {
            l.v572 = ((l.v786 as i64) as u64);
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 1424 } else { 1428 });
        }
        1424 => {
            l.v623 = (l.v594 as u32);
            l.v624 = (sub_220540(&[l.v591]) as i8);
            l.v594 = (l.v623 as i64);
            l.v586 = (((l.v624 as i64) ^ 1_i64) as i8);
            l.v596 = (l.v584.wrapping_add(140_i64));
            return Some(if (l.v596 != 0_i64) { 1425 } else { 1427 });
        }
        1425 => {
            return Some(1426);
        }
        1426 => {
            let _ = (l.src, (l.v584.wrapping_add(136_i64)));
            let _ = ((l.src.wrapping_add(8_i64)), (l.v586 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, l.src, 0_i64, 0_i64]);
            return Some(1427);
        }
        1427 => {
            return Some(1432);
        }
        1428 => {
            l.v586 = (0_i64 as i8);
            l.v596 = (l.v584.wrapping_add(140_i64));
            return Some(if (l.v596 != 0_i64) { 1429 } else { 1431 });
        }
        1429 => {
            return Some(1426);
        }
        1430 => {
            return Some(1431);
        }
        1431 => {
            return Some(1432);
        }
        1432 => {
            return Some(if ((l.v584.wrapping_add(776_i64)) != 0_i64) { 1433 } else { 1440 });
        }
        1433 => {
            return Some(if (((l.v586 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 1434 } else { 1437 });
        }
        1434 => {
            l.v629 = (l.v594 as u32);
            l.v630 = (sub_220540(&[l.v591]) as i8);
            l.v594 = (l.v629 as i64);
            return Some(if ((l.v630 as i64) == 0_i64) { 1435 } else { 1436 });
        }
        1435 => {
            let _ = ((l.v584.wrapping_add(140_i64)), 1_i64);
            return Some(1436);
        }
        1436 => {
            return Some(1437);
        }
        1437 => {
            return Some(if (_InterlockedExchange(&[l.v585, 0_i64]) == 2_i64) { 1438 } else { 1439 });
        }
        1438 => {
            l.v597 = (l.v594 as u32);
            let _ = syscall(&[202_i64, (l.v584.wrapping_add(136_i64)), 129_i64, 1_i64]);
            l.v594 = (l.v597 as i64);
            return Some(1439);
        }
        1439 => {
            return Some(1501);
        }
        _ => None,
    }
}

// split-helper 37/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part36(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cbcba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cbdda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cc2f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cca790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ea840 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_307e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            return Some(if ((l.v586 as i64) == 0_i64) { 1441 } else { 1446 });
        }
        1441 => {
            l.v596 = 9223372036854775807_i64;
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 1442 } else { 1445 });
        }
        1442 => {
            l.v631 = (l.v594 as i32);
            l.v632 = (sub_220540(&[l.v591]) as i8);
            l.v594 = (((((l.v594 as i64) >> 32) << 32) | (((l.v631 as i64) as u32) as i64)));
            return Some(if ((l.v632 as i64) == 0_i64) { 1443 } else { 1444 });
        }
        1443 => {
            let _ = ((l.v584.wrapping_add(140_i64)), 1_i64);
            return Some(1444);
        }
        1444 => {
            return Some(1445);
        }
        1445 => {
            return Some(1446);
        }
        1446 => {
            return Some(if (_InterlockedExchange(&[l.v585, 0_i64]) == 2_i64) { 1447 } else { 1448 });
        }
        1447 => {
            l.v627 = (l.v594 as i32);
            let _ = syscall(&[202_i64, (l.v584.wrapping_add(136_i64)), 129_i64, 1_i64]);
            l.v594 = (((((l.v594 as i64) >> 32) << 32) | (((l.v627 as i64) as u32) as i64)));
            return Some(1448);
        }
        1448 => {
            l.v771 = ((l.v595 as i64) as u32);
            l.v807 = (l.v594 as u32);
            l.v598 = (l.v584.wrapping_add(64_i64));
            return Some(if ((l.v598.wrapping_add(16_i64)) == -1_i64) { 1449 } else { 1451 });
        }
        1449 => {
            return Some(1450);
        }
        1450 => {
            let _ = sub_172730(&[48589877_i64, 41_i64, 0_i64, l.v596, l.v592, l.v593]);
            return Some(1451);
        }
        1451 => {
            l.v599 = ((l.v584.wrapping_add(784_i64)) as i32);
            l.v600 = malloc(&[24_i64]);
            return Some(if (l.v600 == 0_i64) { 1452 } else { 1453 });
        }
        1452 => {
            let _ = sub_16c986(&[1_i64, 24_i64]);
            return Some(1453);
        }
        1453 => {
            l.v601 = l.v600;
            l.v602 = (l.v598.wrapping_add(16_i64));
            let _ = (l.v600, 393236_i64);
            let _ = ((l.v600.wrapping_add(1_i64)), (l.v599 as i64));
            let _ = ((l.v600.wrapping_add(8_i64)), 0_i64);
            let _ = (l.src, 24_i64);
            let _ = ((l.src.wrapping_add(8_i64)), l.v600);
            let _ = ((l.src.wrapping_add(16_i64)), 24_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 4_i64);
            let _ = ((l.v904.wrapping_add(0_i64)), l.v600);
            let _ = ((l.v904.wrapping_add(1_i64)), 0_i64);
            let _ = sub_2ea840(&[0_i64, l.v602, l.v904, 1_i64, (l.src.wrapping_add(24_i64)), 1_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 255_i64) { 1454 } else { 1456 });
        }
        1454 => {
            l.v605 = (0_i64.wrapping_add(1_i64));
            l.v610 = (((0_i64.wrapping_add(0_i64)) | (((((0_i64.wrapping_add(7_i64)).wrapping_shl((16_i64 as u32))) | ((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64))).wrapping_shl((40_i64 as u32))) | ((0_i64.wrapping_add(1_i64)).wrapping_shl((8_i64 as u32))))) as u64);
            let _ = free(&[l.v601]);
            return Some(1460);
        }
        1455 => {
            return Some(1456);
        }
        1456 => {
            l.v603 = (0_i64.wrapping_add(1_i64));
            let _ = free(&[l.v601]);
            let _ = sub_307e20(&[l.v904, l.v602, l.v603]);
            l.v604 = ((l.v904.wrapping_add(0_i64)) as u64);
            l.v355 = ((l.v904.wrapping_add(1_i64)) as u64);
            l.v605 = l.v905;
            return Some(if ((l.v904.wrapping_add(0_i64)) != -3_i64) { 1457 } else { 1464 });
        }
        1457 => {
            let _ = (l.n, l.v906);
            let _ = (l.v919, (l.v905.wrapping_add(8_i64)));
            l.v754 = (((((l.v904.wrapping_add(1_i64)) as u32) as i64).wrapping_shr((8_i64 as u32))) as i32);
            l.v755 = (((l.v904.wrapping_add(1_i64)) & -65281_i64) as u64);
            return Some(1458);
        }
        1458 => {
            l.v610 = (((l.v755 as i64) | ((l.v754 as i64).wrapping_shl((8_i64 as u32)))) as u64);
            l.v868 = (l.v919 as i128);
            l.v869 = (l.n as i128);
            return Some(if ((l.v604 as i64) == -2_i64) { 1459 } else { 1461 });
        }
        1459 => {
            return Some(1460);
        }
        1460 => {
            l.v604 = (-9223372036854775806_i64 as u64);
            return Some(1462);
        }
        1461 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v869 as i64));
            let _ = (0_i64, (l.v868 as i64));
            return Some(1462);
        }
        1462 => {
            return Some(1463);
        }
        1463 => {
            let _ = (l.src, (l.v604 as i64));
            let _ = ((l.src.wrapping_add(8_i64)), (l.v610 as i64));
            let _ = ((l.src.wrapping_add(16_i64)), l.v605);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(40_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = sub_172770(&[0_i64, 34_i64, l.src, 0_i64, 0_i64]);
            return Some(1464);
        }
        1464 => {
            let _ = sub_1cc2f00(&[0_i64, (l.v904.wrapping_add(1_i64)), l.v905]);
            l.v606 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 1465 } else { 1467 });
        }
        1465 => {
            return Some(1201);
        }
        1466 => {
            return Some(1467);
        }
        1467 => {
            l.v607 = (0_i64.wrapping_add(1_i64));
            l.v605 = (0_i64.wrapping_add(2_i64));
            let _ = (l.v919, (0_i64.wrapping_add(2_i64)));
            let _ = (l.n, (0_i64.wrapping_add(4_i64)));
            let _ = free(&[(l.v355 as i64)]);
            let _ = ((l.v870.wrapping_add(2_i64)), l.n);
            let _ = (l.v870, l.v919);
            let _ = ((0_i64.wrapping_add(4_i64)), l.n);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v919);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v606);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v607);
            let _ = sub_1cbcba0(&[l.src, 0_i64]);
            return Some(if (l.v606 != 0_i64) { 1468 } else { 1469 });
        }
        1468 => {
            let _ = free(&[l.v607]);
            return Some(1469);
        }
        1469 => {
            return Some(if (l.src == -1_i64) { 1470 } else { 1472 });
        }
        1470 => {
            l.v610 = ((((l.src.wrapping_add(4_i64)).wrapping_shl((8_i64 as u32))) | 4_i64) as u64);
            l.v604 = (-9223372036854775806_i64 as u64);
            return Some(1463);
        }
        1471 => {
            return Some(1472);
        }
        1472 => {
            l.v608 = ((l.src.wrapping_add(4_i64)) as f64);
            l.v596 = (l.src.wrapping_add(20_i64));
            l.v921 = ((l.src.wrapping_add(28_i64)) as i128);
            l.v922 = ((l.src.wrapping_add(44_i64)) as i128);
            l.v923 = ((l.src.wrapping_add(60_i64)) as i128);
            l.v924 = ((l.src.wrapping_add(76_i64)) as i128);
            l.v925 = (l.src.wrapping_add(92_i64));
            l.v869 = ((l.src.wrapping_add(44_i64)) as i128);
            l.v868 = ((l.src.wrapping_add(28_i64)) as i128);
            return Some(if (l.src == 2_i64) { 1473 } else { 1474 });
        }
        1473 => {
            let _ = ((l.ptr.wrapping_add(80_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(92_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(36_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(68_i64)), 0_i64);
            return Some(1475);
        }
        1474 => {
            let _ = ((l.ptr.wrapping_add(4_i64)), (l.src.wrapping_add(4_i64)));
            let _ = ((l.ptr.wrapping_add(20_i64)), (l.src.wrapping_add(20_i64)));
            l.v596 = (l.ptr.wrapping_add(28_i64));
            let _ = ((l.ptr.wrapping_add(44_i64)), (l.v869 as i64));
            let _ = ((l.ptr.wrapping_add(28_i64)), (l.v868 as i64));
            let _ = ((l.ptr.wrapping_add(92_i64)), l.v925);
            l.v608 = ((l.v923 as i64) as f64);
            let _ = ((l.ptr.wrapping_add(76_i64)), (l.v924 as i64));
            let _ = ((l.ptr.wrapping_add(60_i64)), (l.v923 as i64));
            return Some(1475);
        }
        1475 => {
            let _ = (l.ptr, 1_i64);
            let _ = ((l.ptr.wrapping_add(4_i64)), (l.v807 as i64));
            let _ = ((l.ptr.wrapping_add(8_i64)), ((l.v771 as i64) | 4294967296_i64));
            let _ = ((l.ptr.wrapping_add(16_i64)), __PAIR64__(&[(l.v771 as i64), (l.v807 as i64)]));
            l.v609 = (l.v584.wrapping_add(64_i64));
            return Some(if ((l.v609.wrapping_add(16_i64)) == -1_i64) { 1476 } else { 1478 });
        }
        1476 => {
            return Some(1450);
        }
        1477 => {
            return Some(1478);
        }
        1478 => {
            l.v610 = ((l.v609.wrapping_add(16_i64)) as u64);
            l.v611 = ((l.v584.wrapping_add(784_i64)) as i32);
            let _ = sub_1cbdda0(&[l.v919, l.ptr, (l.src.wrapping_add(92_i64)), l.v596, (l.v608 as i64)]);
            let _ = (l.v906, 8192_i64);
            let _ = ((l.v905.wrapping_add(8_i64)), (l.v611 as i64));
            let _ = ((l.v905.wrapping_add(12_i64)), 176093659176_i64);
            let _ = ((l.v905.wrapping_add(20_i64)), 18_i64);
            let _ = ((l.v904.wrapping_add(0_i64)), -1_i64);
            l.v834 = (l.v919.wrapping_add(1_i64));
            let _ = ((l.v904.wrapping_add(1_i64)), (l.v919.wrapping_add(1_i64)));
            let _ = (l.v905, (l.n.wrapping_add(0_i64)));
            let _ = sub_1cca790(&[l.src, l.v904]);
            l.v612 = (l.src as i128);
            l.v814 = (l.src.wrapping_add(24_i64));
            l.v793 = (l.src.wrapping_add(48_i64));
            let _ = (0_i64, (l.src.wrapping_add(8_i64)));
            l.v856 = (l.src.wrapping_add(32_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.src.wrapping_add(32_i64)));
            l.v853 = (l.src.wrapping_add(56_i64));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.src.wrapping_add(56_i64)));
            let _ = sub_2ea840(&[l.v870, (l.v610 as i64), 0_i64, 3_i64, (l.src.wrapping_add(72_i64)), 0_i64]);
            l.v613 = ((((l.v870.wrapping_add(0_i64)) as u8) as i64) as i32);
            l.v605 = (l.v870.wrapping_add(1_i64));
            return Some(if ((((l.v870.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 1479 } else { 1480 });
        }
        1479 => {
            l.v610 = (((((l.v870.wrapping_add(0_i64)) as u8) as i64) | (((((((((l.v870.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64).wrapping_shl((16_i64 as u32))) | (l.v870.wrapping_add(5_i64))).wrapping_shl((40_i64 as u32))) | ((l.v870.wrapping_add(1_i64)).wrapping_shl((8_i64 as u32))))) as u64);
            return Some(1480);
        }
        _ => None,
    }
}

// split-helper 38/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part37(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qword_3287B98 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c7fa90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_24ed70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_24edc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            return Some(if ((l.v612 as i64) > 0_i64) { 1481 } else { 1482 });
        }
        1481 => {
            let _ = free(&[((l.v612 as i64).wrapping_add(1_i64))]);
            return Some(1482);
        }
        1482 => {
            return Some(if (l.v814 > 0_i64) { 1483 } else { 1484 });
        }
        1483 => {
            let _ = free(&[l.v856]);
            return Some(1484);
        }
        1484 => {
            l.v572 = ((l.v786 as i64) as u64);
            return Some(if (l.v793 > 0_i64) { 1485 } else { 1486 });
        }
        1485 => {
            let _ = free(&[l.v853]);
            return Some(1486);
        }
        1486 => {
            return Some(if ((l.v919.wrapping_add(0_i64)) != 0_i64) { 1487 } else { 1488 });
        }
        1487 => {
            let _ = free(&[l.v834]);
            return Some(1488);
        }
        1488 => {
            return Some(if ((l.v613 as i64) != 255_i64) { 1489 } else { 1491 });
        }
        1489 => {
            return Some(1460);
        }
        1490 => {
            return Some(1491);
        }
        1491 => {
            l.v614 = ((l.v610 as i64).wrapping_add(104_i64));
            l.v595 = ((l.v771 as i64) as u32);
            return Some(if (0_i64 == 2_i64) { 1492 } else { 1496 });
        }
        1492 => {
            return Some(if (0_i64 == 0_i64) { 1493 } else { 1495 });
        }
        1493 => {
            return Some(1498);
        }
        1494 => {
            return Some(1495);
        }
        1495 => {
            return Some(1500);
        }
        1496 => {
            l.v628 = ((l.v610 as i64).wrapping_add(104_i64));
            let _ = sub_24ed70(&[]);
            l.v614 = l.v628;
            l.v595 = ((l.v771 as i64) as u32);
            return Some(if (0_i64 == 0_i64) { 1497 } else { 1499 });
        }
        1497 => {
            return Some(1498);
        }
        1498 => {
            let _ = sub_24edc0(&[l.v614]);
            return Some(1499);
        }
        1499 => {
            return Some(1500);
        }
        1500 => {
            let _ = qword_3287B98(&[l.v614, l.v605]);
            l.v594 = (l.v807 as i64);
            return Some(1501);
        }
        1501 => {
            let _ = sub_1c7fa90(&[(l.v584.wrapping_add(16_i64)), l.v594, (l.v595 as i64)]);
            l.v575 = l.v820;
            return Some(1535);
        }
        1502 => {
            return Some(1503);
        }
        1503 => {
            return Some(1504);
        }
        1504 => {
            l.v619 = (l.v578 as i32);
            l.v620 = (sub_220540(&[(l.v577 as i64)]) as i8);
            l.v578 = (((((l.v578 as i64) >> 32) << 32) | (((l.v619 as i64) as u32) as i64)));
            l.v586 = (((l.v620 as i64) ^ 1_i64) as i8);
            return Some(if ((l.v584.wrapping_add(140_i64)) != 0_i64) { 1505 } else { 1507 });
        }
        1505 => {
            return Some(1426);
        }
        1506 => {
            return Some(1507);
        }
        1507 => {
            return Some(1405);
        }
        1508 => {
            return Some(1509);
        }
        1509 => {
            l.v582 = (l.v575.wrapping_add(3_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v582.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 1510 } else { 1518 });
        }
        1510 => {
            l.v615 = (l.v578 as u32);
            let _ = sub_220730(&[(l.v582.wrapping_add(16_i64))]);
            l.v578 = (l.v615 as i64);
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 1511 } else { 1517 });
        }
        1511 => {
            return Some(1512);
        }
        1512 => {
            l.v616 = (l.v578 as u32);
            l.v617 = (sub_220540(&[(l.v577 as i64)]) as i8);
            l.v578 = (l.v616 as i64);
            l.v583 = (((l.v617 as i64) ^ 1_i64) as i8);
            return Some(if ((l.v582.wrapping_add(20_i64)) != 0_i64) { 1513 } else { 1515 });
        }
        1513 => {
            return Some(1514);
        }
        1514 => {
            let _ = (l.src, (l.v582.wrapping_add(16_i64)));
            let _ = ((l.src.wrapping_add(8_i64)), (l.v583 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, l.src, 0_i64, 0_i64]);
            return Some(1515);
        }
        1515 => {
            return Some(1526);
        }
        1516 => {
            return Some(1517);
        }
        1517 => {
            return Some(1522);
        }
        1518 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 1519 } else { 1521 });
        }
        1519 => {
            return Some(1512);
        }
        _ => None,
    }
}

// split-helper 39/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part38(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184ac10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c631a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ddc20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ec830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_332f30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            return Some(1521);
        }
        1521 => {
            return Some(1522);
        }
        1522 => {
            l.v583 = (0_i64 as i8);
            return Some(if ((l.v582.wrapping_add(20_i64)) != 0_i64) { 1523 } else { 1525 });
        }
        1523 => {
            return Some(1514);
        }
        1524 => {
            return Some(1525);
        }
        1525 => {
            return Some(1526);
        }
        1526 => {
            return Some(if (((l.v582.wrapping_add(2496_i64)) == 2_i64) || ((((l.v582.wrapping_add(2516_i64)) & 3_i64) == 0_i64) && (((!(l.v582.wrapping_add(2516_i64))) & 240_i64) != 0_i64))) { 1527 } else { 1528 });
        }
        1527 => {
            let _ = sub_1c631a0(&[(l.v582.wrapping_add(24_i64)), l.v578, (l.v581 as i64)]);
            return Some(1528);
        }
        1528 => {
            return Some(if (_InterlockedCompareExchange8(&[((l.v575.wrapping_add(15_i64)).wrapping_add(17_i64)), 1_i64, 0_i64]) == 0_i64) { 1529 } else { 1530 });
        }
        1529 => {
            let _ = sub_332f30(&[(l.v575.wrapping_add(17_i64)), l.v578]);
            return Some(1530);
        }
        1530 => {
            l.v572 = ((l.v786 as i64) as u64);
            return Some(if (((l.v583 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.v577 as i64)]) == 0_i64))) { 1531 } else { 1532 });
        }
        1531 => {
            let _ = ((l.v582.wrapping_add(20_i64)), 1_i64);
            return Some(1532);
        }
        1532 => {
            return Some(if (_InterlockedExchange(&[(l.v582.wrapping_add(16_i64)), 0_i64]) == 2_i64) { 1533 } else { 1534 });
        }
        1533 => {
            let _ = syscall(&[202_i64, (l.v582.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return Some(1534);
        }
        1534 => {
            return Some(1535);
        }
        1535 => {
            l.v576 = ((((l.v572 as i64).wrapping_add(88632_i64)).wrapping_add(1_i64)) as u32);
            let _ = (((l.v572 as i64).wrapping_add(88632_i64)), (l.v576 as i64));
            return Some(if ((((l.v574 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 1536 } else { 1543 });
        }
        1536 => {
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 2_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 8_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 16_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 100_i64);
            let _ = ((l.src.wrapping_add(48_i64)), 250_i64);
            l.v642 = ((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ (((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ ((((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32))) ^ ((((l.v572 as i64).wrapping_add(88608_i64)) ^ (((l.v572 as i64).wrapping_add(88608_i64)).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))).wrapping_shl((17_i64 as u32)))))) as u64);
            let _ = (((l.v572 as i64).wrapping_add(88608_i64)), (l.v642 as i64));
            l.v643 = (((2635249153387078803_i64.wrapping_mul((l.v642 as i64))).wrapping_shr((64_i64 as u32))) as i32);
            l.v644 = ((l.src.wrapping_add((8_i64.wrapping_mul(((l.v642 as i64).wrapping_sub((7_i64.wrapping_mul((((l.v643 as i64).wrapping_add((((l.v642 as i64).wrapping_sub((l.v643 as i64))).wrapping_shr((1_i64 as u32))))).wrapping_shr((2_i64 as u32))))))))))) as u64);
            let _ = (((l.v572 as i64).wrapping_add(88544_i64)), sub_184ac10(&[l.v782, (l.v829 as i64), ({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v644 as i64).wrapping_div(_d) } }), (1000000_i64.wrapping_mul(({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v644 as i64).wrapping_rem(_d) } }))), 0_i64]));
            let _ = ((0_i64.wrapping_add((l.v572 as i64))), (l.v645 as i64));
            l.v646 = (((l.v572 as i64).wrapping_add(88636_i64)) as u32);
            l.v647 = (((l.v572 as i64).wrapping_add(88644_i64)) as u32);
            return Some(if (((l.v646 as i64) < (l.v647 as i64)) && (({ let _d = 10_i64; if _d == 0 { 0_i64 } else { (l.v576 as i64).wrapping_div(_d) } }) > (l.v646 as i64))) { 1537 } else { 1538 });
        }
        1537 => {
            let _ = ((0_i64.wrapping_add((l.v572 as i64))), 1_i64);
            return Some(1541);
        }
        1538 => {
            return Some(if (((l.v646 as i64) >= (l.v647 as i64)) && ((l.v576 as i64) >= ((l.v572 as i64).wrapping_add(88640_i64)))) { 1539 } else { 1540 });
        }
        1539 => {
            let _ = ((0_i64.wrapping_add((l.v572 as i64))), 4_i64);
            let _ = (((l.v572 as i64).wrapping_add(88544_i64)), sub_184ac10(&[l.v782, (l.v829 as i64), ({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { ((0_i64.wrapping_add((l.v572 as i64))).wrapping_add(1500_i64)).wrapping_div(_d) } }), (1000000_i64.wrapping_mul(({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { ((0_i64.wrapping_add((l.v572 as i64))).wrapping_add(1500_i64)).wrapping_rem(_d) } }))), 0_i64]));
            let _ = ((0_i64.wrapping_add((l.v572 as i64))), (l.v731 as i64));
            return Some(1540);
        }
        1540 => {
            return Some(1541);
        }
        1541 => {
            return Some(1544);
        }
        1542 => {
            return Some(1543);
        }
        1543 => {
            return Some(1392);
        }
        1544 => {
            return Some(1545);
        }
        1545 => {
            return Some(1546);
        }
        1546 => {
            l.v7 = ((l.v786 as i64) as u64);
            l.v6 = l.v774;
            return Some(if (_InterlockedDecrement64(&[l.v820]) == 0_i64) { 1547 } else { 1548 });
        }
        1547 => {
            let _ = sub_2f1ad0(&[l.v820]);
            return Some(1548);
        }
        1548 => {
            return Some(1549);
        }
        1549 => {
            let _ = sub_2ddc20(&[(l.v7 as i64), 0_i64]);
            l.v721 = (((l.v7 as i64).wrapping_add(88664_i64)) as u32);
            return Some(if ((l.v721 as i64) != -1_i64) { 1550 } else { 1571 });
        }
        1550 => {
            l.v722 = l.v6;
            l.v723 = ((l.v7 as i64).wrapping_add(88656_i64));
            l.v724 = sub_18308d0(&[1_i64]);
            l.v726 = ((if (l.v724 < l.v723) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v724 == l.v723) { 1551 } else { 1567 });
        }
        1551 => {
            l.v6 = l.v722;
            return Some(if ((l.v725 as i64) < (l.v721 as i64)) { 1552 } else { 1554 });
        }
        1552 => {
            return Some(1572);
        }
        1553 => {
            return Some(1554);
        }
        1554 => {
            return Some(1555);
        }
        1555 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 21_i64);
            l.v727 = (((l.v7 as i64).wrapping_add(88664_i64)) as i32);
            let _ = (((l.v7 as i64).wrapping_add(88664_i64)), -1_i64);
            return Some(if ((l.v727 as i64) != -1_i64) { 1556 } else { 1565 });
        }
        1556 => {
            l.v728 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if (l.v728 != 0_i64) { 1557 } else { 1558 });
        }
        1557 => {
            let _ = sub_2ec830(&[(l.v728.wrapping_add(16_i64)), (l.v728.wrapping_add(24_i64))]);
            return Some(1558);
        }
        1558 => {
            return Some(if (0_i64 >= 3_i64) { 1559 } else { 1564 });
        }
        1559 => {
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(48_i64)), 3_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(88_i64)), l.ptr);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 3796751089665_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1560 } else { 1561 });
        }
        _ => None,
    }
}

// split-helper 40/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part39(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtepi32_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ddf70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2e0440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6009c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            let _ = (0_i64, 0_i64);
            return Some(1561);
        }
        1561 => {
            l.v730 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1562 } else { 1563 });
        }
        1562 => {
            l.v730 = 0_i64;
            return Some(1563);
        }
        1563 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v730, l.src]); 0_i64 });
            return Some(1564);
        }
        1564 => {
            return Some(1565);
        }
        1565 => {
            return Some(1572);
        }
        1566 => {
            return Some(1567);
        }
        1567 => {
            l.v6 = l.v722;
            return Some(if (!((l.v726 as i64) != 0_i64)) { 1568 } else { 1570 });
        }
        1568 => {
            return Some(1555);
        }
        1569 => {
            return Some(1570);
        }
        1570 => {
            return Some(1571);
        }
        1571 => {
            return Some(1572);
        }
        1572 => {
            l.v67 = ((if (((l.v7 as i64).wrapping_add(89370_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((l.v7 as i64).wrapping_add(89370_i64)), 0_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1573 } else { 1574 });
        }
        1573 => {
            let _ = sub_2ddf70(&[(l.v7 as i64), l.v6]);
            return Some(1574);
        }
        1574 => {
            let _ = sub_6009c0(&[l.ptr, ((l.v7 as i64).wrapping_add(88856_i64))]);
            return Some(if (l.ptr == 1_i64) { 1575 } else { 1576 });
        }
        1575 => {
            let _ = ((l.src.wrapping_add(8_i64)), _mm_unpacklo_pd(&[((l.v7 as i64).wrapping_add(89336_i64)), _mm_cvtpd_ps(&[(l.ptr.wrapping_add(8_i64))])]));
            let _ = (l.src, -9223372036854775806_i64);
            let _ = sub_2cd620(&[(l.v7 as i64), l.src]);
            return Some(1576);
        }
        1576 => {
            let _ = sub_2e0440(&[(l.v7 as i64), l.v6]);
            return None;
        }
        1577 => {
            return Some(1578);
        }
        1578 => {
            return Some(if ((l.v131 as i64) != 4_i64) { 1579 } else { 1585 });
        }
        1579 => {
            return Some(1580);
        }
        1580 => {
            l.v842 = 0_i64;
            l.v843 = (0_i64 as i32);
            l.v844 = (l.v830 as i32);
            l.v845 = ((l.v27 as i64) as u64);
            l.v846 = ((l.v131 as i64) as i16);
            l.v847 = (l.v768 as u16);
            l.v848 = ((l.v29 as i64) as f32);
            l.v849 = (l.v801 as u16);
            l.v850 = (l.v6 as u16);
            l.v851 = (0_i64 as i32);
            return Some(if (0_i64 == -1_i64) { 1581 } else { 1583 });
        }
        1581 => {
            return Some(526);
        }
        1582 => {
            return Some(1583);
        }
        1583 => {
            return Some(1652);
        }
        1584 => {
            return Some(1585);
        }
        1585 => {
            l.v251 = (((l.v7 as i64).wrapping_add(88992_i64)) as u64);
            return Some(if ((l.v27 as i64) >= (l.v251 as i64)) { 1586 } else { 1588 });
        }
        1586 => {
            return Some(1630);
        }
        1587 => {
            return Some(1588);
        }
        1588 => {
            l.v252 = (((l.v7 as i64).wrapping_add(89120_i64)) as u64);
            return Some(if ((l.v27 as i64) >= (l.v252 as i64)) { 1589 } else { 1590 });
        }
        1589 => {
            let _ = sub_172658(&[(l.v27 as i64), ((l.v7 as i64).wrapping_add(89120_i64)), 0_i64]);
            return Some(1590);
        }
        1590 => {
            return Some(if ((l.v801 != 3_i64) || (((({ l.v253 = (0_i64.wrapping_add((l.v7 as i64))); (l.v253 as i64) }).wrapping_add((((l.v27 as i64).wrapping_shl((8_i64 as u32))).wrapping_add(16_i64)))) <= l.v6) || ({ let _ = ({ l.v254 = (l.v253.wrapping_add((((l.v27 as i64).wrapping_shl((8_i64 as u32))).wrapping_add(8_i64)))); (l.v254 as i64) }); ({ let _ = ({ l.v255 = (16_i64.wrapping_mul(l.v6)); (l.v255 as i64) }); (({ l.v256 = ((l.v254.wrapping_add(l.v255)) as i32); (l.v256 as i64) }) == 2_i64) }) }))) { 1591 } else { 1593 });
        }
        1591 => {
            l.v842 = 0_i64;
            l.v843 = (0_i64 as i32);
            l.v844 = (l.v830 as i32);
            l.v845 = ((l.v27 as i64) as u64);
            l.v846 = (4_i64 as i16);
            return Some(989);
        }
        1592 => {
            return Some(1593);
        }
        1593 => {
            l.v855 = (0_i64 as u64);
            l.v257 = (l.v255.wrapping_add(l.v254));
            l.v258 = (_mm_cvtepi32_ps(&[(l.v257.wrapping_add(8_i64))]) as i128);
            l.v259 = (((_mm_shuffle_ps(&[(l.v258 as i64), (l.v258 as i64), 85_i64]).wrapping_add(0_i64)).wrapping_sub(((l.v258 as i64).wrapping_add(0_i64)))) as f32);
            l.v260 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.v259 as i64) != ((0.0_f64).to_bits() as i64)) { 1594 } else { 1597 });
        }
        1594 => {
            l.v260 = (((0.1_f64).to_bits() as i64) as f32);
            return Some(if ((l.v256 as i64) == 1_i64) { 1595 } else { 1596 });
        }
        1595 => {
            l.v260 = ((({ let _d = (l.v259 as i64); if _d == 0 { 0_i64 } else { (l.v257.wrapping_add(4_i64)).wrapping_div(_d) } }).wrapping_add(({ let _d = (l.v259 as i64); if _d == 0 { 0_i64 } else { (l.v257.wrapping_add(4_i64)).wrapping_div(_d) } }))) as f32);
            return Some(1596);
        }
        1596 => {
            return Some(1597);
        }
        1597 => {
            l.v261 = ((l.v7 as i64).wrapping_add(89112_i64));
            l.v862 = (160_i64.wrapping_mul((l.v27 as i64)));
            l.v825 = l.v261;
            l.v776 = (l.v261.wrapping_add((160_i64.wrapping_mul((l.v27 as i64)))));
            l.v758 = ((l.v29 as i64) as f32);
            return Some(if ((((219_i64.wrapping_shr(((l.v768.wrapping_sub(1_i64)) as u32))) & (if ((l.v768.wrapping_sub(1_i64)) < 8_i64) { 1_i64 } else { 0_i64 })) != 0_i64) && (({ l.v262 = (l.v776.wrapping_add(8_i64)); (l.v262 as i64) }) != 0_i64)) { 1598 } else { 1639 });
        }
        1598 => {
            l.v263 = ((0_i64.wrapping_add((l.v768.wrapping_sub(1_i64)))) as i16);
            l.v264 = (l.v776.wrapping_add(5_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v264])])));
            l.v266 = (l.v264.wrapping_add(1_i64));
            return Some(1599);
        }
        1599 => {
            return Some(if true { 1600 } else { 1613 });
        }
        _ => None,
    }
}

// split-helper 41/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part40(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17a800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e86d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            return Some(1601);
        }
        1601 => {
            return Some(if (0_i64 == 0_i64) { 1602 } else { 1604 });
        }
        1602 => {
            l.v267 = (_mm_load_si128(&[l.v266]) as i128);
            l.v264 = (l.v264 as i64).wrapping_sub(8_i64);
            l.v266 = (l.v266 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v267 as i64)]));
            return Some(1601);
        }
        1603 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1601);
        }
        1604 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v264.wrapping_add((((8_i64.wrapping_mul(0_i64)).wrapping_neg()).wrapping_sub(4_i64)))) == 0_i64) { 1605 } else { 1609 });
        }
        1605 => {
            l.v268 = (0_i64.wrapping_neg());
            return Some(if ((l.v264.wrapping_add(((4_i64.wrapping_mul(l.v268)).wrapping_sub(1_i64)))) == (l.v263 as i64)) { 1606 } else { 1608 });
        }
        1606 => {
            return Some(1613);
        }
        1607 => {
            return Some(1608);
        }
        1608 => {
            return Some(1609);
        }
        1609 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(if (((l.v262.wrapping_neg()).wrapping_neg()) == 0_i64) { 1610 } else { 1612 });
        }
        1610 => {
            return Some(1640);
        }
        1611 => {
            return Some(1612);
        }
        1612 => {
            return Some(1599);
        }
        1613 => {
            l.v840 = (0_i64 as i32);
            l.v852 = (l.v27 as i64);
            l.v269 = (l.v264.wrapping_add(((4_i64.wrapping_mul(l.v268)).wrapping_sub(4_i64))));
            l.v270 = (l.v264.wrapping_add(((4_i64.wrapping_mul(l.v268)).wrapping_sub(3_i64))));
            l.v909 = (l.v776.wrapping_add(80_i64));
            l.v866 = (l.v269 as u32);
            l.v865 = (l.v270 as u32);
            l.v854 = ((l.v260 as i64) as f32);
            let _ = (((l.v271 as i64).wrapping_add(0_i64)), sub_3e86d0(&[(l.v776.wrapping_add(80_i64)), l.v269, l.v270]));
            l.v272 = (fminf(&[((1.0_f64).to_bits() as i64), fsqrt(&[((((l.v271 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v271 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v758 as i64).wrapping_mul((l.v758 as i64)))))])]) as f32);
            return Some(if ((l.v854 as i64) >= (l.v272 as i64)) { 1614 } else { 1615 });
        }
        1614 => {
            l.v274 = (((0.0_f64).to_bits() as i64) as f32);
            l.v275 = ((((((l.v275 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            return Some(1616);
        }
        1615 => {
            l.v273 = (({ let _d = (l.v272 as i64); if _d == 0 { 0_i64 } else { ({ let _d = (((1.0_f64).to_bits() as i64).wrapping_sub((l.v854 as i64))); if _d == 0 { 0_i64 } else { ((l.v272 as i64).wrapping_sub((l.v854 as i64))).wrapping_div(_d) } }).wrapping_div(_d) } }) as f32);
            l.v274 = (((l.v758 as i64).wrapping_mul((l.v273 as i64))) as f32);
            let _ = (((l.v271 as i64).wrapping_add(0_i64)), (((l.v271 as i64).wrapping_add(0_i64)).wrapping_mul((l.v273 as i64))));
            l.v275 = ((_mm_cvtsi128_si32(&[_mm_cmpeq_ss(&[(l.v271 as i64), 0_i64])]) & 1_i64) as i32);
            return Some(1616);
        }
        1616 => {
            l.v300 = l.v852;
            return Some(if (((219_i64.wrapping_shr((((l.v263 as i64).wrapping_sub(1_i64)) as u32))) & (if (((l.v263 as i64).wrapping_sub(1_i64)) < 8_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 1617 } else { 1618 });
        }
        1617 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1618);
        }
        1618 => {
            l.v854 = ((l.v274 as i64) as f32);
            return Some(if ((((l.v275 as i64) & (if ((l.v274 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) != 0_i64) && ((l.v776.wrapping_add(((0_i64.wrapping_add(((l.v263 as i64).wrapping_sub(1_i64)))).wrapping_add(152_i64)))) == 1_i64)) { 1619 } else { 1628 });
        }
        1619 => {
            l.v778 = (0_i64.wrapping_add(((l.v263 as i64).wrapping_sub(1_i64))));
            l.v301 = (sub_3e86d0(&[l.v909, (l.v866 as i64), (l.v865 as i64)]) as f32);
            l.v302 = ((l.v840 as i64) as i32);
            l.v300 = l.v852;
            return Some(if ((l.v301 as i64) != ((0.0_f64).to_bits() as i64)) { 1620 } else { 1627 });
        }
        1620 => {
            l.v303 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v304 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(if (l.v304 == (l.v303 as i64)) { 1621 } else { 1622 });
        }
        1621 => {
            let _ = sub_17a800(&[((l.v7 as i64).wrapping_add(89072_i64))]);
            l.v302 = ((l.v840 as i64) as i32);
            l.v300 = l.v852;
            l.v303 = (((l.v7 as i64).wrapping_add(89072_i64)) as u64);
            l.v304 = ((l.v7 as i64).wrapping_add(89096_i64));
            return Some(1622);
        }
        1622 => {
            let _ = (((l.v7 as i64).wrapping_add(89096_i64)), (l.v304.wrapping_add(1_i64)));
            l.v305 = ((((l.v7 as i64).wrapping_add(89088_i64)).wrapping_add(l.v304)) as u64);
            l.v306 = (0_i64 as u64);
            return Some(if ((l.v305 as i64) >= (l.v303 as i64)) { 1623 } else { 1624 });
        }
        1623 => {
            l.v306 = ((l.v303 as i64) as u64);
            return Some(1624);
        }
        1624 => {
            l.v307 = (0_i64.wrapping_add((l.v7 as i64)));
            l.v308 = (5_i64.wrapping_mul(((l.v305 as i64).wrapping_sub((l.v306 as i64)))));
            let _ = ((l.v307.wrapping_add((8_i64.wrapping_mul(l.v308)))), 0_i64);
            let _ = ((l.v307.wrapping_add(((8_i64.wrapping_mul(l.v308)).wrapping_add(8_i64)))), (l.v302 as i64));
            let _ = ((l.v307.wrapping_add(((8_i64.wrapping_mul(l.v308)).wrapping_add(16_i64)))), l.v300);
            let _ = ((l.v307.wrapping_add(((8_i64.wrapping_mul(l.v308)).wrapping_add(24_i64)))), 4_i64);
            let _ = ((l.v307.wrapping_add(((8_i64.wrapping_mul(l.v308)).wrapping_add(26_i64)))), (l.v263 as i64));
            let _ = ((l.v307.wrapping_add(((8_i64.wrapping_mul(l.v308)).wrapping_add(28_i64)))), 0_i64);
            let _ = ((l.v307.wrapping_add(((8_i64.wrapping_mul(l.v308)).wrapping_add(32_i64)))), (l.v866 as i64));
            let _ = ((l.v307.wrapping_add(((8_i64.wrapping_mul(l.v308)).wrapping_add(34_i64)))), (l.v865 as i64));
            l.v252 = (((l.v7 as i64).wrapping_add(89120_i64)) as u64);
            return Some(if (l.v300 >= (l.v252 as i64)) { 1625 } else { 1626 });
        }
        1625 => {
            let _ = sub_172658(&[l.v300, ((l.v7 as i64).wrapping_add(89120_i64)), 0_i64]);
            return Some(1626);
        }
        1626 => {
            l.v825 = ((l.v7 as i64).wrapping_add(89112_i64));
            let _ = ((l.v778.wrapping_add((l.v825.wrapping_add((152_i64.wrapping_add(l.v862)))))), 0_i64);
            l.v251 = (((l.v7 as i64).wrapping_add(88992_i64)) as u64);
            return Some(1627);
        }
        1627 => {
            return Some(1628);
        }
        1628 => {
            return Some(if (l.v300 >= (l.v251 as i64)) { 1629 } else { 1631 });
        }
        1629 => {
            return Some(1630);
        }
        1630 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1631);
        }
        1631 => {
            let _ = (0_i64, (l.v855 as i64));
            return Some(if (l.v300 >= (l.v252 as i64)) { 1632 } else { 1633 });
        }
        1632 => {
            let _ = sub_172658(&[l.v852, (l.v252 as i64), 0_i64]);
            return Some(1633);
        }
        1633 => {
            l.v309 = l.v862;
            l.v310 = (sub_3e86d0(&[(l.v862.wrapping_add((l.v825.wrapping_add(80_i64)))), 3_i64, l.v6]) as f32);
            l.v297 = ((l.v854 as i64) as f32);
            return Some(if ((l.v310 as i64) == (l.v854 as i64)) { 1634 } else { 1635 });
        }
        1634 => {
            l.v311 = sub_18308d0(&[0_i64]);
            l.v297 = ((l.v854 as i64) as f32);
            let _ = (0_i64, l.v311);
            let _ = (((0_i64 as u32) as i64), (l.v312 as i64));
            l.v131 = (7_i64 as i16);
            l.v27 = (l.v852 as u64);
            return Some(1638);
        }
        1635 => {
            l.v131 = (4_i64 as i16);
            return Some(if (((219_i64.wrapping_shr(((l.v768.wrapping_sub(1_i64)) as u32))) & (if ((l.v768.wrapping_sub(1_i64)) < 8_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1636 } else { 1637 });
        }
        1636 => {
            let _ = ((l.v309.wrapping_add((l.v825.wrapping_add(((0_i64.wrapping_add((l.v768.wrapping_sub(1_i64)))).wrapping_add(152_i64)))))), (if ((l.v854 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            return Some(1637);
        }
        1637 => {
            l.v27 = (l.v852 as u64);
            let _ = (((0_i64 as u32) as i64), (l.v840 as i64));
            return Some(1638);
        }
        1638 => {
            return Some(1648);
        }
        1639 => {
            return Some(1640);
        }
        _ => None,
    }
}

// split-helper 42/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1640..1680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part41(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1847590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2bcad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e86d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7af8d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1640 => {
            l.v292 = (0_i64 as i32);
            l.v293 = (l.v27 as i64);
            l.v294 = (fminf(&[((1.0_f64).to_bits() as i64), fsqrt(&[((l.v29 as i64).wrapping_mul((l.v29 as i64)))])]) as f32);
            l.v295 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if ((l.v260 as i64) < (l.v294 as i64)) { 1641 } else { 1642 });
        }
        1641 => {
            l.v295 = ((({ let _d = (l.v294 as i64); if _d == 0 { 0_i64 } else { ({ let _d = (((1.0_f64).to_bits() as i64).wrapping_sub((l.v260 as i64))); if _d == 0 { 0_i64 } else { ((l.v294 as i64).wrapping_sub((l.v260 as i64))).wrapping_div(_d) } }).wrapping_div(_d) } }).wrapping_mul((l.v29 as i64))) as f32);
            return Some(1642);
        }
        1642 => {
            l.v826 = ((l.v295 as i64) as f32);
            l.v296 = (sub_3e86d0(&[(l.v776.wrapping_add(80_i64)), 3_i64, l.v6]) as f32);
            l.v297 = ((l.v826 as i64) as f32);
            let _ = (0_i64, (l.v855 as i64));
            return Some(if ((l.v296 as i64) == (l.v826 as i64)) { 1643 } else { 1644 });
        }
        1643 => {
            l.v298 = sub_18308d0(&[0_i64]);
            l.v297 = ((l.v826 as i64) as f32);
            let _ = (0_i64, l.v298);
            let _ = (((0_i64 as u32) as i64), (l.v299 as i64));
            l.v131 = (7_i64 as i16);
            l.v27 = (l.v293 as u64);
            return Some(1647);
        }
        1644 => {
            l.v131 = (4_i64 as i16);
            return Some(if (((219_i64.wrapping_shr(((l.v768.wrapping_sub(1_i64)) as u32))) & (if ((l.v768.wrapping_sub(1_i64)) < 8_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1645 } else { 1646 });
        }
        1645 => {
            let _ = ((l.v776.wrapping_add(((0_i64.wrapping_add((l.v768.wrapping_sub(1_i64)))).wrapping_add(152_i64)))), (if ((l.v826 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            return Some(1646);
        }
        1646 => {
            l.v27 = (l.v293 as u64);
            let _ = (((0_i64 as u32) as i64), (l.v292 as i64));
            return Some(1647);
        }
        1647 => {
            return Some(1648);
        }
        1648 => {
            l.v29 = ((l.v758 as i64) as f32);
            l.v842 = 0_i64;
            l.v843 = (0_i64 as i32);
            l.v845 = ((l.v27 as i64) as u64);
            l.v846 = ((l.v131 as i64) as i16);
            l.v847 = (l.v768 as u16);
            l.v848 = ((l.v297 as i64) as f32);
            l.v849 = (3_i64 as u16);
            l.v850 = (l.v6 as u16);
            return Some(if (0_i64 == -1_i64) { 1649 } else { 1651 });
        }
        1649 => {
            return Some(526);
        }
        1650 => {
            return Some(1651);
        }
        1651 => {
            return Some(1652);
        }
        1652 => {
            l.v73 = (l.v6 as i32);
            return Some(if ((l.v131 as i64) != 7_i64) { 1653 } else { 1655 });
        }
        1653 => {
            return Some(526);
        }
        1654 => {
            return Some(1655);
        }
        1655 => {
            return Some(532);
        }
        1656 => {
            return Some(1657);
        }
        1657 => {
            l.v60 = 8_i64;
            l.v768 = 0_i64;
            l.v61 = 0_i64;
            return Some(1688);
        }
        1658 => {
            let _ = sub_1847590(&[l.src, l.v57, (l.v58 as i64)]);
            l.v4 = (l.src.wrapping_add(8_i64));
            return Some(if (l.src == -1_i64) { 1659 } else { 1663 });
        }
        1659 => {
            let _ = (0_i64, 0_i64);
            return Some(if (((((l.src.wrapping_add(8_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.src.wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 1660 } else { 1661 });
        }
        1660 => {
            l.v798 = (1_i64 != 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)).wrapping_sub(1_i64));
            let _ = (0_i64, 0_i64);
            return Some(1662);
        }
        1661 => {
            l.v798 = (1_i64 != 0_i64);
            return Some(1662);
        }
        1662 => {
            l.v4 = 1_i64;
            return Some(1664);
        }
        1663 => {
            let _ = (0_i64, (l.src.wrapping_add(16_i64)));
            l.v798 = ((if (l.src == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1664);
        }
        1664 => {
            l.v733 = sub_1842010(&[l.v57, (l.v58 as i64)]);
            return Some(if ((l.v733 != 0_i64) && ((((l.v733 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v733 & 3_i64) != 0_i64))) { 1665 } else { 1666 });
        }
        1665 => {
            let _ = (l.v733.wrapping_sub(1_i64));
            return Some(1666);
        }
        1666 => {
            let _ = (l.ptr, 0_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(16_i64)), l.v4);
            let _ = ((l.ptr.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(48_i64)), 42949672970_i64);
            let _ = ((l.ptr.wrapping_add(56_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(64_i64)), 0_i64);
            let _ = sub_7af8d0(&[l.v904, l.ptr]);
            return Some(if ((l.v904.wrapping_add(0_i64)) == -1_i64) { 1667 } else { 1668 });
        }
        1667 => {
            l.v60 = 8_i64;
            l.v768 = 0_i64;
            l.v61 = 0_i64;
            return Some(1680);
        }
        1668 => {
            l.v808 = 0_i64;
            l.v734 = malloc(&[96_i64]);
            return Some(if (l.v734 == 0_i64) { 1669 } else { 1671 });
        }
        1669 => {
            l.v756 = (sub_16c973(&[8_i64, 96_i64]) as f64);
            let _ = sub_2bcad0(&[(l.v756 as i64)]);
            return None;
        }
        1670 => {
            return Some(1671);
        }
        1671 => {
            l.v735 = l.v734;
            let _ = ((l.v734.wrapping_add(2_i64)), l.v905);
            let _ = (l.v734, l.v904);
            let _ = ((l.v923 as i64), 4_i64);
            let _ = (((l.v923 as i64).wrapping_add(1_i64)), l.v734);
            let _ = ((l.v924 as i64), 1_i64);
            let _ = ((l.src.wrapping_add(64_i64)), (l.ptr.wrapping_add(64_i64)));
            l.v736 = (_mm_loadu_si128(&[(l.ptr.wrapping_add(32_i64))]) as i128);
            let _ = ((l.src.wrapping_add(48_i64)), (l.ptr.wrapping_add(48_i64)));
            let _ = ((l.src.wrapping_add(32_i64)), (l.v736 as i64));
            let _ = qmemcpy(&[l.src, l.ptr, 32_i64]);
            l.v61 = 1_i64;
            l.v737 = 0_i64;
            let _ = (0_i64, l.src);
            return Some(1672);
        }
        1672 => {
            return Some(if true { 1673 } else { 1679 });
        }
        1673 => {
            let _ = sub_7af8d0(&[0_i64, l.src]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 1674 } else { 1676 });
        }
        1674 => {
            return Some(1679);
        }
        1675 => {
            return Some(1676);
        }
        1676 => {
            return Some(if (l.v61 == (l.v923 as i64)) { 1677 } else { 1678 });
        }
        1677 => {
            let _ = sub_18ae00(&[(l.v923 as i64), l.v61, 1_i64, 8_i64, 24_i64]);
            l.v735 = ((l.v923 as i64).wrapping_add(1_i64));
            return Some(1678);
        }
        1678 => {
            let _ = ((l.v735.wrapping_add((l.v737.wrapping_add(5_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v735.wrapping_add((l.v737.wrapping_add(3_i64)))), 0_i64);
            let _ = ((l.v924 as i64), 0_i64);
            l.v737 = (l.v737 as i64).wrapping_add(3_i64);
            return Some(1672);
        }
        1679 => {
            l.v60 = ((l.v923 as i64).wrapping_add(1_i64));
            l.v768 = (l.v923 as i64);
            let _ = (0_i64, l.v808);
            return Some(1680);
        }
        _ => None,
    }
}

// split-helper 43/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1680..1720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part42(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78e6e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1680 => {
            return Some(if (!((l.v798 as i64) != 0_i64)) { 1681 } else { 1682 });
        }
        1681 => {
            let _ = free(&[l.v4]);
            return Some(1682);
        }
        1682 => {
            return Some(if ((l.v919.wrapping_add(0_i64)) != 0_i64) { 1683 } else { 1684 });
        }
        1683 => {
            let _ = free(&[(l.v919.wrapping_add(1_i64))]);
            return Some(1684);
        }
        1684 => {
            return Some(if (0_i64 == 0_i64) { 1685 } else { 1687 });
        }
        1685 => {
            return Some(1689);
        }
        1686 => {
            return Some(1687);
        }
        1687 => {
            return Some(1688);
        }
        1688 => {
            let _ = free(&[l.v56]);
            return Some(1689);
        }
        1689 => {
            l.v800 = (l.v60.wrapping_add((24_i64.wrapping_mul(l.v61))));
            let _ = (0_i64, l.v60);
            l.v67 = ((if (l.v61 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v7 = ((l.v786 as i64) as u64);
            l.v801 = l.v60;
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1690 } else { 1760 });
        }
        1690 => {
            let _ = (0_i64, (l.v60.wrapping_add(24_i64)));
            l.v738 = l.v800;
            return Some(1691);
        }
        1691 => {
            return Some(if true { 1692 } else { 1759 });
        }
        1692 => {
            l.v355 = ((0_i64.wrapping_sub(24_i64)) as u64);
            return Some(if ((l.v355 as i64) == -1_i64) { 1693 } else { 1695 });
        }
        1693 => {
            return Some(1759);
        }
        1694 => {
            return Some(1695);
        }
        1695 => {
            let _ = (0_i64, (0_i64.wrapping_sub(24_i64)));
            l.v739 = (0_i64.wrapping_sub(16_i64));
            l.v4 = ((0_i64.wrapping_sub(24_i64)).wrapping_add(16_i64));
            return Some(if (sub_78e6e0(&[l.v739, l.v4]) == 0_i64) { 1696 } else { 1698 });
        }
        1696 => {
            return Some(1751);
        }
        1697 => {
            return Some(1698);
        }
        1698 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 1699 } else { 1710 });
        }
        1699 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 1700 } else { 1709 });
        }
        1700 => {
            return Some(1701);
        }
        1701 => {
            return Some(if (0_i64 != 0_i64) { 1702 } else { 1704 });
        }
        1702 => {
            return Some(1717);
        }
        1703 => {
            return Some(1704);
        }
        1704 => {
            l.v451 = (0_i64 as u64);
            l.v740 = 0_i64;
            return Some(if (0_i64 <= 15_i64) { 1705 } else { 1707 });
        }
        1705 => {
            return Some(1727);
        }
        1706 => {
            return Some(1707);
        }
        1707 => {
            return Some(1740);
        }
        1708 => {
            return Some(1709);
        }
        1709 => {
            return Some(1714);
        }
        1710 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 1711 } else { 1713 });
        }
        1711 => {
            return Some(1701);
        }
        1712 => {
            return Some(1713);
        }
        1713 => {
            return Some(1714);
        }
        1714 => {
            l.v744 = (sub_220540(&[l.v452]) as u32);
            return Some(if (0_i64 != 0_i64) { 1715 } else { 1725 });
        }
        1715 => {
            l.v738 = l.v800;
            return Some(if ((l.v744 as i64) != 0_i64) { 1716 } else { 1720 });
        }
        1716 => {
            return Some(1717);
        }
        1717 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v452]) == 0_i64)) { 1718 } else { 1719 });
        }
        1718 => {
            let _ = (0_i64, 1_i64);
            return Some(1719);
        }
        1719 => {
            return Some(1720);
        }
        _ => None,
    }
}

// split-helper 44/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1720..1760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part43(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1720 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 1721 } else { 1723 });
        }
        1721 => {
            return Some(1744);
        }
        1722 => {
            return Some(1723);
        }
        1723 => {
            return Some(1751);
        }
        1724 => {
            return Some(1725);
        }
        1725 => {
            l.v451 = ((l.v744 as i64) as u64);
            l.v451 = ((((((l.v451 as i64) >> 8) << 8) | ((((l.v744 as i64) ^ 1_i64) as u8) as i64))) as u64);
            l.v740 = 0_i64;
            return Some(if (0_i64 <= 15_i64) { 1726 } else { 1739 });
        }
        1726 => {
            return Some(1727);
        }
        1727 => {
            return Some(if (l.v4 < 0_i64) { 1728 } else { 1730 });
        }
        1728 => {
            return Some(472);
        }
        1729 => {
            return Some(1730);
        }
        1730 => {
            return Some(if (l.v4 != 0_i64) { 1731 } else { 1735 });
        }
        1731 => {
            l.v788 = ((l.v451 as i64) as u16);
            l.v741 = malloc(&[l.v4]);
            return Some(if (l.v741 == 0_i64) { 1732 } else { 1734 });
        }
        1732 => {
            return Some(1199);
        }
        1733 => {
            return Some(1734);
        }
        1734 => {
            l.v767 = l.v741;
            let _ = memcpy(&[l.v741, l.v739, l.v4]);
            l.v451 = ((((((l.v451 as i64) >> 16) << 16) | (((l.v788 as i64) as u16) as i64))) as u64);
            return Some(1736);
        }
        1735 => {
            l.v767 = (0_i64.wrapping_add(1_i64));
            return Some(1736);
        }
        1736 => {
            return Some(if (l.v740 == 0_i64) { 1737 } else { 1738 });
        }
        1737 => {
            l.v788 = ((l.v451 as i64) as u16);
            let _ = sub_224400(&[0_i64]);
            l.v451 = ((((((l.v451 as i64) >> 8) << 8) | (((l.v788 as i64) as u8) as i64))) as u64);
            return Some(1738);
        }
        1738 => {
            l.v742 = 0_i64;
            l.v743 = (3_i64.wrapping_mul(l.v740));
            let _ = ((0_i64.wrapping_add((8_i64.wrapping_mul(l.v743)))), l.v4);
            let _ = ((l.v742.wrapping_add(((8_i64.wrapping_mul(l.v743)).wrapping_add(8_i64)))), l.v767);
            let _ = ((l.v742.wrapping_add(((8_i64.wrapping_mul(l.v743)).wrapping_add(16_i64)))), l.v4);
            let _ = (0_i64, (l.v740.wrapping_add(1_i64)));
            return Some(1739);
        }
        1739 => {
            return Some(1740);
        }
        1740 => {
            return Some(if (((l.v451 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v452]) == 0_i64))) { 1741 } else { 1742 });
        }
        1741 => {
            let _ = (0_i64, 1_i64);
            return Some(1742);
        }
        1742 => {
            l.v738 = l.v800;
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 1743 } else { 1750 });
        }
        1743 => {
            return Some(1744);
        }
        1744 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(if ((l.v355 as i64) == 0_i64) { 1745 } else { 1747 });
        }
        1745 => {
            return Some(1755);
        }
        1746 => {
            return Some(1747);
        }
        1747 => {
            return Some(1748);
        }
        1748 => {
            let _ = free(&[l.v739]);
            return Some(1755);
        }
        1749 => {
            return Some(1750);
        }
        1750 => {
            return Some(1751);
        }
        1751 => {
            return Some(if ((l.v355 as i64) != 0_i64) { 1752 } else { 1754 });
        }
        1752 => {
            return Some(1748);
        }
        1753 => {
            return Some(1754);
        }
        1754 => {
            return Some(1755);
        }
        1755 => {
            let _ = (0_i64, 24_i64);
            let _ = (0_i64, 24_i64);
            l.v7 = ((l.v786 as i64) as u64);
            return Some(if (0_i64 == l.v738) { 1756 } else { 1758 });
        }
        1756 => {
            return Some(1767);
        }
        1757 => {
            return Some(1758);
        }
        1758 => {
            return Some(1691);
        }
        1759 => {
            return Some(1760);
        }
        _ => None,
    }
}

// split-helper 45/45 | addr=0x2b43c0 | source=crates/kr-app/src/native.rs:836 | blocks=1760..1792
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2b43c0_part44(l: &mut Locals2B43C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c46220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_29f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ee2e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ff370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b078b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b53f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1760 => {
            return Some(if (l.v800 != 0_i64) { 1761 } else { 1766 });
        }
        1761 => {
            l.v745 = (({ let _d = 24_i64; if _d == 0 { 0_i64 } else { (l.v800.wrapping_sub(0_i64)).wrapping_div(_d) } }) as u64);
            let _ = (0_i64, 8_i64);
            return Some(1762);
        }
        1762 => {
            return Some(if ((0_i64.wrapping_sub(8_i64)) != 0_i64) { 1763 } else { 1764 });
        }
        1763 => {
            let _ = free(&[0_i64]);
            return Some(1764);
        }
        1764 => {
            let _ = (0_i64, 24_i64);
            l.v745 = (l.v745 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v745 as i64) != 0_i64) { 1762 } else { 1765 });
        }
        1765 => {
            return Some(1766);
        }
        1766 => {
            return Some(1767);
        }
        1767 => {
            return Some(if (l.v768 != 0_i64) { 1768 } else { 1769 });
        }
        1768 => {
            let _ = free(&[l.v801]);
            return Some(1769);
        }
        1769 => {
            return Some(509);
        }
        1770 => {
            return Some(1771);
        }
        1771 => {
            let _ = sub_5ff370(&[((l.a1 as i64).wrapping_add(88856_i64))]);
            l.v42 = ((l.v7 as i64).wrapping_add(88928_i64));
            return Some(if (l.v42 != 0_i64) { 1772 } else { 1775 });
        }
        1772 => {
            let _ = sub_b078b0(&[((l.v7 as i64).wrapping_add(88928_i64))]);
            return Some(if (_InterlockedDecrement64(&[l.v42]) == 0_i64) { 1773 } else { 1774 });
        }
        1773 => {
            let _ = sub_1cf6440(&[((l.v7 as i64).wrapping_add(88928_i64))]);
            return Some(1774);
        }
        1774 => {
            return Some(1775);
        }
        1775 => {
            let _ = (((l.v7 as i64).wrapping_add(88928_i64)), 0_i64);
            l.v43 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if (l.v43 != 0_i64) { 1776 } else { 1779 });
        }
        1776 => {
            let _ = sub_2ee2e0(&[l.src, (l.v43.wrapping_add(16_i64)), (l.v43.wrapping_add(24_i64))]);
            return Some(if (l.src <= -9223372036854775803_i64) { 1777 } else { 1778 });
        }
        1777 => {
            let _ = sub_1c46220(&[l.src]);
            return Some(1778);
        }
        1778 => {
            return Some(1779);
        }
        1779 => {
            return Some(if (((l.v7 as i64).wrapping_add(87056_i64)) != -2_i64) { 1780 } else { 1781 });
        }
        1780 => {
            let _ = sub_29f8f0(&[((l.v7 as i64).wrapping_add(87056_i64))]);
            return Some(1781);
        }
        1781 => {
            let _ = (((l.v7 as i64).wrapping_add(87056_i64)), -2_i64);
            l.v44 = ((l.v7 as i64).wrapping_add(89328_i64));
            return Some(if ((l.v44 != 0_i64) && (_InterlockedDecrement64(&[l.v44]) == 0_i64)) { 1782 } else { 1783 });
        }
        1782 => {
            let _ = sub_2f1ad0(&[((l.v7 as i64).wrapping_add(89328_i64))]);
            return Some(1783);
        }
        1783 => {
            let _ = (((l.v7 as i64).wrapping_add(89328_i64)), 0_i64);
            let _ = sub_b53f00(&[]);
            return Some(if (0_i64 >= 3_i64) { 1784 } else { 1789 });
        }
        1784 => {
            let _ = ((l.src.wrapping_add(48_i64)), 3_i64);
            let _ = ((l.src.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(64_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(88_i64)), 73_i64);
            let _ = (l.src, 0_i64);
            let _ = ((l.src.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(16_i64)), 14_i64);
            let _ = ((l.src.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(32_i64)), 33683462_i64);
            let _ = ((l.src.wrapping_add(40_i64)), 27_i64);
            let _ = ((l.src.wrapping_add(72_i64)), 8727373545473_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1785 } else { 1786 });
        }
        1785 => {
            let _ = (0_i64, 0_i64);
            return Some(1786);
        }
        1786 => {
            l.v46 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1787 } else { 1788 });
        }
        1787 => {
            l.v46 = 0_i64;
            return Some(1788);
        }
        1788 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v46, l.src]); 0_i64 });
            return Some(1789);
        }
        1789 => {
            return None;
        }
        1790 => {
            return Some(1791);
        }
        1791 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2b43c0 | size=34561B | source=crates/kr-app/src/native.rs:836
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2b43c0(mut a1: u64, mut a2: i64, mut a3: i64) {
    let mut l = Locals2B43C0 {
        a1,
        a2,
        a3,
        i: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        k: 0_i64,
        m: 0_i64,
        n: 0_i64,
        p_dest: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_i16,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i128,
        v104: 0_i64,
        v105: 0_i32,
        v106: 0_i64,
        v108: 0_i128,
        v11: 0_i16,
        v110: 0_i32,
        v111: 0_i128,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i128,
        v126: 0_i64,
        v127: 0_i128,
        v128: 0_i16,
        v129: 0_i64,
        v130: 0_i32,
        v131: 0_i16,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i8,
        v139: 0_u64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_u64,
        v142: 0_u64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_u64,
        v146: 0_i64,
        v147: 0_u64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_u64,
        v152: 0_i64,
        v153: 0_i16,
        v154: 0_i16,
        v155: 0_i8,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_u64,
        v159: 0_u64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_u64,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_u64,
        v169: 0_u64,
        v17: 0_u32,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i128,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_u16,
        v180: 0_i64,
        v181: 0_i128,
        v183: 0_u32,
        v184: 0_i32,
        v185: 0_i64,
        v186: 0_i32,
        v187: 0_i64,
        v188: 0_i32,
        v189: 0_i8,
        v19: 0_u32,
        v190: 0_i8,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i128,
        v197: 0_u32,
        v198: 0_i32,
        v199: 0_u64,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_u64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_u64,
        v206: 0_i64,
        v207: 0_u64,
        v208: 0_i8,
        v209: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_u64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_u64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_u64,
        v219: 0_i64,
        v22: 0_i128,
        v220: 0_u64,
        v221: 0_u64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_i8,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0.0_f64,
        v230: 0_i64,
        v231: 0_u64,
        v232: 0_i64,
        v233: 0_u64,
        v234: 0_u64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i128,
        v243: 0_i64,
        v244: 0_i32,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i128,
        v250: 0_i128,
        v251: 0_u64,
        v252: 0_u64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i32,
        v257: 0_i64,
        v258: 0_i128,
        v259: 0.0_f32,
        v26: 0_i128,
        v260: 0.0_f32,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i16,
        v264: 0_i64,
        v266: 0_i64,
        v267: 0_i128,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_u64,
        v270: 0_i64,
        v271: 0_i128,
        v272: 0.0_f32,
        v273: 0.0_f32,
        v274: 0.0_f32,
        v275: 0_i32,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i32,
        v28: 0.0_f64,
        v280: 0_i64,
        v281: 0_i128,
        v282: 0.0_f32,
        v283: 0.0_f32,
        v284: 0.0_f32,
        v285: 0_i32,
        v286: 0.0_f32,
        v287: 0_i64,
        v288: 0.0_f32,
        v289: 0.0_f32,
        v29: 0.0_f32,
        v290: 0_i64,
        v291: 0_i32,
        v292: 0_i32,
        v293: 0_i64,
        v294: 0.0_f32,
        v295: 0.0_f32,
        v296: 0.0_f32,
        v297: 0.0_f32,
        v298: 0_i64,
        v299: 0_i32,
        v30: 0_u64,
        v300: 0_i64,
        v301: 0.0_f32,
        v302: 0_i32,
        v303: 0_u64,
        v304: 0_i64,
        v305: 0_u64,
        v306: 0_u64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i32,
        v310: 0.0_f32,
        v311: 0_i64,
        v312: 0_i32,
        v313: 0_i64,
        v314: 0_i32,
        v315: 0_i64,
        v316: 0_i32,
        v317: 0_i64,
        v318: 0_i32,
        v319: 0_i64,
        v32: 0_i32,
        v320: 0_i32,
        v321: 0_i64,
        v322: 0_i32,
        v323: 0_i64,
        v324: 0_i32,
        v325: 0_i64,
        v326: 0_i32,
        v327: 0_i64,
        v328: 0_i32,
        v329: 0_i64,
        v330: 0_i64,
        v331: 0_i128,
        v334: 0_i128,
        v337: 0_i32,
        v338: 0_u32,
        v339: 0_u32,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_u64,
        v343: 0_i128,
        v344: 0_i128,
        v345: 0_i8,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v35: 0_i64,
        v350: 0_u64,
        v351: 0_u64,
        v352: 0_u64,
        v353: 0_u64,
        v354: 0_i64,
        v355: 0_u64,
        v356: 0_u32,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i8,
        v362: 0_i64,
        v363: 0_i8,
        v365: 0_i128,
        v367: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i8,
        v372: 0_i32,
        v373: 0_u32,
        v374: 0_i32,
        v375: 0_i64,
        v376: 0_i64,
        v378: 0_i64,
        v379: 0_i128,
        v380: 0_u32,
        v381: 0_u32,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i128,
        v385: 0_i128,
        v386: 0_i64,
        v387: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i128,
        v392: 0_i64,
        v393: 0_i128,
        v394: 0_i64,
        v396: 0_i64,
        v398: 0_i128,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i128,
        v401: 0_i64,
        v403: 0_i64,
        v405: 0_i128,
        v406: 0_i64,
        v407: 0_i128,
        v408: 0_i128,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_u64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0.0_f32,
        v417: 0.0_f32,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v426: 0_i64,
        v427: 0_i128,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i32,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_u32,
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
        v448: 0_i32,
        v449: 0_u64,
        v450: 0_u64,
        v451: 0_u64,
        v452: 0_i64,
        v453: 0_u64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_u64,
        v458: 0_i64,
        v459: 0_u64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_u64,
        v462: 0_i32,
        v463: 0_u64,
        v464: 0_i64,
        v465: 0_u64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_u64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_u64,
        v476: 0_i128,
        v477: 0_i128,
        v478: 0_i128,
        v479: 0_i128,
        v48: 0_u16,
        v480: 0_i8,
        v481: 0_i128,
        v482: 0_i128,
        v483: 0_i128,
        v484: 0_i64,
        v485: 0_u64,
        v486: 0_i64,
        v487: 0_u32,
        v488: 0_i8,
        v489: 0_i8,
        v49: 0_i64,
        v490: 0_i8,
        v491: 0_i32,
        v492: 0_i8,
        v493: 0_u64,
        v494: 0_i64,
        v495: 0_u64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i8,
        v499: 0_i128,
        v50: 0_i64,
        v500: 0_i128,
        v501: 0_i128,
        v502: 0_i128,
        v503: 0_i64,
        v504: 0_i8,
        v505: 0_u64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_u64,
        v51: 0_i64,
        v510: 0_i32,
        v511: 0_i8,
        v512: 0_u32,
        v513: 0_i64,
        v514: 0_u32,
        v515: 0_u32,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i8,
        v519: 0_u32,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i128,
        v524: 0_i128,
        v525: 0_i128,
        v527: 0_i128,
        v528: 0_u32,
        v529: 0_u32,
        v53: 0_i64,
        v530: 0_u32,
        v531: 0_i8,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_u64,
        v537: 0_i64,
        v538: 0_i8,
        v539: 0.0_f32,
        v54: 0_i64,
        v540: 0_i128,
        v541: 0_i8,
        v542: 0_i128,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i8,
        v548: 0.0_f64,
        v549: 0_i32,
        v55: 0_i64,
        v550: 0.0_f64,
        v551: 0.0_f64,
        v552: 0.0_f64,
        v553: 0.0_f64,
        v554: 0_i128,
        v555: 0.0_f64,
        v556: 0.0_f32,
        v557: 0_i8,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i128,
        v563: 0_i128,
        v564: 0_i128,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i8,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0_i64,
        v571: 0_i32,
        v572: 0_u64,
        v573: 0_i64,
        v574: 0_i32,
        v575: 0_i64,
        v576: 0_u32,
        v577: 0_u64,
        v578: 0_i64,
        v579: 0_u64,
        v58: 0_u64,
        v580: 0_u64,
        v581: 0_i32,
        v582: 0_i64,
        v583: 0_i8,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i8,
        v587: 0.0_f64,
        v588: 0.0_f64,
        v589: 0_i32,
        v59: 0_i64,
        v590: 0_i32,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_u32,
        v596: 0_i64,
        v597: 0_u32,
        v598: 0_i64,
        v599: 0_i32,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_u64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0.0_f64,
        v609: 0_i64,
        v61: 0_i64,
        v610: 0_u64,
        v611: 0_i32,
        v612: 0_i128,
        v613: 0_i32,
        v614: 0_i64,
        v615: 0_u32,
        v616: 0_u32,
        v617: 0_i8,
        v618: 0_i32,
        v619: 0_i32,
        v62: 0_u64,
        v620: 0_i8,
        v621: 0_i32,
        v622: 0_u32,
        v623: 0_u32,
        v624: 0_i8,
        v625: 0_i32,
        v626: 0_i8,
        v627: 0_i32,
        v628: 0_i64,
        v629: 0_u32,
        v63: 0_i128,
        v630: 0_i8,
        v631: 0_i32,
        v632: 0_i8,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: false,
        v638: 0_u32,
        v639: false,
        v640: 0_u64,
        v641: 0_u8,
        v642: 0_u64,
        v643: 0_i32,
        v644: 0_u64,
        v645: 0_i32,
        v646: 0_u32,
        v647: 0_u32,
        v648: 0_i128,
        v649: 0_i128,
        v65: 0_i64,
        v650: 0_i128,
        v651: 0_i128,
        v653: 0_u64,
        v654: 0_i128,
        v655: 0_i128,
        v656: 0_i128,
        v657: 0_u64,
        v658: 0_i64,
        v659: 0_u64,
        v66: 0_i32,
        v660: 0_i64,
        v661: 0_u64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_u64,
        v668: 0_u64,
        v669: 0_u64,
        v67: false,
        v670: 0_u64,
        v671: 0_u64,
        v672: 0_u64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i8,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0_i16,
        v688: 0_i8,
        v689: 0_i64,
        v69: 0_i64,
        v690: 0_i8,
        v691: 0_i128,
        v692: 0_i64,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_u64,
        v70: 0_u64,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i128,
        v704: 0_i64,
        v705: 0_i128,
        v707: 0_i64,
        v708: 0_i128,
        v709: 0.0_f64,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_u32,
        v714: 0_i64,
        v715: 0_u64,
        v716: 0_u64,
        v717: 0_i64,
        v719: 0_i64,
        v72: 0_i64,
        v720: 0_u32,
        v721: 0_u32,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_u32,
        v726: false,
        v727: 0_i32,
        v728: 0_i64,
        v73: 0_i32,
        v730: 0_i64,
        v731: 0_i32,
        v732: 0_i64,
        v733: 0_i64,
        v734: 0_i64,
        v735: 0_i64,
        v736: 0_i128,
        v737: 0_i64,
        v738: 0_i64,
        v739: 0_i64,
        v74: 0_i64,
        v740: 0_i64,
        v741: 0_i64,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_u32,
        v745: 0_u64,
        v746: 0_i8,
        v747: 0_i8,
        v748: 0_i64,
        v749: 0_u16,
        v750: 0_u16,
        v751: 0_i32,
        v752: 0_u64,
        v753: 0_i64,
        v754: 0_i32,
        v755: 0_u64,
        v756: 0.0_f64,
        v757: 0.0_f32,
        v758: 0.0_f32,
        v759: 0.0_f32,
        v760: 0.0_f32,
        v761: 0.0_f32,
        v762: 0_i64,
        v763: 0_i64,
        v764: 0_u32,
        v765: 0_u32,
        v766: 0_u32,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_u64,
        v77: 0_u64,
        v770: 0.0_f64,
        v771: 0_u32,
        v772: 0_i64,
        v773: 0.0_f64,
        v774: 0_i64,
        v775: 0_i64,
        v776: 0_i64,
        v777: 0.0_f32,
        v778: 0_i64,
        v779: 0_i64,
        v78: 0_i32,
        v780: 0_i64,
        v781: 0_i64,
        v782: 0_i64,
        v783: 0_i64,
        v784: 0_i64,
        v785: 0_i64,
        v786: 0_u64,
        v787: 0_i64,
        v788: 0_u16,
        v789: 0_i64,
        v79: 0_i64,
        v790: 0_i8,
        v791: 0_i8,
        v792: 0_i8,
        v793: 0_i64,
        v794: 0_i64,
        v795: 0_i64,
        v796: 0_i64,
        v797: 0_u64,
        v798: false,
        v799: 0.0_f64,
        v8: 0_u16,
        v80: 0_i64,
        v800: 0_i64,
        v801: 0_i64,
        v802: 0_i64,
        v803: 0_i64,
        v804: 0_i64,
        v805: 0_i64,
        v806: 0_i64,
        v807: 0_u32,
        v808: 0_i64,
        v809: 0_i64,
        v81: 0_i32,
        v810: 0_u64,
        v811: 0_i8,
        v812: 0_i8,
        v813: 0_i8,
        v814: 0_i64,
        v815: 0.0_f64,
        v816: 0_i32,
        v817: 0_i64,
        v818: 0_i64,
        v819: 0_i64,
        v82: 0_i64,
        v820: 0_i64,
        v821: 0.0_f64,
        v822: 0_i64,
        v823: 0_i64,
        v824: 0_i64,
        v825: 0_i64,
        v826: 0.0_f32,
        v827: 0_i32,
        v828: 0_i64,
        v829: 0_u32,
        v83: 0_i64,
        v830: 0_i64,
        v831: 0_i64,
        v832: 0_i64,
        v833: 0_i64,
        v834: 0_i64,
        v835: 0_i32,
        v836: 0_i64,
        v837: 0_u8,
        v838: 0_i8,
        v839: 0_i8,
        v84: 0_i64,
        v840: 0_i32,
        v841: 0_i32,
        v842: 0_i64,
        v843: 0_i32,
        v844: 0_i32,
        v845: 0_u64,
        v846: 0_i16,
        v847: 0_u16,
        v848: 0.0_f32,
        v849: 0_u16,
        v85: 0_i64,
        v850: 0_u16,
        v851: 0_i32,
        v852: 0_i64,
        v853: 0_i64,
        v854: 0.0_f32,
        v855: 0_u64,
        v856: 0_i64,
        v858: 0_i128,
        v859: 0_i64,
        v86: 0_u64,
        v860: 0_u16,
        v861: 0_i8,
        v862: 0_i64,
        v863: 0_i32,
        v864: 0_i32,
        v865: 0_u32,
        v866: 0_u32,
        v867: 0_i64,
        v868: 0_i128,
        v869: 0_i128,
        v87: 0_i128,
        v870: 0_i64,
        v871: 0_i64,
        v873: 0_i128,
        v875: 0_i128,
        v877: 0_i128,
        v878: 0_i64,
        v879: 0_i64,
        v880: 0_u64,
        v881: 0_i64,
        v882: 0_i64,
        v883: 0_i64,
        v884: 0_i64,
        v885: 0_i64,
        v886: 0_i64,
        v887: 0_i64,
        v888: 0_i64,
        v889: 0_i32,
        v89: 0_u64,
        v890: 0_i64,
        v891: 0_i64,
        v892: 0_i32,
        v893: 0_i128,
        v894: 0_i32,
        v895: 0_i32,
        v896: 0_i64,
        v897: 0_i64,
        v898: 0_i32,
        v899: 0_i32,
        v9: false,
        v90: 0_i64,
        v900: 0_i32,
        v901: 0_i8,
        v902: 0_i8,
        v903: 0_i64,
        v904: 0_i64,
        v905: 0_i64,
        v906: 0_i64,
        v907: 0_i128,
        v908: 0_i64,
        v909: 0_i64,
        v91: 0_i64,
        v910: 0_i64,
        v911: 0_i64,
        v912: 0_i128,
        v913: 0_i128,
        v914: 0_i128,
        v915: 0_i128,
        v916: 0_i128,
        v917: 0_i128,
        v918: 0_i128,
        v919: 0_i64,
        v92: 0_i32,
        v921: 0_i128,
        v922: 0_i128,
        v923: 0_i128,
        v924: 0_i128,
        v925: 0_i64,
        v93: 0_u64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_i128,
        v98: 0_i64,
        v99: 0_i32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2b43c0_part0(&mut l, _pc),
            1 => sub_2b43c0_part1(&mut l, _pc),
            2 => sub_2b43c0_part2(&mut l, _pc),
            3 => sub_2b43c0_part3(&mut l, _pc),
            4 => sub_2b43c0_part4(&mut l, _pc),
            5 => sub_2b43c0_part5(&mut l, _pc),
            6 => sub_2b43c0_part6(&mut l, _pc),
            7 => sub_2b43c0_part7(&mut l, _pc),
            8 => sub_2b43c0_part8(&mut l, _pc),
            9 => sub_2b43c0_part9(&mut l, _pc),
            10 => sub_2b43c0_part10(&mut l, _pc),
            11 => sub_2b43c0_part11(&mut l, _pc),
            12 => sub_2b43c0_part12(&mut l, _pc),
            13 => sub_2b43c0_part13(&mut l, _pc),
            14 => sub_2b43c0_part14(&mut l, _pc),
            15 => sub_2b43c0_part15(&mut l, _pc),
            16 => sub_2b43c0_part16(&mut l, _pc),
            17 => sub_2b43c0_part17(&mut l, _pc),
            18 => sub_2b43c0_part18(&mut l, _pc),
            19 => sub_2b43c0_part19(&mut l, _pc),
            20 => sub_2b43c0_part20(&mut l, _pc),
            21 => sub_2b43c0_part21(&mut l, _pc),
            22 => sub_2b43c0_part22(&mut l, _pc),
            23 => sub_2b43c0_part23(&mut l, _pc),
            24 => sub_2b43c0_part24(&mut l, _pc),
            25 => sub_2b43c0_part25(&mut l, _pc),
            26 => sub_2b43c0_part26(&mut l, _pc),
            27 => sub_2b43c0_part27(&mut l, _pc),
            28 => sub_2b43c0_part28(&mut l, _pc),
            29 => sub_2b43c0_part29(&mut l, _pc),
            30 => sub_2b43c0_part30(&mut l, _pc),
            31 => sub_2b43c0_part31(&mut l, _pc),
            32 => sub_2b43c0_part32(&mut l, _pc),
            33 => sub_2b43c0_part33(&mut l, _pc),
            34 => sub_2b43c0_part34(&mut l, _pc),
            35 => sub_2b43c0_part35(&mut l, _pc),
            36 => sub_2b43c0_part36(&mut l, _pc),
            37 => sub_2b43c0_part37(&mut l, _pc),
            38 => sub_2b43c0_part38(&mut l, _pc),
            39 => sub_2b43c0_part39(&mut l, _pc),
            40 => sub_2b43c0_part40(&mut l, _pc),
            41 => sub_2b43c0_part41(&mut l, _pc),
            42 => sub_2b43c0_part42(&mut l, _pc),
            43 => sub_2b43c0_part43(&mut l, _pc),
            44 => sub_2b43c0_part44(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=1078 | chunks=27
#[allow(dead_code)]
struct Locals2E0440 {
    a1: u64,
    a2: i64,
    n: i64,
    p_dest: i64,
    ptr: i64,
    size: i64,
    src: f32,
    srca: f64,
    srcb: i64,
    srcc: i64,
    srcd: i64,
    srce: f64,
    srcf: i64,
    srcg: f64,
    srch: i64,
    srci: f64,
    v10: u64,
    v100: u64,
    v101: i8,
    v102: i64,
    v103: i64,
    v104: i128,
    v105: i8,
    v106: i64,
    v107: u8,
    v108: u64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: u64,
    v112: u64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: i64,
    v118: i64,
    v119: u8,
    v12: u64,
    v120: f32,
    v121: f32,
    v122: i32,
    v123: f32,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: f64,
    v128: f64,
    v129: i64,
    v13: i8,
    v130: i64,
    v131: i8,
    v132: u32,
    v133: u32,
    v134: f32,
    v135: i64,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: u64,
    v141: i64,
    v142: i64,
    v143: i64,
    v145: i64,
    v146: u128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: u64,
    v150: u64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: u64,
    v157: i64,
    v159: i64,
    v16: u64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i32,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: f64,
    v172: i8,
    v173: f64,
    v174: f64,
    v175: i32,
    v176: i64,
    v177: i32,
    v178: i8,
    v179: i64,
    v18: i32,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i32,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i128,
    v195: u64,
    v196: i64,
    v197: u64,
    v198: i64,
    v199: u64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i32,
    v204: u32,
    v205: i64,
    v206: i128,
    v207: i64,
    v208: u64,
    v209: u64,
    v21: u32,
    v210: i64,
    v211: u64,
    v212: u64,
    v213: i64,
    v214: i64,
    v215: u64,
    v216: f32,
    v217: i128,
    v218: i64,
    v219: i64,
    v22: u32,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: u64,
    v228: u64,
    v229: i32,
    v23: u32,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i8,
    v236: i64,
    v237: i8,
    v238: i8,
    v239: i64,
    v24: f64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v246: i64,
    v248: i64,
    v249: i64,
    v25: u64,
    v250: i64,
    v251: i64,
    v253: i64,
    v254: i64,
    v255: i32,
    v256: u64,
    v257: u64,
    v258: i64,
    v259: i64,
    v26: u64,
    v260: i64,
    v261: f64,
    v262: i64,
    v263: u64,
    v264: u32,
    v265: u32,
    v266: i64,
    v267: u32,
    v268: i64,
    v269: u32,
    v27: u64,
    v270: f64,
    v271: i128,
    v272: i64,
    v273: i32,
    v274: i32,
    v275: i64,
    v276: i32,
    v277: i64,
    v278: i64,
    v279: bool,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: u32,
    v283: u32,
    v284: i64,
    v285: i64,
    v286: i64,
    v288: i64,
    v29: i32,
    v290: i64,
    v291: i64,
    v292: f64,
    v293: f64,
    v294: i128,
    v295: i128,
    v296: f64,
    v297: i128,
    v298: f64,
    v299: f64,
    v3: u64,
    v30: u64,
    v300: f64,
    v301: i64,
    v302: f64,
    v303: i128,
    v304: f64,
    v305: f64,
    v306: f64,
    v307: f64,
    v308: f64,
    v309: u64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: i64,
    v314: i64,
    v315: u64,
    v316: u64,
    v317: i32,
    v318: u64,
    v319: u64,
    v32: i64,
    v320: f64,
    v321: i64,
    v322: i32,
    v323: f32,
    v324: f64,
    v325: u32,
    v326: u32,
    v327: f64,
    v328: i64,
    v329: i64,
    v33: u64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: f64,
    v334: i32,
    v335: i64,
    v336: f64,
    v337: i128,
    v338: f64,
    v339: f64,
    v34: i32,
    v341: i64,
    v342: i128,
    v343: i64,
    v344: i8,
    v345: i64,
    v346: i64,
    v347: i8,
    v348: i64,
    v349: i8,
    v35: u64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: f32,
    v356: i8,
    v357: u64,
    v358: i64,
    v359: f64,
    v36: i64,
    v360: f64,
    v361: i64,
    v362: i64,
    v363: f64,
    v364: f64,
    v365: i32,
    v366: i64,
    v367: f64,
    v37: i64,
    v378: f32,
    v379: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: f64,
    v385: i64,
    v386: i64,
    v389: i64,
    v39: i64,
    v390: i128,
    v392: i64,
    v393: i64,
    v394: f64,
    v396: i64,
    v397: i128,
    v398: i64,
    v399: i64,
    v4: u32,
    v40: i64,
    v400: i128,
    v401: i128,
    v402: i128,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v409: u64,
    v41: i64,
    v410: i64,
    v411: f64,
    v412: i64,
    v413: i32,
    v414: i128,
    v415: i128,
    v416: i64,
    v417: u64,
    v418: i64,
    v419: i64,
    v42: i64,
    v422: i64,
    v423: i128,
    v424: i128,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: u32,
    v431: i64,
    v432: u64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i128,
    v437: i128,
    v438: i64,
    v439: i128,
    v44: u32,
    v440: i128,
    v441: i128,
    v45: u32,
    v46: i128,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i8,
    v51: i8,
    v52: f64,
    v53: i8,
    v55: i64,
    v56: u64,
    v57: i128,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v62: i64,
    v63: i32,
    v64: i64,
    v65: u32,
    v66: u32,
    v67: u64,
    v68: u32,
    v69: u32,
    v7: u32,
    v70: i64,
    v71: u32,
    v72: i64,
    v73: i32,
    v74: i64,
    v75: i64,
    v76: i8,
    v77: i64,
    v78: i8,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i8,
    v82: i8,
    v83: i64,
    v84: i64,
    v85: i8,
    v87: i64,
    v88: i64,
    v89: u64,
    v9: f64,
    v90: i64,
    v91: bool,
    v92: u64,
    v93: i64,
    v94: i64,
    v95: u64,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: i128,
}

// split-helper 1/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part0(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5909e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_735770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7358a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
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
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v391;
            // __m256i v395;
            // __m256i dest;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if (((l.a1 as i64).wrapping_add(89328_i64)) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v3 = ((l.a1 as i64) as u64);
            l.v4 = (((l.a1 as i64).wrapping_add(88520_i64)) as u32);
            return Some(if ((l.v4 as i64) != -1_i64) { 4 } else { 19 });
        }
        4 => {
            l.v5 = ((l.a1 as i64).wrapping_add(88512_i64));
            l.v6 = sub_18308d0(&[1_i64]);
            return Some(if (l.v6 == l.v5) { 5 } else { 10 });
        }
        5 => {
            return Some(if ((l.v7 as i64) >= (l.v4 as i64)) { 6 } else { 9 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = (((l.v3 as i64).wrapping_add(88520_i64)), -1_i64);
            return Some(20);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(14);
        }
        10 => {
            return Some(if (l.v6 >= l.v5) { 11 } else { 13 });
        }
        11 => {
            return Some(7);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if (l.a2 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = ((l.a2.wrapping_add(40_i64)), l.v5);
            let _ = ((l.a2.wrapping_add(48_i64)), (l.v4 as i64));
            return Some(17);
        }
        16 => {
            let _ = ((l.a2.wrapping_add(112_i64)), l.v5);
            let _ = ((l.a2.wrapping_add(120_i64)), (l.v4 as i64));
            return Some(17);
        }
        17 => {
            return None;
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((((l.v3 as i64).wrapping_add(87056_i64)) != -2_i64) && (sub_735770(&[((l.v3 as i64).wrapping_add(87056_i64))]) != 0_i64)) { 21 } else { 28 });
        }
        21 => {
            let _ = sub_5909e0(&[0_i64, 0_i64, 34_i64]);
            return Some(if (((l.v3 as i64).wrapping_add(87056_i64)) != -2_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = sub_7358a0(&[((l.v3 as i64).wrapping_add(87056_i64))]);
            return Some(23);
        }
        23 => {
            return Some(if (l.a2 != 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = ((l.a2.wrapping_add(48_i64)), 1000000000_i64);
            return Some(26);
        }
        25 => {
            let _ = ((l.a2.wrapping_add(120_i64)), 1000000000_i64);
            return Some(26);
        }
        26 => {
            return None;
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v9 = (sub_b68380(&[(l.a1 as i64)]) as f64);
            l.v10 = ((l.v9 as i64) as u64);
            return Some(if ((l.v9 as i64) < ((0.0_f64).to_bits() as i64)) { 29 } else { 30 });
        }
        29 => {
            l.v10 = (0_i64 as u64);
            return Some(30);
        }
        30 => {
            l.v11 = (-1_i64 as u64);
            return Some(if ((l.v9 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 31 } else { 32 });
        }
        31 => {
            l.v11 = ((l.v10 as i64) as u64);
            return Some(32);
        }
        32 => {
            l.v12 = (((l.v11 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v11 as i64) < 0_i64) { 33 } else { 34 });
        }
        33 => {
            l.v12 = (0_i64 as u64);
            return Some(34);
        }
        34 => {
            return Some(if ((0_i64 != 0_i64) && ((l.v12 as i64) > 1999_i64)) { 35 } else { 36 });
        }
        35 => {
            let _ = _InterlockedCompareExchange64(&[0_i64, 0_i64, 0_i64]);
            return Some(36);
        }
        36 => {
            l.v385 = ((l.v3 as i64).wrapping_add(87056_i64));
            l.v398 = l.a2;
            l.v354 = (l.v3 as i64);
            return Some(if (0_i64 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            let _ = (((l.v3 as i64).wrapping_add(89360_i64)), 0_i64);
            return Some(103);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v13 = (5_i64 as i8);
            return Some(if (((l.v3 as i64).wrapping_add(89360_i64)) < 5_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part1(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_279400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ec090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ed310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7352f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v13 = (((l.v3 as i64).wrapping_add(89360_i64)) as i8);
            return Some(41);
        }
        41 => {
            l.v14 = ((2000_i64.wrapping_shl(((l.v13 as i64) as u32))) as u64);
            l.v15 = (0_i64 as u64);
            l.v16 = (((l.v11 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v11 as i64) >= 0_i64) { 42 } else { 43 });
        }
        42 => {
            l.v15 = (((l.v11 as i64).wrapping_sub(0_i64)) as u64);
            return Some(43);
        }
        43 => {
            return Some(if (((l.v15 as i64) >= (l.v14 as i64)) && ((((l.v3 as i64).wrapping_add(86820_i64)) == 0_i64) && (((l.v3 as i64).wrapping_add(86816_i64)) != 0_i64))) { 44 } else { 102 });
        }
        44 => {
            l.v17 = ((l.v3 as i64).wrapping_add(88496_i64));
            l.v18 = ((0_i64.wrapping_add((l.v3 as i64))) as i32);
            let _ = ((l.ptr.wrapping_add(0_i64)), sub_18308d0(&[1_i64]));
            let _ = ((((l.ptr.wrapping_add(1_i64)) as u32) as i64), (l.v19 as i64));
            let _ = ((l.v400 as i64), l.v17);
            let _ = (DWORD2(&[(l.v400 as i64)]), (l.v18 as i64));
            l.v3 = (l.v354 as u64);
            let _ = sub_18307c0(&[0_i64, l.ptr, (l.v400 as i64)]);
            return Some(if (((0_i64.wrapping_add(0_i64)) == 0_i64) && ((0_i64.wrapping_add(1_i64)) != 0_i64)) { 45 } else { 101 });
        }
        45 => {
            l.v20 = (l.v354.wrapping_add(89328_i64));
            return Some(if (l.v20 != 0_i64) { 46 } else { 100 });
        }
        46 => {
            l.v21 = (sub_2ec090(&[(l.v20.wrapping_add(16_i64)), (l.v20.wrapping_add(24_i64))]) as u32);
            l.v23 = ((l.v22 as i64) as u32);
            let _ = ((l.v399.wrapping_add(0_i64)), __PAIR64__(&[(l.v22 as i64), (l.v21 as i64)]));
            return Some(if (((sub_2ed310(&[((l.v354.wrapping_add(89328_i64)).wrapping_add(16_i64)), ((l.v354.wrapping_add(89328_i64)).wrapping_add(24_i64))]) & 1_i64) != 0_i64) || (((l.v21 as i64) == 0_i64) || ((l.v23 as i64) == 0_i64))) { 47 } else { 49 });
        }
        47 => {
            l.v3 = (l.v354 as u64);
            return Some(103);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v24 = (sub_b68380(&[l.v8]) as f64);
            l.v25 = ((l.v24 as i64) as u64);
            return Some(if ((l.v24 as i64) < ((0.0_f64).to_bits() as i64)) { 50 } else { 51 });
        }
        50 => {
            l.v25 = (0_i64 as u64);
            return Some(51);
        }
        51 => {
            l.v26 = (-1_i64 as u64);
            return Some(if ((l.v24 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 52 } else { 53 });
        }
        52 => {
            l.v26 = ((l.v25 as i64) as u64);
            return Some(53);
        }
        53 => {
            l.v27 = (((l.v26 as i64).wrapping_sub(0_i64)) as u64);
            return Some(if ((l.v26 as i64) < 0_i64) { 54 } else { 55 });
        }
        54 => {
            l.v27 = (0_i64 as u64);
            return Some(55);
        }
        55 => {
            return Some(if ((0_i64 != 0_i64) && ((l.v27 as i64) < 5000_i64)) { 56 } else { 57 });
        }
        56 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            return Some(98);
        }
        57 => {
            let _ = (0_i64, ((if ((l.v26 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v26 as i64))));
            l.v59 = _InterlockedExchange64(&[0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v59);
            return Some(if (0_i64 > 1_i64) { 58 } else { 97 });
        }
        58 => {
            let _ = ((l.v400 as i64), (l.v16 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v400 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v399);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), (l.v399.wrapping_add(4_i64)));
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v59 != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, 0_i64]);
            return Some(61);
        }
        60 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.size.wrapping_add(0_i64)), 0_i64);
            return Some(61);
        }
        61 => {
            let _ = ((l.v400 as i64), 0_i64);
            let _ = (((l.v400 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v401 as i64), l.ptr);
            let _ = (((l.v401 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 2_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 10_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), (l.v400 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 10_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33670135_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 23_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 352187318273_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = (0_i64, 0_i64);
            return Some(63);
        }
        63 => {
            l.v290 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 64 } else { 65 });
        }
        64 => {
            l.v290 = 0_i64;
            return Some(65);
        }
        65 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v290, 0_i64]); 0_i64 });
            l.v3 = (l.v354 as u64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(67);
        }
        67 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = (0_i64, ((if ((l.v11 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v11 as i64))));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v3 as i64).wrapping_add(89360_i64))]); 0_i64 });
            l.v60 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (l.v60 != 0_i64) { 71 } else { 95 });
        }
        71 => {
            return Some(if (_InterlockedIncrement64(&[l.v60]) <= 0_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(1076);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if (l.v385 == -2_i64) { 75 } else { 78 });
        }
        75 => {
            return Some(if (_InterlockedDecrement64(&[l.v60]) == 0_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = sub_2f1ad0(&[l.v60]);
            return Some(77);
        }
        77 => {
            return Some(94);
        }
        78 => {
            let _ = sub_279400(&[l.v438, ((l.v3 as i64).wrapping_add(87752_i64))]);
            return Some(if (l.v438 != 0_i64) { 79 } else { 86 });
        }
        79 => {
            let _ = sub_7352f0(&[l.v385, l.v438]);
            return Some(if (0_i64 >= 3_i64) { 80 } else { 85 });
        }
        _ => None,
    }
}

// split-helper 3/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part2(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1aaf20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2b1af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ca8e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cb4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.n.wrapping_add(2_i64)), 3_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), 45_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 5312874545153_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = (0_i64, 0_i64);
            return Some(82);
        }
        82 => {
            l.v62 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 83 } else { 84 });
        }
        83 => {
            l.v62 = 0_i64;
            return Some(84);
        }
        84 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v62, 0_i64]); 0_i64 });
            return Some(85);
        }
        85 => {
            return Some(93);
        }
        86 => {
            l.v402 = ((l.v441 as i64) as i128);
            l.v401 = ((l.v440 as i64) as i128);
            l.v400 = ((l.v439 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 87 } else { 92 });
        }
        87 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v400 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 1_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 5321464479745_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = (0_i64, 0_i64);
            return Some(89);
        }
        89 => {
            l.v288 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 90 } else { 91 });
        }
        90 => {
            l.v288 = 0_i64;
            return Some(91);
        }
        91 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v288, 0_i64]); 0_i64 });
            return Some(92);
        }
        92 => {
            let _ = sub_2b1af0(&[(l.v400 as i64)]);
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(103);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v3 = (l.v354 as u64);
            return Some(70);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if (0_i64 == 0_i64) { 104 } else { 998 });
        }
        104 => {
            return Some(if (((l.v3 as i64).wrapping_add(86825_i64)) != 0_i64) { 105 } else { 108 });
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v40 = 6_i64;
            l.v41 = 3_i64;
            return Some(270);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if (l.v385 == -2_i64) { 109 } else { 111 });
        }
        109 => {
            l.v40 = 3_i64;
            let _ = (l.v41, ((0.0_f64).to_bits() as i64));
            return Some(270);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(if (0_i64 != 0_i64) { 112 } else { 114 });
        }
        112 => {
            let _ = (((l.v46 as i64).wrapping_add(0_i64)), (sub_b68380(&[l.v8]).wrapping_add(((250.0_f64).to_bits() as i64))));
            l.v414 = ((l.v46 as i64) as i128);
            l.v40 = 4_i64;
            l.v41 = 1_i64;
            return Some(270);
        }
        113 => {
            return Some(114);
        }
        114 => {
            let _ = sub_2cb4a0(&[(l.v3 as i64)]);
            let _ = sub_2ca8e0(&[(l.v3 as i64), 0_i64]);
            let _ = ((l.v397 as i64), ((l.v3 as i64).wrapping_add(85296_i64)));
            l.v50 = (((l.v3 as i64).wrapping_add(85324_i64)) as i8);
            return Some(if (0_i64 == 2_i64) { 115 } else { 119 });
        }
        115 => {
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(121);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(996);
        }
        119 => {
            let _ = sub_1aaf20(&[]);
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 120 } else { 995 });
        }
        _ => None,
    }
}

// split-helper 4/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part3(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1aaf70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(if (0_i64 == 2_i64) { 122 } else { 126 });
        }
        122 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(128);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(134);
        }
        126 => {
            let _ = sub_1aaf70(&[]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 127 } else { 133 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(136);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(990);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 135 } else { 989 });
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v51 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 137 } else { 987 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if ((0_i64 == 1_i64) && (0_i64 > 0_i64)) { 139 } else { 146 });
        }
        139 => {
            l.v52 = ((_mm_cmpunord_sd(&[0_i64, 0_i64]).wrapping_add(0_i64)) as f64);
            let _ = (0_i64, (((!(l.v52 as i64)) & fmin(&[(0_i64.wrapping_add(0_i64)), 0_i64])) | ((l.v52 as i64) & (0_i64.wrapping_add(0_i64)))));
            // ++qword_3283DF8;
            l.v53 = (1_i64 as i8);
            return Some(if ((0_i64 >= 0_i64) && (0_i64 >= 3_i64)) { 140 } else { 145 });
        }
        140 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.size.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.size.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 3_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 29_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 29_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33693927_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 30_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 163208757249_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = (0_i64, 0_i64);
            return Some(142);
        }
        142 => {
            l.v55 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 143 } else { 144 });
        }
        143 => {
            l.v55 = 0_i64;
            return Some(144);
        }
        144 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v55, 0_i64]); 0_i64 });
            return Some(145);
        }
        145 => {
            return Some(147);
        }
        146 => {
            l.v53 = (0_i64 as i8);
            return Some(147);
        }
        147 => {
            return Some(if (((l.v51 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v49]) == 0_i64))) { 148 } else { 149 });
        }
        148 => {
            let _ = (0_i64, 1_i64);
            return Some(149);
        }
        149 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 150 } else { 154 });
        }
        150 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            let _ = ((l.v57 as i64), sub_b68380(&[l.v345]));
            return Some(if ((l.v53 as i64) != 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(156);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(159);
        }
        154 => {
            let _ = ((l.v57 as i64), sub_b68380(&[l.v49]));
            return Some(if ((l.v53 as i64) != 0_i64) { 155 } else { 158 });
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v58 = l.v354;
            l.v397 = ((l.v57 as i64) as i128);
            let _ = ((l.v354.wrapping_add(86984_i64)), (l.v57 as i64));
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

// split-helper 5/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part4(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1a6a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.v397 as i64) <= ((0.0_f64).to_bits() as i64)) { 161 } else { 162 });
        }
        161 => {
            l.v397 = ((l.v57 as i64) as i128);
            l.v58 = l.v354;
            return Some(169);
        }
        162 => {
            l.v292 = ((l.v354.wrapping_add(86984_i64)) as f64);
            l.v293 = ((l.v354.wrapping_add(87024_i64)) as f64);
            let _ = (((l.v294 as i64).wrapping_add(1_i64)), ((l.v57 as i64).wrapping_add(1_i64)));
            l.v295 = (0_i64 as i128);
            l.v296 = (({ let _d = (l.v397 as i64); if _d == 0 { 0_i64 } else { ((1000.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            return Some(if (((l.v57 as i64).wrapping_sub((l.v292 as i64))) < (({ let _d = (l.v397 as i64); if _d == 0 { 0_i64 } else { ((1000.0_f64).to_bits() as i64).wrapping_div(_d) } }).wrapping_sub((l.v293 as i64)))) { 163 } else { 165 });
        }
        163 => {
            let _ = (((l.v297 as i64).wrapping_add(0_i64)), (l.v354.wrapping_add(85296_i64)));
            let _ = (((l.v295 as i64).wrapping_add(0_i64)), (({ let _d = ((l.v297 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((1000.0_f64).to_bits() as i64).wrapping_div(_d) } }).wrapping_add(((l.v292 as i64).wrapping_sub((l.v293 as i64))))));
            l.v414 = (_mm_and_pd(&[_mm_cmplt_sd(&[0_i64, (l.v297 as i64)]), (l.v295 as i64)]) as i128);
            l.v40 = 4_i64;
            l.v3 = (l.v354 as u64);
            l.v41 = 1_i64;
            return Some(270);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if ((l.v354.wrapping_add(87033_i64)) != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = (((l.v294 as i64).wrapping_add(0_i64)), ((l.v57 as i64).wrapping_sub((l.v292 as i64))));
            l.v298 = ((_mm_cmplt_sd(&[(l.v294 as i64), ((l.v296 as i64).wrapping_add((l.v296 as i64)))]).wrapping_add(0_i64)) as f64);
            let _ = (((l.v294 as i64).wrapping_add(0_i64)), (((!(l.v298 as i64)) & (l.v57 as i64)) | (((l.v292 as i64).wrapping_add((l.v296 as i64))) & (l.v298 as i64))));
            return Some(168);
        }
        167 => {
            let _ = (((l.v294 as i64).wrapping_add(0_i64)), (l.v57 as i64));
            return Some(168);
        }
        168 => {
            l.v397 = ((l.v57 as i64) as i128);
            l.v58 = l.v354;
            let _ = ((l.v354.wrapping_add(86984_i64)), ((l.v294 as i64).wrapping_add(0_i64)));
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v299 = (sub_b68290(&[]) as f64);
            l.v300 = ((l.v299 as i64) as f64);
            l.v367 = ((l.v299 as i64) as f64);
            return Some(if ((l.v58.wrapping_add(86936_i64)) == 1_i64) { 171 } else { 174 });
        }
        171 => {
            l.v301 = ((l.v58.wrapping_add(86928_i64)).wrapping_add(1_i64));
            let _ = ((l.v58.wrapping_add(86928_i64)), l.v301);
            l.v302 = (((l.v299 as i64).wrapping_sub((0_i64.wrapping_add(l.v58)))) as f64);
            return Some(if ((l.v302 as i64) >= ((15000.0_f64).to_bits() as i64)) { 172 } else { 173 });
        }
        172 => {
            l.v303 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v301, 0_i64]), 0_i64]) as i128);
            l.v304 = (sub_1fa1e30(&[({ let _d = ({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v302 as i64).wrapping_div(_d) } }); if _d == 0 { 0_i64 } else { ((_mm_unpackhi_pd(&[(l.v303 as i64), (l.v303 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v303 as i64).wrapping_add(0_i64)))).wrapping_div(_d) } })]) as f64);
            l.v300 = ((l.v367 as i64) as f64);
            let _ = ((0_i64.wrapping_add(l.v58)), (l.v367 as i64));
            let _ = ((l.v58.wrapping_add(86928_i64)), 0_i64);
            let _ = ((l.v58.wrapping_add(86912_i64)), 1_i64);
            let _ = ((l.v58.wrapping_add(86916_i64)), fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v304 as i64)])]));
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v305 = ((l.v397 as i64) as f64);
            return Some(if ((0_i64.wrapping_add(l.v58)) == 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v58.wrapping_add(86960_i64))]); 0_i64 });
            return Some(176);
        }
        176 => {
            l.v306 = (((0.0_f64).to_bits() as i64) as f64);
            l.v307 = (fmax(&[((l.v305 as i64).wrapping_sub((0_i64.wrapping_add(l.v58)))), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v308 = ((0_i64.wrapping_add(l.v58)) as f64);
            let _ = ((0_i64.wrapping_add(l.v58)), (l.v305 as i64));
            let _ = ((l.v58.wrapping_add(86976_i64)), (l.v300 as i64));
            l.srcg = ((l.v307 as i64) as f64);
            return Some(if ((l.v50 as i64) != 0_i64) { 177 } else { 199 });
        }
        177 => {
            l.v309 = ((l.v58.wrapping_add(86864_i64)) as u64);
            l.v310 = (l.v58.wrapping_add(86888_i64));
            return Some(if (l.v310 != 0_i64) { 178 } else { 190 });
        }
        178 => {
            l.v311 = (0_i64.wrapping_add(l.v58));
            l.v312 = ((l.v58.wrapping_add(86880_i64)) as u64);
            l.v313 = 0_i64;
            return Some(179);
        }
        179 => {
            return Some(if true { 180 } else { 189 });
        }
        180 => {
            l.v314 = (if ((l.v312 as i64) < (l.v309 as i64)) { 0_i64 } else { (l.v309 as i64) });
            return Some(if (((l.v300 as i64).wrapping_add(((-1000.0_f64).to_bits() as i64))) < (l.v311.wrapping_add((8_i64.wrapping_mul(((l.v312 as i64).wrapping_sub(l.v314))))))) { 181 } else { 183 });
        }
        181 => {
            return Some(189);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v315 = (((l.v312 as i64).wrapping_add(1_i64)) as u64);
            l.v316 = (0_i64 as u64);
            return Some(if ((l.v315 as i64) >= (l.v309 as i64)) { 184 } else { 185 });
        }
        184 => {
            l.v316 = ((l.v309 as i64) as u64);
            return Some(185);
        }
        185 => {
            l.v312 = (((l.v315 as i64).wrapping_sub((l.v316 as i64))) as u64);
            let _ = ((l.v354.wrapping_add(86880_i64)), (l.v312 as i64));
            let _ = ((l.v354.wrapping_add(86888_i64)), ((l.v310.wrapping_neg()).wrapping_neg()));
            return Some(if (l.v310 == 0_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(192);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(179);
        }
        189 => {
            l.v313 = l.v310;
            return Some(191);
        }
        190 => {
            l.v313 = 0_i64;
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(if (l.v313 == (l.v309 as i64)) { 193 } else { 194 });
        }
        193 => {
            l.v394 = ((l.v308 as i64) as f64);
            let _ = sub_1a6a20(&[(l.v354.wrapping_add(86864_i64))]);
            l.v308 = ((l.v394 as i64) as f64);
            l.v306 = (((0.0_f64).to_bits() as i64) as f64);
            l.v305 = ((l.v397 as i64) as f64);
            l.v307 = ((l.srcg as i64) as f64);
            l.v300 = ((l.v367 as i64) as f64);
            l.v309 = ((l.v354.wrapping_add(86864_i64)) as u64);
            l.v313 = (l.v354.wrapping_add(86888_i64));
            return Some(194);
        }
        194 => {
            l.v317 = ((l.v313.wrapping_add(1_i64)) as i32);
            l.v58 = l.v354;
            let _ = ((l.v354.wrapping_add(86888_i64)), (l.v313.wrapping_add(1_i64)));
            l.v318 = (((l.v354.wrapping_add(86880_i64)).wrapping_add(l.v313)) as u64);
            l.v319 = (0_i64 as u64);
            return Some(if ((l.v318 as i64) >= (l.v309 as i64)) { 195 } else { 196 });
        }
        195 => {
            l.v319 = ((l.v309 as i64) as u64);
            return Some(196);
        }
        196 => {
            let _ = (((0_i64.wrapping_add(l.v354)).wrapping_add((8_i64.wrapping_mul(((l.v318 as i64).wrapping_sub((l.v319 as i64))))))), (l.v300 as i64));
            let _ = ((l.v354.wrapping_add(86904_i64)), (l.v317 as i64));
            return Some(if (((l.v317 as i64) != 0_i64) && (((l.v300 as i64).wrapping_sub((0_i64.wrapping_add(l.v354)))) >= ((100.0_f64).to_bits() as i64))) { 197 } else { 198 });
        }
        197 => {
            let _ = ((0_i64.wrapping_add(l.v354)), (l.v300 as i64));
            let _ = ((l.v354.wrapping_add(86908_i64)), (l.v317 as i64));
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v320 = (fmin(&[(l.v308 as i64), (l.v307 as i64)]) as f64);
            l.v321 = ((l.v58.wrapping_add(87008_i64)).wrapping_add(1_i64));
            let _ = ((l.v58.wrapping_add(87008_i64)), l.v321);
            l.v322 = (0_i64 as i32);
            l.v323 = (((1.0_f64).to_bits() as i64) as f32);
            return Some(if (((l.v58.wrapping_add(86832_i64)) != 0_i64) && (({ l.v306 = ((l.v58.wrapping_add(86840_i64)) as f64); (l.v306 as i64) }) > ((0.0_f64).to_bits() as i64))) { 200 } else { 207 });
        }
        _ => None,
    }
}

// split-helper 6/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part5(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1841720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a6d6d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ab01d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_287520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_28a9a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ca8e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cb4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d1b50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5909e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_735b60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_736ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_736d70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75f2f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c9d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8d8540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b692e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b69900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b6ad00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b6adf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v324 = (((0_i64.wrapping_add(l.v58)).wrapping_add((l.v320 as i64))) as f64);
            let _ = ((0_i64.wrapping_add(l.v58)), (l.v324 as i64));
            l.v325 = ((l.v58.wrapping_add(86856_i64)) as u32);
            l.v326 = (0_i64 as u32);
            return Some(if (((l.v324 as i64) >= (l.v306 as i64)) && ((l.v325 as i64) != 0_i64)) { 201 } else { 204 });
        }
        201 => {
            l.v326 = (0_i64 as u32);
            return Some(202);
        }
        202 => {
            l.v324 = (((l.v324 as i64).wrapping_sub((l.v306 as i64))) as f64);
            l.v326 = (l.v326 as i64).wrapping_add(1_i64) as u32;
            return Some(if (((l.v324 as i64) >= (l.v306 as i64)) && ((l.v326 as i64) < (l.v325 as i64))) { 202 } else { 203 });
        }
        203 => {
            let _ = ((0_i64.wrapping_add(l.v354)), (l.v324 as i64));
            return Some(204);
        }
        204 => {
            return Some(if (((l.v326 as i64) == (l.v325 as i64)) && ((l.v324 as i64) >= (l.v306 as i64))) { 205 } else { 206 });
        }
        205 => {
            l.v411 = ((l.v306 as i64) as f64);
            l.v394 = ((l.v320 as i64) as f64);
            l.v324 = (sub_1fa2670(&[(l.v324 as i64), (l.v306 as i64)]) as f64);
            l.v320 = ((l.v394 as i64) as f64);
            l.v306 = ((l.v411 as i64) as f64);
            l.v305 = ((l.v397 as i64) as f64);
            l.v307 = ((l.srcg as i64) as f64);
            l.v300 = ((l.v367 as i64) as f64);
            let _ = ((0_i64.wrapping_add(l.v354)), (l.v324 as i64));
            return Some(206);
        }
        206 => {
            l.v323 = (({ let _d = (l.v306 as i64); if _d == 0 { 0_i64 } else { (l.v324 as i64).wrapping_div(_d) } }) as f32);
            return Some(208);
        }
        207 => {
            l.v326 = (0_i64 as u32);
            return Some(208);
        }
        208 => {
            l.v91 = ((if ((l.v50 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v3 = (l.v354 as u64);
            return Some(if (!((l.v91 as i64) != 0_i64)) { 209 } else { 210 });
        }
        209 => {
            l.v322 = ((l.v354.wrapping_add(86908_i64)) as i32);
            return Some(210);
        }
        210 => {
            let _ = ((l.v400 as i64), (l.v300 as i64));
            let _ = (((l.v400 as i64).wrapping_add(1_i64)), (l.v305 as i64));
            let _ = ((l.v401 as i64), (l.v320 as i64));
            let _ = (((l.v401 as i64).wrapping_add(1_i64)), (l.v320 as i64));
            let _ = ((l.v402 as i64), (l.v307 as i64));
            let _ = (((l.v402 as i64).wrapping_add(1_i64)), l.v321);
            l.v403 = (l.v306 as i64);
            l.v404 = __PAIR64__(&[(((l.v323 as i64) as u32) as i64), (l.v326 as i64)]);
            l.v405 = (((((l.v405 as i64) >> 32) << 32) | (((l.v322 as i64) as u32) as i64)));
            return Some(if ((__readfsbyte(&[4294965224_i64]) == 1_i64) && (__readfsbyte(&[4294965225_i64]) == 0_i64)) { 211 } else { 212 });
        }
        211 => {
            let _ = __writefsbyte(&[4294965225_i64, 0_i64]);
            return Some(212);
        }
        212 => {
            let _ = ((l.v354.wrapping_add(86688_i64)), (l.v300 as i64));
            let _ = ((l.v354.wrapping_add(86696_i64)), (l.v305 as i64));
            let _ = ((0_i64.wrapping_add(l.v354)), (l.v320 as i64));
            let _ = ((l.v354.wrapping_add(86712_i64)), (l.v320 as i64));
            let _ = ((l.v354.wrapping_add(86720_i64)), (l.v307 as i64));
            let _ = ((0_i64.wrapping_add(l.v354)), l.v321);
            let _ = ((l.v354.wrapping_add(86736_i64)), (l.v306 as i64));
            let _ = ((l.v354.wrapping_add(86744_i64)), (l.v326 as i64));
            let _ = ((l.v354.wrapping_add(86748_i64)), (l.v323 as i64));
            let _ = ((0_i64.wrapping_add(l.v354)), (l.v322 as i64));
            l.v327 = (sub_735b60(&[(0_i64.wrapping_add(l.v354)), (l.v305 as i64)]) as f64);
            let _ = sub_2d1b50(&[(l.v327 as i64)]);
            return Some(if ((l.v354.wrapping_add(87056_i64)) == -2_i64) { 213 } else { 214 });
        }
        213 => {
            let _ = sub_172730(&[0_i64, 3_i64, 0_i64, l.v328, l.v329, l.v330]);
            return Some(214);
        }
        214 => {
            let _ = sub_b6adf0(&[]);
            let _ = ((l.v397 as i64), sub_b68380(&[l.v331]));
            let _ = sub_7c9d10(&[l.v354, (l.v354.wrapping_add(85280_i64)), (l.v354.wrapping_add(87768_i64)), (l.v400 as i64)]);
            l.v333 = (sub_b68380(&[l.v332]) as f64);
            l.v394 = (((l.v333 as i64).wrapping_sub((l.v397 as i64))) as f64);
            let _ = (l.v419, ((l.v333 as i64).wrapping_sub((l.v397 as i64))));
            l.v334 = ((l.v354.wrapping_add(86916_i64)) as i32);
            l.v91 = ((if ((l.v354.wrapping_add(86912_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v354.wrapping_add(86912_i64)), 0_i64);
            return Some(if (!((l.v91 as i64) != 0_i64)) { 215 } else { 216 });
        }
        215 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v334 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775798_i64);
            let _ = sub_8d8540(&[l.v354, (0_i64.wrapping_add(l.v354)), (l.v354.wrapping_add(85656_i64)), 0_i64]);
            return Some(216);
        }
        216 => {
            let _ = sub_2cb4a0(&[l.v354]);
            let _ = sub_2ca8e0(&[l.v354, 0_i64]);
            return Some(if (((l.v354.wrapping_add(86820_i64)) != 0_i64) || ((l.v354.wrapping_add(86816_i64)) == 0_i64)) { 217 } else { 220 });
        }
        217 => {
            let _ = sub_5909e0(&[0_i64, 0_i64, 46_i64]);
            let _ = sub_736d70(&[(0_i64.wrapping_add(l.v354))]);
            return Some(if (l.v385 != -2_i64) { 218 } else { 219 });
        }
        218 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (l.size, 0_i64);
            let _ = ((l.v389.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v389.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = sub_1ab01d0(&[((l.v354.wrapping_add(87776_i64)).wrapping_add(16_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = (l.n, l.v389);
            let _ = ((0_i64.wrapping_add(2_i64)), l.size);
            let _ = (0_i64, l.ptr);
            let _ = sub_1a6d6d0(&[0_i64, (l.v354.wrapping_add(87776_i64))]);
            return Some(219);
        }
        219 => {
            return Some(223);
        }
        220 => {
            return Some(if ((sub_2cd850(&[l.v354]) != 0_i64) && (sub_75f2f0(&[]) != 0_i64)) { 221 } else { 222 });
        }
        221 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(if (sub_b6ad00(&[]) != 0_i64) { 224 } else { 233 });
        }
        224 => {
            l.v336 = (sub_b68380(&[l.v335]) as f64);
            let _ = ((l.v337 as i64), ((l.v336 as i64).wrapping_sub((l.v397 as i64))));
            let _ = (l.v386, (l.v337 as i64));
            let _ = ((l.v415 as i64), (l.v337 as i64));
            let _ = sub_b692e0(&[l.v399]);
            let _ = sub_b69900(&[0_i64, 7_i64, l.v386]);
            let _ = sub_b69900(&[0_i64, 9_i64, (l.v394 as i64)]);
            let _ = sub_b69900(&[0_i64, 9_i64, (l.v354.wrapping_add(86808_i64))]);
            let _ = sub_b69900(&[0_i64, 9_i64, (0_i64.wrapping_add(l.v354))]);
            l.v338 = ((_mm_cmpunord_sd(&[l.v386, l.v386]).wrapping_add(0_i64)) as f64);
            return Some(if ((((l.v338 as i64) & (l.srcg as i64)) | ((!(l.v338 as i64)) & fmax(&[(l.srcg as i64), l.v386]))) >= sub_b68d20(&[])) { 225 } else { 230 });
        }
        225 => {
            let _ = sub_2f2ea0(&[0_i64, (l.v399.wrapping_add(1_i64)), ((l.v399.wrapping_add(1_i64)).wrapping_add((32_i64.wrapping_mul((l.v399.wrapping_add(2_i64))))))]);
            return Some(if (0_i64 > 2_i64) { 226 } else { 229 });
        }
        226 => {
            let _ = sub_287520(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v402 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v415 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), l.v419);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), (l.v354.wrapping_add(86808_i64)));
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), (0_i64.wrapping_add(l.v354)));
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = ((l.size.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.size.wrapping_add(1_i64)), 14_i64);
            let _ = ((l.v389.wrapping_add(0_i64)), 0_i64);
            let _ = sub_600450(&[0_i64, 0_i64, 3_i64, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 227 } else { 228 });
        }
        227 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            let _ = sub_28a9a0(&[0_i64]);
            return Some(230);
        }
        230 => {
            return Some(if ((l.v399.wrapping_add(0_i64)) != 0_i64) { 231 } else { 232 });
        }
        231 => {
            let _ = free(&[(l.v399.wrapping_add(1_i64))]);
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v339 = (sub_b68380(&[l.v335]) as f64);
            let _ = sub_736ba0(&[0_i64, (0_i64.wrapping_add(l.v354)), (l.v339 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 234 } else { 243 });
        }
        234 => {
            let _ = ((l.size.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.ptr, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1841720(&[0_i64, 0_i64]);
            return Some(if (0_i64 >= 3_i64) { 235 } else { 240 });
        }
        235 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 3_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33615744_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 730144440321_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 236 } else { 237 });
        }
        236 => {
            let _ = (0_i64, 0_i64);
            return Some(237);
        }
        237 => {
            l.v341 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 238 } else { 239 });
        }
        238 => {
            l.v341 = 0_i64;
            return Some(239);
        }
        239 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v341, 0_i64]); 0_i64 });
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part6(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18a9c6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a8c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2de430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ebd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ec090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2eeec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 241 } else { 242 });
        }
        241 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(if ((l.v354.wrapping_add(87032_i64)) != 0_i64) { 244 } else { 247 });
        }
        244 => {
            return Some(if (((l.v354.wrapping_add(86822_i64)) & (l.v354.wrapping_add(85326_i64))) != 0_i64) { 245 } else { 246 });
        }
        245 => {
            let _ = ((l.v354.wrapping_add(87032_i64)), 0_i64);
            return Some(246);
        }
        246 => {
            l.v40 = 0_i64;
            return Some(248);
        }
        247 => {
            let _ = ((l.v354.wrapping_add(87032_i64)), 1_i64);
            l.v342 = ((l.v354.wrapping_add(87000_i64)) as i128);
            let _ = (((l.v342 as i64).wrapping_add(0_i64)), fmax(&[((((l.v342 as i64).wrapping_add(0_i64)).wrapping_sub((l.v367 as i64))).wrapping_add(((16.0_f64).to_bits() as i64))), ((0.0_f64).to_bits() as i64)]));
            l.v414 = ((l.v342 as i64) as i128);
            let _ = ((l.v354.wrapping_add(87000_i64)), ((l.v367 as i64).wrapping_add(((l.v342 as i64).wrapping_add(0_i64)))));
            l.v40 = 2_i64;
            return Some(248);
        }
        248 => {
            let _ = __writefsbyte(&[4294965225_i64, 0_i64]);
            return Some(if ((l.v354.wrapping_add(86825_i64)) != 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(106);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(if ((l.v354.wrapping_add(89312_i64)) != -1_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(0_i64.wrapping_add(l.v354))]); 0_i64 });
            return Some(253);
        }
        253 => {
            l.v41 = 2_i64;
            return Some(if ((l.v354.wrapping_add(88664_i64)) == -1_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(270);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v42 = (l.v354.wrapping_add(89328_i64));
            return Some(if (l.v42 == 0_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(270);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v43 = (sub_2ec090(&[(l.v42.wrapping_add(16_i64)), (l.v42.wrapping_add(24_i64))]) as u32);
            l.v45 = ((l.v44 as i64) as u32);
            let _ = sub_2eeec0(&[0_i64, ((l.v354.wrapping_add(89328_i64)).wrapping_add(16_i64)), ((l.v354.wrapping_add(89328_i64)).wrapping_add(24_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 260 } else { 263 });
        }
        260 => {
            l.v3 = (l.v354 as u64);
            return Some(261);
        }
        261 => {
            let _ = sub_2de430(&[(l.v3 as i64)]);
            return Some(270);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v48 = l.v422;
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 264 } else { 981 });
        }
        264 => {
            l.v56 = ((l.n.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v43 as i64) >= sub_2ebd50(&[(l.n.wrapping_add(2_i64)), l.v422])) { 265 } else { 980 });
        }
        265 => {
            let _ = sub_2ebd50(&[(l.v56 as i64), l.v48]);
            l.v48 = (((((l.v48 as i64) >> 32) << 32) | (((l.v63 as i64) as u32) as i64)));
            return Some(266);
        }
        266 => {
            l.v3 = (l.v354 as u64);
            let _ = sub_2a8c10(&[0_i64]);
            l.v41 = 2_i64;
            return Some(if ((l.v45 as i64) >= l.v48) { 267 } else { 269 });
        }
        267 => {
            return Some(261);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v434 = l.v40;
            return Some(if (0_i64 != 0_i64) { 271 } else { 275 });
        }
        271 => {
            let _ = sub_18a9c6(&[]);
            return Some(if (0_i64 == -1_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(337);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(279);
        }
        275 => {
            return Some(if (0_i64 == -1_i64) { 276 } else { 278 });
        }
        276 => {
            return Some(337);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(if (0_i64 != -1_i64) { 280 } else { 336 });
        }
        _ => None,
    }
}

// split-helper 8/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part7(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18309f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c7c230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ec090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ed310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v64 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if ((l.v64 != 0_i64) && (((l.v3 as i64).wrapping_add(87056_i64)) != -2_i64)) { 281 } else { 335 });
        }
        281 => {
            l.v66 = (sub_2ec090(&[(l.v64.wrapping_add(16_i64)), (l.v64.wrapping_add(24_i64))]) as u32);
            l.v67 = ((l.v3 as i64) as u64);
            l.v68 = (((l.v3 as i64).wrapping_add(87228_i64)) as u32);
            l.v69 = ((0_i64.wrapping_add((l.v67 as i64))) as u32);
            let _ = ((l.v399.wrapping_add(0_i64)), __PAIR64__(&[(l.v69 as i64), (l.v68 as i64)]));
            let _ = ((0_i64.wrapping_add(0_i64)), __PAIR64__(&[(l.v65 as i64), (l.v66 as i64)]));
            return Some(if (((0_i64.wrapping_add((l.v67 as i64))) == -1_i64) || (((((l.v66 as i64) ^ (l.v68 as i64)) | ((l.v65 as i64) ^ (l.v69 as i64))) == 0_i64) && ({ let _ = ({ l.v70 = sub_18309f0(&[(l.v354.wrapping_add(88560_i64)), (l.v354.wrapping_add(88568_i64))]); (l.v70 as i64) }); (((1000_i64.wrapping_mul(l.v70)).wrapping_add(({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v71 as i64).wrapping_div(_d) } }))) < 250_i64) }))) { 282 } else { 285 });
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v3 = (l.v354 as u64);
            return Some(337);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v72 = l.v41;
            let _ = ((l.v354.wrapping_add(88560_i64)), sub_18308d0(&[1_i64]));
            let _ = ((l.v354.wrapping_add(88568_i64)), (l.v73 as i64));
            l.v74 = (l.v64.wrapping_add(24_i64));
            l.v75 = (l.v74.wrapping_add(16_i64));
            return Some(if ((l.v64.wrapping_add(16_i64)) == 0_i64) { 286 } else { 294 });
        }
        286 => {
            l.v79 = sub_1c7c230(&[l.v75]);
            l.v78 = ((l.v79.wrapping_add(642_i64)) as i8);
            return Some(if ((((l.v81 as i64) & 1_i64) == 0_i64) && ((2_i64.wrapping_mul(0_i64)) != 0_i64)) { 287 } else { 290 });
        }
        287 => {
            l.v348 = l.v79;
            l.v349 = (sub_220540(&[l.v80]) as i8);
            l.v79 = l.v348;
            return Some(if ((l.v349 as i64) == 0_i64) { 288 } else { 289 });
        }
        288 => {
            let _ = ((l.v348.wrapping_add(4_i64)), 1_i64);
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v41 = l.v72;
            return Some(if (_InterlockedExchange(&[l.v79, 0_i64]) == 2_i64) { 291 } else { 292 });
        }
        291 => {
            let _ = syscall(&[202_i64, l.v79, 129_i64, 1_i64]);
            return Some(292);
        }
        292 => {
            return Some(316);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if (_InterlockedCompareExchange(&[l.v75, 1_i64, 0_i64]) != 0_i64) { 295 } else { 303 });
        }
        295 => {
            let _ = sub_220730(&[l.v75]);
            l.v75 = (l.v74.wrapping_add(16_i64));
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 296 } else { 302 });
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v76 = (0_i64 as i8);
            return Some(if ((l.v74.wrapping_add(20_i64)) == 0_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(309);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(334);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(307);
        }
        303 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 304 } else { 306 });
        }
        304 => {
            return Some(297);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v343 = l.v75;
            l.v344 = (sub_220540(&[l.v75]) as i8);
            l.v75 = l.v343;
            l.v76 = (((l.v344 as i64) ^ 1_i64) as i8);
            return Some(if ((l.v74.wrapping_add(20_i64)) == 0_i64) { 308 } else { 333 });
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v77 = (l.v74.wrapping_add(2024_i64));
            return Some(if (((l.v76 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 310 } else { 313 });
        }
        310 => {
            l.v346 = l.v75;
            l.v347 = (sub_220540(&[l.v75]) as i8);
            l.v75 = l.v346;
            return Some(if ((l.v347 as i64) == 0_i64) { 311 } else { 312 });
        }
        311 => {
            let _ = ((l.v74.wrapping_add(20_i64)), 1_i64);
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(if (_InterlockedExchange(&[l.v75, 0_i64]) == 2_i64) { 314 } else { 315 });
        }
        314 => {
            let _ = syscall(&[202_i64, l.v75, 129_i64, 1_i64]);
            return Some(315);
        }
        315 => {
            l.v78 = ((if (l.v77 != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v41 = l.v72;
            return Some(316);
        }
        316 => {
            l.v82 = (sub_2ed310(&[((l.v354.wrapping_add(89328_i64)).wrapping_add(16_i64)), ((l.v354.wrapping_add(89328_i64)).wrapping_add(24_i64))]) as i8);
            return Some(if ((l.v82 as i64) == 2_i64) { 317 } else { 318 });
        }
        317 => {
            l.v82 = (0_i64 as i8);
            return Some(318);
        }
        318 => {
            l.v412 = (((((l.v412 as i64) >> 8) << 8) | (((l.v78 as i64) as u8) as i64)));
            let _ = ((l.v419.wrapping_add(0_i64)), (l.v82 as i64));
            return Some(if (0_i64 >= 3_i64) { 319 } else { 331 });
        }
        319 => {
            return Some(if (((l.v68 as i64) == (l.v66 as i64)) && (((((l.v399.wrapping_add(0_i64)) as u64) >> 32) as i64) == (0_i64.wrapping_add(1_i64)))) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part8(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16bf40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d20b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v83 = (0_i64.wrapping_add(1_i64));
            l.v84 = 0_i64;
            return Some(322);
        }
        321 => {
            l.v84 = 9_i64;
            l.v83 = 0_i64;
            return Some(322);
        }
        322 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v83);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v84);
            l.v85 = (1_i64 as i8);
            return Some(if ((l.v354.wrapping_add(86820_i64)) == 0_i64) { 323 } else { 324 });
        }
        323 => {
            l.v85 = (((l.v354.wrapping_add(86816_i64)) ^ 1_i64) as i8);
            return Some(324);
        }
        324 => {
            l.v415 = ((((((l.v415 as i64) >> 8) << 8) | (((l.v85 as i64) as u8) as i64))) as i128);
            let _ = sub_75f320(&[l.ptr]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v399);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v399.wrapping_add(4_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), (0_i64.wrapping_add(4_i64)));
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 0_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), (l.v415 as i64));
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), 0_i64);
            l.v425 = l.v412;
            l.v426 = 0_i64;
            l.v427 = l.v419;
            l.v428 = 0_i64;
            l.v429 = l.ptr;
            let _ = (0_i64, 0_i64);
            l.v403 = 3_i64;
            l.v404 = 0_i64;
            l.v405 = 14_i64;
            l.v407 = 0_i64;
            l.p_dest = 0_i64;
            let _ = ((l.v400 as i64), 0_i64);
            let _ = (((l.v400 as i64).wrapping_add(1_i64)), 0_i64);
            l.v401 = (14_i64 as i128);
            let _ = ((l.v402 as i64), 33683462_i64);
            let _ = (((l.v402 as i64).wrapping_add(1_i64)), 27_i64);
            l.v406 = 3418793967617_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 325 } else { 326 });
        }
        325 => {
            let _ = (0_i64, 0_i64);
            return Some(326);
        }
        326 => {
            l.v87 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 327 } else { 328 });
        }
        327 => {
            l.v87 = 0_i64;
            return Some(328);
        }
        328 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v87, (l.v400 as i64)]); 0_i64 });
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 329 } else { 330 });
        }
        329 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(283);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v75);
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v76 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v88 = ((l.v3 as i64).wrapping_add(86432_i64));
            l.v89 = ((0_i64.wrapping_add((l.v3 as i64))) as u64);
            l.v90 = (0_i64.wrapping_add((l.v3 as i64)));
            return Some(if ((l.v89 as i64) > (((l.v3 as i64).wrapping_add(89256_i64)).wrapping_sub(l.v90))) { 338 } else { 339 });
        }
        338 => {
            l.v291 = ((l.v3 as i64).wrapping_add(86432_i64));
            let _ = sub_16bf40(&[((l.v3 as i64).wrapping_add(89256_i64)), (0_i64.wrapping_add((l.v3 as i64))), (0_i64.wrapping_add((l.v3 as i64))), 8_i64, 64_i64]);
            l.v88 = l.v291;
            l.v90 = (0_i64.wrapping_add((l.v3 as i64)));
            return Some(343);
        }
        339 => {
            return Some(if ((l.v89 as i64) == 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(344);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            let _ = memcpy(&[({ let _ = (((l.v3 as i64).wrapping_add(89264_i64)).wrapping_add((l.v90.wrapping_shl((6_i64 as u32))))); ({ let _ = l.v88; ((l.v89 as i64).wrapping_shl((6_i64 as u32))) }) })]);
            return Some(344);
        }
        344 => {
            l.v91 = ((if (((l.v89 as i64).wrapping_add(l.v90)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v92 = (((l.v89 as i64).wrapping_add(l.v90)) as u64);
            let _ = ((0_i64.wrapping_add((l.v3 as i64))), (l.v92 as i64));
            let _ = ((0_i64.wrapping_add((l.v3 as i64))), 0_i64);
            return Some(if ((l.v91 as i64) != 0_i64) { 345 } else { 391 });
        }
        345 => {
            l.v239 = l.v398;
            return Some(match l.v41 {
                0_i64 => 347, /* unrecovered variant at 0x2e0440 */
                1_i64 => 353, /* unrecovered variant at 0x2e0440 */
                2_i64 => 367, /* unrecovered variant at 0x2e0440 */
                3_i64 => 387, /* unrecovered variant at 0x2e0440 */
                _ => 390, /* unrecovered default arm at 0x2e0440 */
            });
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(if (l.v239 != 0_i64) { 349 } else { 350 });
        }
        349 => {
            let _ = ((l.v239.wrapping_add(12_i64)), 1000000001_i64);
            return Some(351);
        }
        350 => {
            let _ = ((l.v239.wrapping_add(30_i64)), 1000000001_i64);
            return Some(351);
        }
        351 => {
            return None;
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v270 = (sub_b68380(&[l.v8]) as f64);
            let _ = (((l.v271 as i64).wrapping_add(1_i64)), ((l.v414 as i64).wrapping_add(1_i64)));
            let _ = (((l.v271 as i64).wrapping_add(0_i64)), fmax(&[(((l.v414 as i64).wrapping_add(0_i64)).wrapping_sub((l.v270 as i64))), ((0.0_f64).to_bits() as i64)]));
            l.v414 = ((l.v271 as i64) as i128);
            l.v272 = sub_18308d0(&[1_i64]);
            l.v274 = ((l.v273 as i64) as i32);
            l.v275 = sub_2d20b0(&[({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v414 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]);
            l.v279 = ((if (l.v275).overflowing_add(l.v272).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v280 = (l.v275.wrapping_add(l.v272));
            l.v281 = (((((l.v281 as i64) >> 8) << 8) | (((l.v279 as i64) as u8) as i64)));
            return Some(if ((l.v279 as i64) != (if (l.v275 < 0_i64) { 1_i64 } else { 0_i64 })) { 355 } else { 357 });
        }
        355 => {
            return Some(360);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v282 = (((l.v274 as i64).wrapping_add((l.v276 as i64))) as u32);
            return Some(if ((l.v282 as i64) >= 1000000000_i64) { 358 } else { 362 });
        }
        358 => {
            l.v279 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v279 as i64) != 0_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part9(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184ac10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c80a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cbac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d20b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2e9ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, l.v281, l.v277, l.v278]);
            return Some(361);
        }
        361 => {
            l.v282 = ((l.v282 as i64).wrapping_sub(1000000000_i64) as u32);
            return Some(362);
        }
        362 => {
            return Some(if (l.v239 != 0_i64) { 363 } else { 364 });
        }
        363 => {
            let _ = ((l.v239.wrapping_add(5_i64)), l.v280);
            let _ = ((l.v239.wrapping_add(12_i64)), (l.v282 as i64));
            return Some(365);
        }
        364 => {
            let _ = ((l.v239.wrapping_add(14_i64)), l.v280);
            let _ = ((l.v239.wrapping_add(30_i64)), (l.v282 as i64));
            return Some(365);
        }
        365 => {
            return None;
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(if ((((l.v3 as i64).wrapping_add(86820_i64)) != 0_i64) || ((((l.v3 as i64).wrapping_add(86816_i64)) & 1_i64) == 0_i64)) { 369 } else { 375 });
        }
        369 => {
            l.v268 = sub_18308d0(&[1_i64]);
            return Some(if ((l.v283 as i64) < 967000000_i64) { 370 } else { 371 });
        }
        370 => {
            l.v269 = (((l.v283 as i64).wrapping_add(33000000_i64)) as u32);
            return Some(374);
        }
        371 => {
            l.v279 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v279 as i64) != 0_i64) { 372 } else { 373 });
        }
        372 => {
            let _ = sub_172730(&[48304751_i64, 40_i64, 0_i64, l.v284, l.v285, l.v286]);
            return Some(373);
        }
        373 => {
            l.v269 = (((l.v283 as i64).wrapping_sub(967000000_i64)) as u32);
            return Some(374);
        }
        374 => {
            let _ = (((l.v3 as i64).wrapping_add(88512_i64)), l.v268);
            let _ = (((l.v3 as i64).wrapping_add(88520_i64)), (l.v269 as i64));
            return Some(382);
        }
        375 => {
            return Some(if (l.v434 != 2_i64) { 376 } else { 381 });
        }
        376 => {
            return Some(if (l.v239 != 0_i64) { 377 } else { 378 });
        }
        377 => {
            let _ = ((l.v239.wrapping_add(12_i64)), 1000000000_i64);
            return Some(379);
        }
        378 => {
            let _ = ((l.v239.wrapping_add(30_i64)), 1000000000_i64);
            return Some(379);
        }
        379 => {
            return None;
        }
        380 => {
            return Some(381);
        }
        381 => {
            l.v262 = sub_18308d0(&[1_i64]);
            l.v263 = ((l.v3 as i64) as u64);
            l.v265 = ((l.v264 as i64) as u32);
            l.v266 = sub_2d20b0(&[({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v414 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]);
            l.v268 = sub_184ac10(&[l.v262, (l.v265 as i64), l.v266, (l.v267 as i64), 0_i64]);
            let _ = (((l.v263 as i64).wrapping_add(88512_i64)), l.v268);
            let _ = (((l.v263 as i64).wrapping_add(88520_i64)), (l.v269 as i64));
            return Some(382);
        }
        382 => {
            return Some(if (l.v239 != 0_i64) { 383 } else { 384 });
        }
        383 => {
            let _ = ((l.v239.wrapping_add(5_i64)), l.v268);
            let _ = ((l.v239.wrapping_add(12_i64)), (l.v269 as i64));
            return Some(385);
        }
        384 => {
            let _ = ((l.v239.wrapping_add(14_i64)), l.v268);
            let _ = ((l.v239.wrapping_add(30_i64)), (l.v269 as i64));
            return Some(385);
        }
        385 => {
            return None;
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            let _ = sub_2cbac0(&[(l.v3 as i64), l.v88]);
            let _ = sub_1c80a50(&[l.v239]);
            return None;
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v394 = (l.v41 as f64);
            l.v411 = (((l.v3 as i64).wrapping_add(89256_i64)) as f64);
            l.v93 = ((l.v3 as i64).wrapping_add(89264_i64));
            let _ = (((l.v3 as i64).wrapping_add(89256_i64)), 0_i64);
            let _ = (((l.v3 as i64).wrapping_add(89264_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add((l.v3 as i64))), 0_i64);
            l.v94 = (l.v93.wrapping_add((64_i64.wrapping_mul((l.v92 as i64)))));
            l.v433 = ((l.v3 as i64).wrapping_add(88856_i64));
            l.v410 = ((l.v3 as i64).wrapping_add(88784_i64));
            l.v95 = (3_i64 as u64);
            l.v437 = (_mm_shuffle_pd(&[0_i64, 0_i64, 2_i64]) as i128);
            l.v435 = l.v93;
            l.v366 = l.v94;
            return Some(392);
        }
        392 => {
            return Some(if (2_i64 != 0_i64) { 393 } else { 979 });
        }
        393 => {
            l.v96 = (l.v93 as i128);
            l.v97 = ((l.v93.wrapping_add(1_i64)) as i128);
            l.v98 = ((l.v93.wrapping_add(2_i64)) as i128);
            l.v99 = ((l.v93.wrapping_add(3_i64)) as i128);
            l.v93 = (l.v93 as i64).wrapping_add(64_i64);
            let _ = (l.ptr, (l.v96 as i64));
            l.v390 = ((l.v99 as i64) as i128);
            let _ = (l.v389, (l.v98 as i64));
            let _ = (l.size, (l.v97 as i64));
            l.v100 = (((l.v96 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v96 as i64) >= 0_i64) { 394 } else { 395 });
        }
        394 => {
            l.v100 = (3_i64 as u64);
            return Some(395);
        }
        395 => {
            return Some(match (l.v100 as i64) {
                0_i64 => 397, /* unrecovered variant at 0x2e0440 */
                _ => 978, /* unrecovered default arm at 0x2e0440 */
            });
        }
        396 => {
            return Some(397);
        }
        397 => {
            let _ = sub_2e9ed0(&[(l.v96 as i64)]);
            return Some(483);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v101 = ((l.ptr.wrapping_add(1_i64)) as i8);
            l.v102 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (l.v102 != 0_i64) { 400 } else { 404 });
        }
        _ => None,
    }
}

// split-helper 11/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part10(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cd620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2de560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ed770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ee7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2eeec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if ((((l.ptr.wrapping_add(1_i64)) as u8) as i64) != 0_i64) { 401 } else { 402 });
        }
        401 => {
            let _ = sub_2eeec0(&[0_i64, (l.v102.wrapping_add(16_i64)), (l.v102.wrapping_add(24_i64))]);
            let _ = sub_2de560(&[(l.v400 as i64), ((l.v3 as i64).wrapping_add(88853_i64)), 0_i64]);
            l.v102 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(403);
        }
        402 => {
            let _ = ((l.v400 as i64), -4_i64);
            return Some(403);
        }
        403 => {
            let _ = sub_2ed770(&[(l.v102.wrapping_add(16_i64)), (l.v102.wrapping_add(24_i64)), (l.v400 as i64)]);
            l.v95 = (3_i64 as u64);
            return Some(404);
        }
        404 => {
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v101 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775791_i64);
            let _ = sub_2cd620(&[(l.v3 as i64), 0_i64]);
            return Some(483);
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v106 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (l.v106 != 0_i64) { 407 } else { 458 });
        }
        407 => {
            l.v107 = (0_i64 as u8);
            l.v108 = (((l.size.wrapping_add(0_i64)).wrapping_sub(4_i64)) as u64);
            l.v109 = (l.ptr.wrapping_add(1_i64));
            return Some(match (l.size.wrapping_add(0_i64)) {
                0_i64 => 409, /* unrecovered variant at 0x2e0440 */
                _ => 449, /* unrecovered default arm at 0x2e0440 */
            });
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(if ((l.ptr.wrapping_add(1_i64)) != 1701736302_i64) { 410 } else { 424 });
        }
        410 => {
            return Some(match (l.ptr.wrapping_add(1_i64)) {
                1954047348_i64 => 412, /* unrecovered variant at 0x2e0440 */
                1650553447_i64 => 414, /* unrecovered variant at 0x2e0440 */
                1702260589_i64 => 416, /* unrecovered variant at 0x2e0440 */
                1953063287_i64 => 418, /* unrecovered variant at 0x2e0440 */
                _ => 420, /* unrecovered default arm at 0x2e0440 */
            });
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v107 = (8_i64 as u8);
            return Some(422);
        }
        413 => {
            return Some(414);
        }
        414 => {
            l.v107 = (15_i64 as u8);
            return Some(422);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v107 = (12_i64 as u8);
            return Some(422);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v107 = (5_i64 as u8);
            return Some(422);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v107 = ((2_i64.wrapping_mul((if ((l.ptr.wrapping_add(1_i64)) == 1886152040_i64) { 1_i64 } else { 0_i64 }))) as u8);
            return Some(422);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(450);
        }
        423 => {
            return Some(424);
        }
        424 => {
            let _ = (((l.v3 as i64).wrapping_add(89365_i64)), 1_i64);
            return Some(if (((l.v3 as i64).wrapping_add(89366_i64)) == 0_i64) { 425 } else { 426 });
        }
        425 => {
            let _ = sub_2ee7e0(&[(l.v106.wrapping_add(16_i64)), (l.v106.wrapping_add(24_i64)), 0_i64, (l.v108 as i64)]);
            return Some(426);
        }
        426 => {
            l.v95 = (3_i64 as u64);
            return Some(483);
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v108 = ((if (bcmp(&[(l.ptr.wrapping_add(1_i64)), 0_i64, 7_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) as u64);
            l.v107 = ((3_i64.wrapping_mul((l.v108 as i64))) as u8);
            return Some(450);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(if ((l.ptr.wrapping_add(1_i64)) == 7453010304623014503_i64) { 431 } else { 432 });
        }
        431 => {
            l.v107 = (16_i64 as u8);
            return Some(433);
        }
        432 => {
            l.v107 = ((4_i64.wrapping_mul((if ((l.ptr.wrapping_add(1_i64)) == 8319104478719472240_i64) { 1_i64 } else { 0_i64 }))) as u8);
            return Some(433);
        }
        433 => {
            return Some(450);
        }
        434 => {
            return Some(435);
        }
        435 => {
            l.srcd = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (bcmp(&[(l.ptr.wrapping_add(1_i64)), 0_i64, 9_i64]) != 0_i64) { 436 } else { 442 });
        }
        436 => {
            return Some(if (bcmp(&[l.v109, 0_i64, 9_i64]) != 0_i64) { 437 } else { 440 });
        }
        437 => {
            l.v91 = ((if (bcmp(&[l.v109, 0_i64, 9_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v107 = (0_i64 as u8);
            l.v108 = (26_i64 as u64);
            return Some(if ((l.v91 as i64) != 0_i64) { 438 } else { 439 });
        }
        438 => {
            l.v107 = (26_i64 as u8);
            return Some(439);
        }
        439 => {
            return Some(441);
        }
        _ => None,
    }
}

// split-helper 12/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part11(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1c75cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_27a5b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2edd90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ee7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v107 = (25_i64 as u8);
            return Some(441);
        }
        441 => {
            return Some(443);
        }
        442 => {
            l.v107 = (7_i64 as u8);
            return Some(443);
        }
        443 => {
            l.v106 = l.srcd;
            return Some(450);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v91 = ((if (bcmp(&[(l.ptr.wrapping_add(1_i64)), 0_i64, 11_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v107 = (0_i64 as u8);
            l.v108 = (14_i64 as u64);
            return Some(if ((l.v91 as i64) != 0_i64) { 446 } else { 447 });
        }
        446 => {
            l.v107 = (14_i64 as u8);
            return Some(447);
        }
        447 => {
            return Some(450);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(450);
        }
        450 => {
            let _ = (((l.v3 as i64).wrapping_add(89371_i64)), (l.v107 as i64));
            let _ = (((l.v3 as i64).wrapping_add(89365_i64)), 0_i64);
            return Some(if (((l.v3 as i64).wrapping_add(89366_i64)) == 0_i64) { 451 } else { 452 });
        }
        451 => {
            let _ = sub_27a5b0(&[(l.v106.wrapping_add(16_i64)), (l.v106.wrapping_add(24_i64)), (l.v107 as i64), (l.v108 as i64)]);
            return Some(452);
        }
        452 => {
            return Some(if (((l.v3 as i64).wrapping_add(89364_i64)) != 0_i64) { 453 } else { 455 });
        }
        453 => {
            return Some(459);
        }
        454 => {
            return Some(455);
        }
        455 => {
            let _ = sub_2ee7e0(&[(((l.v3 as i64).wrapping_add(89328_i64)).wrapping_add(16_i64)), (((l.v3 as i64).wrapping_add(89328_i64)).wrapping_add(24_i64)), 1_i64, (l.v108 as i64)]);
            l.v95 = (3_i64 as u64);
            return Some(457);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(460);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v95 = (3_i64 as u64);
            return Some(460);
        }
        460 => {
            return Some(483);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v119 = (BYTE8(&[(l.v390 as i64)]) as u8);
            l.v120 = ((l.v389.wrapping_add(1_i64)) as f32);
            l.v121 = (((l.v389.wrapping_add(1_i64)).wrapping_add(1_i64)) as f32);
            l.v122 = ((l.v390 as i64) as i32);
            l.v123 = (((l.v390 as i64).wrapping_add(1_i64)) as f32);
            let _ = (((l.v3 as i64).wrapping_add(89367_i64)), BYTE8(&[(l.v390 as i64)]));
            l.v124 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (l.v124 == 0_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(483);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v355 = ((l.v121 as i64) as f32);
            l.src = ((l.v120 as i64) as f32);
            l.v393 = (((((l.v393 as i64) >> 32) << 32) | (((l.v122 as i64) as u32) as i64)));
            l.v378 = ((l.v123 as i64) as f32);
            let _ = sub_2edd90(&[(l.v124.wrapping_add(16_i64)), (l.v119 as i64)]);
            return Some(if ((l.v119 as i64) == 0_i64) { 466 } else { 468 });
        }
        466 => {
            return Some(483);
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v126 = ((l.v3 as i64).wrapping_add(89328_i64));
            l.v127 = ((l.src as i64) as f64);
            l.v128 = ((l.v355 as i64) as f64);
            l.srca = ((l.v355 as i64) as f64);
            l.v129 = (l.v126.wrapping_add(24_i64));
            l.v130 = (l.v129.wrapping_add(16_i64));
            return Some(if ((l.v126.wrapping_add(16_i64)) != 0_i64) { 469 } else { 495 });
        }
        469 => {
            return Some(if (_InterlockedCompareExchange(&[l.v130, 1_i64, 0_i64]) != 0_i64) { 470 } else { 486 });
        }
        470 => {
            l.v363 = ((l.v127 as i64) as f64);
            let _ = sub_220730(&[(l.v129.wrapping_add(16_i64))]);
            l.v127 = ((l.v363 as i64) as f64);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 471 } else { 485 });
        }
        471 => {
            return Some(472);
        }
        472 => {
            l.v131 = (0_i64 as i8);
            return Some(if ((l.v129.wrapping_add(20_i64)) != 0_i64) { 473 } else { 475 });
        }
        473 => {
            return Some(492);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(if ((l.v129.wrapping_add(2529_i64)) != 0_i64) { 477 } else { 478 });
        }
        477 => {
            l.v356 = ((l.v131 as i64) as i8);
            l.v132 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa1e30(&[(l.v127 as i64)])])]) as u32);
            l.srch = fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa1e30(&[(l.srca as i64)])])]);
            l.v133 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa2330(&[l.v393])])]) as u32);
            l.v134 = (sub_1fa2330(&[(l.v378 as i64)]) as f32);
            l.v135 = (l.v133 as i64);
            l.v95 = (3_i64 as u64);
            let _ = sub_1c75cd0(&[(l.v129.wrapping_add(80_i64)), (l.v129.wrapping_add(88_i64)), (l.v132 as i64), l.srch, l.v135, fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v134 as i64)])])]);
            l.v131 = ((l.v356 as i64) as i8);
            return Some(478);
        }
        478 => {
            return Some(if (((l.v131 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v125]) == 0_i64))) { 479 } else { 480 });
        }
        479 => {
            let _ = ((l.v129.wrapping_add(20_i64)), 1_i64);
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part12(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c7c230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a03b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d54e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v3 = (l.v354 as u64);
            return Some(if (_InterlockedExchange(&[l.v130, 0_i64]) == 2_i64) { 481 } else { 482 });
        }
        481 => {
            let _ = syscall(&[202_i64, (l.v129.wrapping_add(16_i64)), 129_i64, 1_i64, (l.v128 as i64), (l.v127 as i64)]);
            return Some(482);
        }
        482 => {
            l.v94 = l.v366;
            return Some(483);
        }
        483 => {
            let _ = sub_2a03b0(&[l.ptr]);
            return Some(685);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(490);
        }
        486 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 487 } else { 489 });
        }
        487 => {
            return Some(472);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v364 = ((l.v127 as i64) as f64);
            l.v235 = (sub_220540(&[l.v125]) as i8);
            l.v127 = ((l.v364 as i64) as f64);
            l.v131 = (((l.v235 as i64) ^ 1_i64) as i8);
            return Some(if ((l.v129.wrapping_add(20_i64)) != 0_i64) { 491 } else { 493 });
        }
        491 => {
            return Some(492);
        }
        492 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v129.wrapping_add(16_i64)));
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v131 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(493);
        }
        493 => {
            return Some(476);
        }
        494 => {
            return Some(495);
        }
        495 => {
            l.v359 = ((l.v127 as i64) as f64);
            l.v169 = sub_1c7c230(&[(l.v129.wrapping_add(16_i64))]);
            l.v171 = ((l.v169.wrapping_add(104_i64)) as f64);
            return Some(if ((((l.v172 as i64) & 1_i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 496 } else { 499 });
        }
        496 => {
            l.v236 = l.v169;
            l.v384 = ((l.v169.wrapping_add(104_i64)) as f64);
            l.v237 = (sub_220540(&[l.v170]) as i8);
            l.v171 = ((l.v384 as i64) as f64);
            l.v238 = ((l.v237 as i64) as i8);
            l.v169 = l.v236;
            return Some(if ((l.v238 as i64) == 0_i64) { 497 } else { 498 });
        }
        497 => {
            let _ = ((l.v236.wrapping_add(4_i64)), 1_i64);
            return Some(498);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v173 = ((l.v359 as i64) as f64);
            return Some(if (_InterlockedExchange(&[l.v169, 0_i64]) == 2_i64) { 500 } else { 504 });
        }
        500 => {
            let _ = (l.v383, (l.v171 as i64));
            let _ = syscall(&[202_i64, l.v169, 129_i64, 1_i64, (l.v359 as i64)]);
            l.v171 = (l.v383 as f64);
            l.v173 = ((l.v359 as i64) as f64);
            l.v174 = (l.v383 as f64);
            return Some(if (l.v383 < 0_i64) { 501 } else { 503 });
        }
        501 => {
            return Some(502);
        }
        502 => {
            let _ = sub_172620(&[0_i64, 53_i64, 0_i64]);
            return Some(503);
        }
        503 => {
            return Some(508);
        }
        504 => {
            l.v174 = ((l.v171 as i64) as f64);
            return Some(if ((l.v171 as i64) < ((0.0_f64).to_bits() as i64)) { 505 } else { 507 });
        }
        505 => {
            return Some(502);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(if ((((l.v174 as i64) & 0_i64).wrapping_sub(1_i64)) >= 9218868437227405311_i64) { 509 } else { 511 });
        }
        509 => {
            return Some(502);
        }
        510 => {
            return Some(511);
        }
        511 => {
            l.srci = (((l.srca as i64).wrapping_mul((l.v171 as i64))) as f64);
            l.v175 = (fmin(&[fmax(&[sub_1fa1e30(&[((l.v173 as i64).wrapping_mul((l.v171 as i64)))]), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v177 = (fmin(&[fmax(&[sub_1fa1e30(&[(l.srci as i64)]), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            return Some(if (_InterlockedCompareExchange(&[(l.v129.wrapping_add(112_i64)), 1_i64, 0_i64]) != 0_i64) { 512 } else { 525 });
        }
        512 => {
            let _ = sub_220730(&[(l.v129.wrapping_add(112_i64))]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 513 } else { 524 });
        }
        513 => {
            return Some(514);
        }
        514 => {
            l.v178 = (0_i64 as i8);
            return Some(if ((l.v129.wrapping_add(116_i64)) != 0_i64) { 515 } else { 517 });
        }
        515 => {
            return Some(531);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(518);
        }
        518 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v129.wrapping_add(784_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), fmin(&[((32767.0_f64).to_bits() as i64), fmax(&[((-32768.0_f64).to_bits() as i64), (l.v175 as i64)])]));
            let _ = ((0_i64.wrapping_add(2_i64)), fmin(&[((32767.0_f64).to_bits() as i64), fmax(&[((-32768.0_f64).to_bits() as i64), (l.v177 as i64)])]));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_2d54e0(&[0_i64, (l.v129.wrapping_add(120_i64)), (l.v129.wrapping_add(128_i64)), 0_i64]);
            return Some(if (((l.v178 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v179]) == 0_i64))) { 519 } else { 520 });
        }
        519 => {
            let _ = ((l.v129.wrapping_add(116_i64)), 1_i64);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part13(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a03b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2de080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75f530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v3 = (l.v354 as u64);
            l.v95 = (3_i64 as u64);
            return Some(if (_InterlockedExchange(&[(l.v129.wrapping_add(112_i64)), 0_i64]) == 2_i64) { 521 } else { 522 });
        }
        521 => {
            let _ = syscall(&[202_i64, (l.v129.wrapping_add(112_i64)), 129_i64, 1_i64]);
            return Some(522);
        }
        522 => {
            l.v94 = l.v366;
            return Some(483);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(529);
        }
        525 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 526 } else { 528 });
        }
        526 => {
            return Some(514);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            l.v178 = ((sub_220540(&[l.v176]) ^ 1_i64) as i8);
            return Some(if ((l.v129.wrapping_add(116_i64)) != 0_i64) { 530 } else { 532 });
        }
        530 => {
            return Some(531);
        }
        531 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v129.wrapping_add(112_i64)));
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v178 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(532);
        }
        532 => {
            return Some(518);
        }
        533 => {
            return Some(534);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(536);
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
            return Some(483);
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v136 = (l.size.wrapping_add(0_i64));
            l.v137 = ((l.size.wrapping_add(1_i64)) as u64);
            return Some(if (((l.v389.wrapping_add(0_i64)) & 1_i64) != 0_i64) { 544 } else { 577 });
        }
        544 => {
            let _ = sub_75f530(&[0_i64, (l.size.wrapping_add(0_i64)), (l.size.wrapping_add(1_i64)), (0_i64.wrapping_add((l.v3 as i64))), ((l.v3 as i64).wrapping_add(88800_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 545 } else { 576 });
        }
        545 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 546 } else { 547 });
        }
        546 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(547);
        }
        547 => {
            l.v155 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_75f530(&[0_i64, l.v136, (l.v137 as i64), (0_i64.wrapping_add((l.v3 as i64))), ((l.v3 as i64).wrapping_add(88800_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 548 } else { 549 });
        }
        548 => {
            let _ = ((l.v415 as i64), 0_i64);
            let _ = (((l.v415 as i64).wrapping_add(1_i64)), 1_i64);
            l.v416 = 0_i64;
            return Some(550);
        }
        549 => {
            l.v416 = (0_i64.wrapping_add(2_i64));
            l.v415 = (0_i64 as i128);
            return Some(550);
        }
        550 => {
            l.v94 = l.v366;
            let _ = ((0_i64.wrapping_add(0_i64)), -2_i64);
            l.v240 = (l.v415 as i64);
            return Some(551);
        }
        551 => {
            let _ = sub_2de080(&[(l.v3 as i64), l.v240, 0_i64]);
            return Some(if (l.v155 != 0_i64) { 552 } else { 553 });
        }
        552 => {
            let _ = free(&[l.v136]);
            return Some(553);
        }
        553 => {
            return Some(554);
        }
        554 => {
            l.v256 = ((l.v94.wrapping_sub(l.v93)) as u64);
            return Some(if ((l.v256 as i64) != 0_i64) { 555 } else { 558 });
        }
        555 => {
            l.v257 = (((l.v256 as i64).wrapping_shr((6_i64 as u32))) as u64);
            return Some(556);
        }
        556 => {
            let _ = sub_2a03b0(&[l.v93]);
            l.v93 = (l.v93 as i64).wrapping_add(64_i64);
            l.v257 = (l.v257 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v257 as i64) != 0_i64) { 556 } else { 557 });
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v258 = ((l.v3 as i64).wrapping_add(89264_i64));
            l.v259 = (0_i64.wrapping_add((l.v3 as i64)));
            return Some(if (l.v259 != 0_i64) { 560 } else { 563 });
        }
        _ => None,
    }
}

// split-helper 15/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part14(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c7bfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a03b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a8c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a8c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2e9ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ec2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2ed770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2eeec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_760130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v260 = ((l.v3 as i64).wrapping_add(89264_i64));
            return Some(561);
        }
        561 => {
            let _ = sub_2a03b0(&[l.v260]);
            l.v260 = (l.v260 as i64).wrapping_add(64_i64);
            l.v259 = (l.v259 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v259 != 0_i64) { 561 } else { 562 });
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v239 = l.v398;
            l.v261 = ((l.v394 as i64) as f64);
            return Some(if (((l.v3 as i64).wrapping_add(89256_i64)) != 0_i64) { 564 } else { 565 });
        }
        564 => {
            let _ = free(&[l.v258]);
            return Some(565);
        }
        565 => {
            let _ = (((l.v3 as i64).wrapping_add(89256_i64)), (l.v411 as i64));
            let _ = (((l.v3 as i64).wrapping_add(89264_i64)), l.v435);
            let _ = ((0_i64.wrapping_add((l.v3 as i64))), 0_i64);
            return Some(match (l.v261 as i64) {
                0_i64 => 567, /* unrecovered variant at 0x2e0440 */
                1_i64 => 569, /* unrecovered variant at 0x2e0440 */
                2_i64 => 571, /* unrecovered variant at 0x2e0440 */
                3_i64 => 573, /* unrecovered variant at 0x2e0440 */
                _ => 575, /* unrecovered default arm at 0x2e0440 */
            });
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(348);
        }
        568 => {
            return Some(569);
        }
        569 => {
            return Some(354);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(368);
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(388);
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
            l.v138 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_2e9ed0(&[(l.v96 as i64)]);
            l.v139 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (l.v139 != 0_i64) { 578 } else { 590 });
        }
        578 => {
            l.v357 = ((l.v137 as i64) as u64);
            let _ = sub_2ec2d0(&[0_i64, (l.v139.wrapping_add(16_i64)), (l.v139.wrapping_add(24_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) > -3_i64) { 579 } else { 586 });
        }
        579 => {
            let _ = sub_2a8c90(&[0_i64]);
            return Some(if (0_i64 >= 3_i64) { 580 } else { 585 });
        }
        580 => {
            let _ = ((l.n.wrapping_add(2_i64)), 3_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            l.v424 = ((l.v437 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 4097398800385_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 581 } else { 582 });
        }
        581 => {
            let _ = (0_i64, 0_i64);
            return Some(582);
        }
        582 => {
            l.v159 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 583 } else { 584 });
        }
        583 => {
            l.v159 = 0_i64;
            return Some(584);
        }
        584 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v159, 0_i64]); 0_i64 });
            return Some(585);
        }
        585 => {
            l.v160 = ((l.v3 as i64).wrapping_add(89328_i64));
            let _ = sub_2eeec0(&[(0_i64.wrapping_add(1_i64)), (l.v160.wrapping_add(16_i64)), (l.v160.wrapping_add(24_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), -3_i64);
            let _ = sub_2ed770(&[(l.v160.wrapping_add(16_i64)), (l.v160.wrapping_add(24_i64)), 0_i64]);
            return Some(589);
        }
        586 => {
            return Some(if (((0_i64.wrapping_add(0_i64)) != -4_i64) && ((0_i64.wrapping_add(1_i64)) != -2_i64)) { 587 } else { 588 });
        }
        587 => {
            let _ = sub_2a8c10(&[(0_i64.wrapping_add(1_i64))]);
            return Some(588);
        }
        588 => {
            return Some(589);
        }
        589 => {
            l.v137 = ((l.v357 as i64) as u64);
            return Some(590);
        }
        590 => {
            let _ = sub_760130(&[l.v136, (l.v137 as i64)]);
            return Some(if (l.v138 != 0_i64) { 591 } else { 592 });
        }
        591 => {
            let _ = free(&[l.v136]);
            return Some(592);
        }
        592 => {
            l.v94 = l.v366;
            return Some(898);
        }
        593 => {
            return Some(594);
        }
        594 => {
            l.v147 = (l.ptr.wrapping_add(1_i64));
            l.v148 = (l.size.wrapping_add(0_i64));
            l.v149 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (l.v149 == 0_i64) { 595 } else { 597 });
        }
        595 => {
            return Some(681);
        }
        596 => {
            return Some(597);
        }
        597 => {
            l.v150 = ((l.size.wrapping_add(1_i64)) as u64);
            l.v91 = ((if ((l.v149.wrapping_add(16_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v151 = (l.v149.wrapping_add(24_i64));
            l.v358 = (l.ptr.wrapping_add(1_i64));
            l.srcb = (l.size.wrapping_add(0_i64));
            return Some(if ((l.v91 as i64) != 0_i64) { 598 } else { 616 });
        }
        598 => {
            l.v379 = l.v151;
            let _ = sub_1c7bfd0(&[0_i64, (l.v151.wrapping_add(16_i64)), (l.size.wrapping_add(0_i64)), (l.size.wrapping_add(1_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 599 } else { 600 });
        }
        599 => {
            let _ = qmemcpy(&[l.n, l.v392, 0_i64]);
            let _ = (0_i64, 0_i64);
            let _ = sub_172770(&[0_i64, 26_i64, 0_i64, 0_i64, 0_i64]);
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part15(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qword_3287B98 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c16020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_24ed70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_24edc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v161 = (0_i64.wrapping_add(2_i64));
            l.v162 = ((0_i64.wrapping_add(1_i64)).wrapping_add(104_i64));
            return Some(if (0_i64 == 2_i64) { 601 } else { 605 });
        }
        601 => {
            return Some(if (0_i64 == 0_i64) { 602 } else { 604 });
        }
        602 => {
            return Some(607);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(609);
        }
        605 => {
            l.v233 = (0_i64.wrapping_add(2_i64));
            l.v234 = ((0_i64.wrapping_add(1_i64)).wrapping_add(104_i64));
            let _ = sub_24ed70(&[]);
            l.v162 = l.v234;
            l.v95 = (3_i64 as u64);
            l.v161 = l.v233;
            return Some(if (0_i64 == 0_i64) { 606 } else { 608 });
        }
        606 => {
            return Some(607);
        }
        607 => {
            let _ = sub_24edc0(&[l.v162]);
            return Some(608);
        }
        608 => {
            return Some(609);
        }
        609 => {
            let _ = qword_3287B98(&[l.v162, l.v161]);
            let _ = sub_1c16020(&[0_i64, ((l.v379.wrapping_add(64_i64)).wrapping_add(16_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 610 } else { 611 });
        }
        610 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_172770(&[0_i64, 26_i64, 0_i64, 0_i64, 0_i64]);
            return Some(611);
        }
        611 => {
            l.v148 = l.srcb;
            return Some(if (l.v358 != 0_i64) { 612 } else { 614 });
        }
        612 => {
            return Some(678);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(685);
        }
        615 => {
            return Some(616);
        }
        616 => {
            l.v152 = l.v151;
            return Some(if ((l.size.wrapping_add(1_i64)) != 0_i64) { 617 } else { 621 });
        }
        617 => {
            l.v112 = ((l.size.wrapping_add(1_i64)) as u64);
            l.v153 = malloc(&[(l.size.wrapping_add(1_i64))]);
            return Some(if (l.v153 == 0_i64) { 618 } else { 620 });
        }
        618 => {
            return Some(713);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v154 = l.v153;
            let _ = memcpy(&[l.v153, l.srcb, (l.v112 as i64)]);
            l.v150 = ((l.v112 as i64) as u64);
            return Some(622);
        }
        621 => {
            l.v154 = (0_i64.wrapping_add(1_i64));
            return Some(622);
        }
        622 => {
            l.v380 = (l.v152.wrapping_add(16_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v152.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 623 } else { 631 });
        }
        623 => {
            l.v227 = ((l.v150 as i64) as u64);
            let _ = sub_220730(&[(l.v152.wrapping_add(16_i64))]);
            l.v150 = ((l.v227 as i64) as u64);
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 624 } else { 630 });
        }
        624 => {
            return Some(625);
        }
        625 => {
            l.v228 = ((l.v150 as i64) as u64);
            l.v229 = (sub_220540(&[l.v8]) as i32);
            l.v150 = ((l.v228 as i64) as u64);
            l.v163 = ((l.v229 as i64) as i32);
            l.v163 = ((((((l.v163 as i64) >> 8) << 8) | ((((l.v229 as i64) ^ 1_i64) as u8) as i64))) as i32);
            return Some(if ((l.v152.wrapping_add(20_i64)) != 0_i64) { 626 } else { 628 });
        }
        626 => {
            return Some(627);
        }
        627 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v152.wrapping_add(16_i64)));
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v163 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(628);
        }
        628 => {
            return Some(639);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(635);
        }
        631 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 632 } else { 634 });
        }
        632 => {
            return Some(625);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(635);
        }
        635 => {
            l.v163 = (0_i64 as i32);
            return Some(if ((l.v152.wrapping_add(20_i64)) != 0_i64) { 636 } else { 638 });
        }
        636 => {
            return Some(627);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v3 = ((l.v150 as i64) as u64);
            return Some(if ((l.v150 as i64) < 1025_i64) { 640 } else { 642 });
        }
        _ => None,
    }
}

// split-helper 17/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part16(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3c010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c63820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(661);
        }
        641 => {
            return Some(642);
        }
        642 => {
            l.v3 = (1024_i64 as u64);
            return Some(643);
        }
        643 => {
            return Some(if true { 644 } else { 660 });
        }
        644 => {
            return Some(if ((l.v154.wrapping_add((l.v3 as i64))) > -65_i64) { 645 } else { 647 });
        }
        645 => {
            return Some(661);
        }
        646 => {
            return Some(647);
        }
        647 => {
            return Some(if ((l.v154.wrapping_add(((l.v3 as i64).wrapping_sub(1_i64)))) > -65_i64) { 648 } else { 650 });
        }
        648 => {
            l.v3 = (l.v3 as i64).wrapping_sub(1_i64) as u64;
            return Some(661);
        }
        649 => {
            return Some(650);
        }
        650 => {
            return Some(if ((l.v154.wrapping_add(((l.v3 as i64).wrapping_sub(2_i64)))) > -65_i64) { 651 } else { 653 });
        }
        651 => {
            l.v3 = ((l.v3 as i64).wrapping_sub(2_i64) as u64);
            return Some(661);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(if ((l.v154.wrapping_add(((l.v3 as i64).wrapping_sub(3_i64)))) > -65_i64) { 654 } else { 656 });
        }
        654 => {
            return Some(660);
        }
        655 => {
            return Some(656);
        }
        656 => {
            l.v3 = ((l.v3 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v3 as i64) == 0_i64) { 657 } else { 659 });
        }
        657 => {
            l.v3 = (0_i64 as u64);
            return Some(661);
        }
        658 => {
            return Some(659);
        }
        659 => {
            return Some(643);
        }
        660 => {
            l.v3 = ((l.v3 as i64).wrapping_sub(3_i64) as u64);
            return Some(661);
        }
        661 => {
            l.v409 = ((((((l.v409 as i64) >> 32) << 32) | (((l.v163 as i64) as u32) as i64))) as u64);
            l.v393 = (l.v150 as i64);
            return Some(if ((l.v152.wrapping_add(96_i64)) != -1_i64) { 662 } else { 663 });
        }
        662 => {
            let _ = sub_1c63820(&[(l.v152.wrapping_add(96_i64)), l.v154, (l.v3 as i64)]);
            return Some(663);
        }
        663 => {
            l.v188 = ((l.v152.wrapping_add(2072_i64)).wrapping_add(144_i64));
            return Some(if ((l.v3 as i64) != 0_i64) { 664 } else { 668 });
        }
        664 => {
            l.v189 = malloc(&[(l.v3 as i64)]);
            return Some(if (l.v189 == 0_i64) { 665 } else { 667 });
        }
        665 => {
            return Some(1060);
        }
        666 => {
            return Some(667);
        }
        667 => {
            l.v190 = l.v189;
            let _ = memcpy(&[l.v189, l.v154, (l.v3 as i64)]);
            return Some(669);
        }
        668 => {
            l.v190 = 1_i64;
            return Some(669);
        }
        669 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v3 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v190);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v3 as i64));
            let _ = sub_1a3c010(&[l.v188, 0_i64]);
            return Some(if ((l.v152.wrapping_add(48_i64)) != 0_i64) { 670 } else { 671 });
        }
        670 => {
            let _ = free(&[(l.v152.wrapping_add(56_i64))]);
            return Some(671);
        }
        671 => {
            let _ = ((l.v152.wrapping_add(48_i64)), l.v393);
            let _ = ((l.v152.wrapping_add(56_i64)), l.v154);
            let _ = ((l.v152.wrapping_add(64_i64)), (l.v3 as i64));
            l.v95 = (3_i64 as u64);
            return Some(if (((l.v409 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v8]) == 0_i64))) { 672 } else { 673 });
        }
        672 => {
            let _ = ((l.v152.wrapping_add(20_i64)), 1_i64);
            return Some(673);
        }
        673 => {
            l.v88 = (l.v152.wrapping_add(16_i64));
            l.v3 = (l.v354 as u64);
            l.v94 = l.v366;
            l.v148 = l.srcb;
            l.v147 = l.v358;
            return Some(if (_InterlockedExchange(&[l.v380, 0_i64]) == 2_i64) { 674 } else { 680 });
        }
        674 => {
            let _ = syscall(&[202_i64, l.v380, 129_i64, 1_i64]);
            l.v148 = l.srcb;
            return Some(if (l.v358 == 0_i64) { 675 } else { 677 });
        }
        675 => {
            return Some(685);
        }
        676 => {
            return Some(677);
        }
        677 => {
            return Some(678);
        }
        678 => {
            let _ = free(&[l.v148]);
            return Some(685);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part17(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            return Some(if (l.v147 != 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(678);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            return Some(if (l.v93 == l.v94) { 686 } else { 688 });
        }
        686 => {
            return Some(559);
        }
        687 => {
            return Some(688);
        }
        688 => {
            return Some(392);
        }
        689 => {
            return Some(690);
        }
        690 => {
            return Some(if ((0_i64.wrapping_add((l.v3 as i64))) == -1_i64) { 691 } else { 693 });
        }
        691 => {
            return Some(483);
        }
        692 => {
            return Some(693);
        }
        693 => {
            l.v110 = (0_i64.wrapping_add((l.v3 as i64)));
            l.v111 = ((l.v3 as i64) as u64);
            l.v3 = (((l.v3 as i64).wrapping_add(88992_i64)) as u64);
            l.v112 = (((l.v111 as i64).wrapping_add(89120_i64)) as u64);
            l.v113 = ((l.v112 as i64) as u64);
            return Some(if ((l.v3 as i64) < (l.v112 as i64)) { 694 } else { 695 });
        }
        694 => {
            l.v113 = ((l.v3 as i64) as u64);
            return Some(695);
        }
        695 => {
            l.v114 = ((l.v111 as i64).wrapping_add(89112_i64));
            l.v95 = (0_i64 as u64);
            return Some(696);
        }
        696 => {
            return Some(if ((l.v95 as i64) == (l.v3 as i64)) { 697 } else { 701 });
        }
        697 => {
            return Some(698);
        }
        698 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(699);
        }
        699 => {
            l.v117 = -1_i64;
            l.v3 = (l.v354 as u64);
            l.v94 = l.v366;
            l.v95 = (3_i64 as u64);
            return Some(860);
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.v115 = (l.v110.wrapping_add(((l.v95 as i64).wrapping_shl((8_i64 as u32)))));
            l.v116 = ((l.v95 as i64) as u64);
            return Some(702);
        }
        702 => {
            return Some(if (((l.v116 as i64) >= (l.v113 as i64)) || ((l.v115.wrapping_add(249_i64)) != 1_i64)) { 703 } else { 707 });
        }
        703 => {
            l.v116 = (l.v116 as i64).wrapping_add(1_i64) as u64;
            l.v115 = (l.v115 as i64).wrapping_add(256_i64);
            return Some(if ((l.v3 as i64) == (l.v116 as i64)) { 704 } else { 706 });
        }
        704 => {
            return Some(698);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(702);
        }
        707 => {
            l.v95 = (((l.v116 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v114.wrapping_add((160_i64.wrapping_mul((l.v116 as i64))))));
            let _ = ((l.v397 as i64), (l.v116 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v115);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 708 } else { 710 });
        }
        708 => {
            return Some(699);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_add(248_i64)) != 1_i64) { 696 } else { 711 });
        }
        711 => {
            l.v381 = (l.ptr.wrapping_add(1_i64));
            l.v360 = ((l.size.wrapping_add(1_i64)) as f64);
            l.srce = (l.size as f64);
            l.v191 = malloc(&[32_i64]);
            return Some(if (l.v191 == 0_i64) { 712 } else { 715 });
        }
        712 => {
            let _ = sub_16c973(&[8_i64, 32_i64]);
            return Some(713);
        }
        713 => {
            let _ = sub_16c973(&[1_i64, (l.v112 as i64)]);
            return Some(1059);
        }
        714 => {
            return Some(715);
        }
        715 => {
            let _ = (l.v191, (l.v397 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v191);
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            l.v192 = 1_i64;
            l.v193 = 8_i64;
            l.v194 = (0_i64 as i128);
            l.v195 = ((l.v432 as i64) as u64);
            return Some(716);
        }
        716 => {
            return Some(if ((l.v3 as i64) < (l.v112 as i64)) { 717 } else { 718 });
        }
        717 => {
            l.v112 = ((l.v3 as i64) as u64);
            return Some(718);
        }
        718 => {
            return Some(719);
        }
        719 => {
            return Some(if ((l.v95 as i64) != (l.v3 as i64)) { 720 } else { 735 });
        }
        _ => None,
    }
}

// split-helper 19/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part18(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_17a640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17aa20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v196 = (l.v110.wrapping_add(((l.v95 as i64).wrapping_shl((8_i64 as u32)))));
            l.v197 = ((l.v95 as i64) as u64);
            return Some(721);
        }
        721 => {
            return Some(if (((l.v197 as i64) >= (l.v112 as i64)) || ((l.v196.wrapping_add(249_i64)) != 1_i64)) { 722 } else { 726 });
        }
        722 => {
            l.v197 = (l.v197 as i64).wrapping_add(1_i64) as u64;
            l.v196 = (l.v196 as i64).wrapping_add(256_i64);
            return Some(if ((l.v3 as i64) == (l.v197 as i64)) { 723 } else { 725 });
        }
        723 => {
            return Some(736);
        }
        724 => {
            return Some(725);
        }
        725 => {
            return Some(721);
        }
        726 => {
            l.v95 = (((l.v197 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v114.wrapping_add((160_i64.wrapping_mul((l.v197 as i64))))));
            l.v195 = ((l.v197 as i64) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v196);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 727 } else { 729 });
        }
        727 => {
            return Some(737);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_add(248_i64)) == 1_i64) { 730 } else { 734 });
        }
        730 => {
            return Some(if (l.v192 == (0_i64.wrapping_add(0_i64))) { 731 } else { 732 });
        }
        731 => {
            l.v198 = l.v193;
            l.v199 = ((l.v197 as i64) as u64);
            l.v200 = l.v192;
            let _ = sub_18ae00(&[0_i64, l.v192, 1_i64, 8_i64, 8_i64]);
            l.v192 = l.v200;
            l.v193 = l.v198;
            l.v195 = ((l.v199 as i64) as u64);
            l.v194 = (0_i64 as i128);
            l.v191 = (0_i64.wrapping_add(1_i64));
            return Some(732);
        }
        732 => {
            let _ = ((l.v191.wrapping_add(0_i64)), (l.v195 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v192);
            l.v110 = (0_i64.wrapping_add(l.v354));
            l.v3 = ((l.v354.wrapping_add(88992_i64)) as u64);
            l.v112 = ((l.v354.wrapping_add(89120_i64)) as u64);
            l.v114 = (l.v354.wrapping_add(89112_i64));
            l.v193 = (l.v193 as i64).wrapping_add(8_i64);
            return Some(716);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(719);
        }
        735 => {
            return Some(736);
        }
        736 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(737);
        }
        737 => {
            l.v201 = l.v193;
            l.v432 = ((l.v195 as i64) as u64);
            l.v202 = (0_i64.wrapping_add(1_i64));
            l.v393 = (0_i64.wrapping_add(0_i64));
            l.v203 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), fmax(&[l.v381, ((0.0_f64).to_bits() as i64)])])]) as i32);
            l.v204 = (0_i64 as u32);
            return Some(if ((l.v203 as i64) != 0_i64) { 738 } else { 739 });
        }
        738 => {
            l.v204 = ((({ let _d = 50_i64; if _d == 0 { 0_i64 } else { ((l.v203 as i64).wrapping_sub(1_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) as u32);
            return Some(739);
        }
        739 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v194 as i64));
            let _ = ((l.n.wrapping_add(0_i64)), 1_i64);
            l.v423 = ((((((l.v423 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            let _ = ((l.n.wrapping_add(1_i64)), (l.v194 as i64));
            l.v422 = (((((l.v422 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v424 = (0_i64 as i128);
            let _ = sub_17aa20(&[0_i64, l.v192]);
            l.v206 = (0_i64 as i128);
            l.v91 = ((if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v207 = (0_i64.wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v207.wrapping_add(2_i64)), fmin(&[((65535.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (fmin(&[((1.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v360 as i64)])]).wrapping_mul(((65535.0_f64).to_bits() as i64)))])]));
            let _ = ((l.v207.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v207.wrapping_add(8_i64)), (l.v204 as i64));
            let _ = ((l.v207.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v207.wrapping_add(28_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            return Some(if ((l.v91 as i64) != 0_i64) { 740 } else { 741 });
        }
        740 => {
            let _ = sub_17aa20(&[0_i64, l.v205]);
            l.v206 = (0_i64 as i128);
            l.v207 = (0_i64.wrapping_add(1_i64));
            return Some(741);
        }
        741 => {
            let _ = ((l.v207.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v207.wrapping_add(34_i64)), fmin(&[((65535.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (fmin(&[((1.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.srce as i64)])]).wrapping_mul(((65535.0_f64).to_bits() as i64)))])]));
            let _ = ((l.v207.wrapping_add(36_i64)), 0_i64);
            let _ = ((l.v207.wrapping_add(40_i64)), (l.v204 as i64));
            let _ = ((l.v207.wrapping_add(44_i64)), (l.v206 as i64));
            let _ = ((l.v207.wrapping_add(60_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 2_i64);
            l.v112 = ((l.n.wrapping_add(1_i64)) as u64);
            l.srcf = l.v202;
            return Some(742);
        }
        742 => {
            return Some(if (2_i64 != 0_i64) { 743 } else { 761 });
        }
        743 => {
            l.v208 = (l.v202 as u64);
            return Some(if (l.v202 >= (l.v112 as i64)) { 744 } else { 752 });
        }
        744 => {
            l.v209 = (((l.v202.wrapping_sub((l.v112 as i64))).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v209 as i64) > ((0_i64.wrapping_add(3_i64)).wrapping_sub((l.v112 as i64)))) { 745 } else { 747 });
        }
        745 => {
            let _ = sub_17a640(&[(0_i64.wrapping_add(3_i64)), (l.v112 as i64), (l.v209 as i64), 1_i64, 1_i64]);
            l.v112 = ((l.n.wrapping_add(1_i64)) as u64);
            return Some(746);
        }
        746 => {
            let _ = memset(&[((l.v112 as i64).wrapping_add((l.n.wrapping_add(0_i64)))), 0_i64, (l.v209 as i64)]);
            l.v112 = ((l.v112 as i64).wrapping_add((l.v209 as i64)) as u64);
            return Some(751);
        }
        747 => {
            return Some(if ((l.v202.wrapping_sub((l.v112 as i64))) != -1_i64) { 748 } else { 750 });
        }
        748 => {
            return Some(746);
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(751);
        }
        751 => {
            let _ = ((l.n.wrapping_add(1_i64)), (l.v112 as i64));
            return Some(752);
        }
        752 => {
            return Some(if ((l.v208 as i64) >= (l.v112 as i64)) { 753 } else { 754 });
        }
        753 => {
            let _ = sub_172658(&[(l.v208 as i64), (l.v112 as i64), 0_i64]);
            return Some(754);
        }
        754 => {
            l.v3 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v91 = ((if (((l.n.wrapping_add(0_i64)).wrapping_add((l.v208 as i64))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((l.n.wrapping_add(0_i64)).wrapping_add((l.v208 as i64))), 1_i64);
            return Some(if ((l.v91 as i64) != 0_i64) { 755 } else { 756 });
        }
        755 => {
            let _ = (0_i64.wrapping_add(2_i64));
            return Some(756);
        }
        756 => {
            l.v202 = (l.v202 as i64).wrapping_add(1_i64) as i64;
            l.v201 = (l.v201 as i64).wrapping_sub(8_i64);
            return Some(if (l.v201 != 0_i64) { 757 } else { 759 });
        }
        757 => {
            return Some(742);
        }
        758 => {
            return Some(759);
        }
        759 => {
            return Some(761);
        }
        _ => None,
    }
}

// split-helper 20/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part19(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(742);
        }
        761 => {
            l.v210 = (0_i64.wrapping_add(l.v354));
            l.v211 = ((l.v354.wrapping_add(88992_i64)) as u64);
            return Some(if ((l.v354.wrapping_add(89120_i64)) < (l.v211 as i64)) { 762 } else { 763 });
        }
        762 => {
            l.v211 = ((l.v354.wrapping_add(89120_i64)) as u64);
            return Some(763);
        }
        763 => {
            l.v212 = (0_i64 as u64);
            l.v213 = (l.v3 as i64);
            l.v94 = l.v366;
            l.v95 = (3_i64 as u64);
            return Some(764);
        }
        764 => {
            return Some(if ((l.v212 as i64) < (l.v112 as i64)) { 765 } else { 785 });
        }
        765 => {
            l.v214 = l.v213;
            return Some(766);
        }
        766 => {
            return Some(if true { 767 } else { 776 });
        }
        767 => {
            l.v213 = ((l.v112 as i64).wrapping_add((l.v3 as i64)));
            return Some(if (l.v214 != ((l.v112 as i64).wrapping_add((l.v3 as i64)))) { 768 } else { 772 });
        }
        768 => {
            l.v213 = (l.v214.wrapping_add(1_i64));
            return Some(if (l.v214 != 0_i64) { 769 } else { 771 });
        }
        769 => {
            return Some(776);
        }
        770 => {
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            l.v212 = (l.v212 as i64).wrapping_add(1_i64) as u64;
            l.v214 = l.v213;
            return Some(if ((l.v112 as i64) == (l.v212 as i64)) { 773 } else { 775 });
        }
        773 => {
            return Some(786);
        }
        774 => {
            return Some(775);
        }
        775 => {
            return Some(766);
        }
        776 => {
            return Some(if ((l.v212 as i64) < (l.v211 as i64)) { 777 } else { 783 });
        }
        777 => {
            l.v215 = (((l.v212 as i64).wrapping_shl((8_i64 as u32))) as u64);
            return Some(if ((l.v210.wrapping_add((((l.v212 as i64).wrapping_shl((8_i64 as u32))).wrapping_add(249_i64)))) != 0_i64) { 778 } else { 782 });
        }
        778 => {
            l.v212 = (l.v212 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v210.wrapping_add(((l.v215 as i64).wrapping_add(248_i64)))) != 0_i64) { 779 } else { 781 });
        }
        779 => {
            return Some(764);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(782);
        }
        782 => {
            return Some(783);
        }
        783 => {
            return Some(850);
        }
        784 => {
            return Some(764);
        }
        785 => {
            return Some(786);
        }
        786 => {
            l.v216 = (((l.v423 as i64).wrapping_add(3_i64)) as f32);
            return Some(match (l.v423 as i64) {
                0_i64 => 788, /* unrecovered variant at 0x2e0440 */
                1_i64 => 790, /* unrecovered variant at 0x2e0440 */
                2_i64 => 791, /* unrecovered variant at 0x2e0440 */
                3_i64 => 796, /* unrecovered variant at 0x2e0440 */
                5_i64 => 797, /* unrecovered variant at 0x2e0440 */
                4_i64 => 802, /* unrecovered variant at 0x2e0440 */
                6_i64 => 803, /* unrecovered variant at 0x2e0440 */
                _ => 859, /* unrecovered default arm at 0x2e0440 */
            });
        }
        787 => {
            return Some(788);
        }
        788 => {
            return Some(811);
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(if (((l.v423 as i64).wrapping_add(1_i64)) == ((l.v423 as i64).wrapping_add(3_i64))) { 792 } else { 794 });
        }
        792 => {
            return Some(850);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(807);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(797);
        }
        797 => {
            l.v216 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(if (((l.v423 as i64).wrapping_add(1_i64)) > ((0.0_f64).to_bits() as i64)) { 798 } else { 800 });
        }
        798 => {
            return Some(807);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part20(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e8a00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(850);
        }
        801 => {
            return Some(802);
        }
        802 => {
            return Some(803);
        }
        803 => {
            return Some(if (((l.v423 as i64).wrapping_add(1_i64)) <= ((0.0_f64).to_bits() as i64)) { 804 } else { 806 });
        }
        804 => {
            return Some(850);
        }
        805 => {
            return Some(806);
        }
        806 => {
            return Some(807);
        }
        807 => {
            return Some(if ((((l.v423 as i64).wrapping_add(1_i64)) < ((0.0_f64).to_bits() as i64)) || ((((l.v423 as i64).wrapping_add(2_i64)) < ((0.0_f64).to_bits() as i64)) || ((l.v216 as i64) < ((0.0_f64).to_bits() as i64)))) { 808 } else { 810 });
        }
        808 => {
            return Some(850);
        }
        809 => {
            return Some(810);
        }
        810 => {
            return Some(811);
        }
        811 => {
            l.v217 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v361 = (0_i64.wrapping_add(2_i64));
            l.v431 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 812 } else { 816 });
        }
        812 => {
            l.v95 = ((32_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))) as u64);
            l.v218 = malloc(&[(32_i64.wrapping_mul((0_i64.wrapping_add(2_i64))))]);
            return Some(if (l.v218 == 0_i64) { 813 } else { 815 });
        }
        813 => {
            return Some(1061);
        }
        814 => {
            return Some(815);
        }
        815 => {
            l.v382 = l.v218;
            let _ = memcpy(&[l.v218, (l.v217 as i64), (32_i64.wrapping_mul(((l.v217 as i64).wrapping_add(1_i64))))]);
            return Some(817);
        }
        816 => {
            l.v382 = 4_i64;
            return Some(817);
        }
        817 => {
            l.v409 = ((l.n.wrapping_add(2_i64)) as u64);
            l.v219 = malloc(&[(l.v112 as i64)]);
            return Some(if (l.v219 == 0_i64) { 818 } else { 820 });
        }
        818 => {
            return Some(713);
        }
        819 => {
            return Some(820);
        }
        820 => {
            l.v220 = l.v219;
            let _ = memcpy(&[l.v219, (l.v3 as i64), (l.v112 as i64)]);
            l.v436 = (l.v422 as i128);
            let _ = ((l.v419.wrapping_add(4_i64)), (l.v423 as i64));
            l.v221 = (0_i64.wrapping_add(l.v354));
            return Some(if (l.v221 == -1_i64) { 821 } else { 822 });
        }
        821 => {
            let _ = sub_1724b0(&[0_i64, 67_i64, 0_i64]);
            return Some(822);
        }
        822 => {
            l.v413 = ((((((l.v424 as i64).wrapping_add(1_i64)) as u64) >> 32) as i64) as i32);
            let _ = ((0_i64.wrapping_add(l.v354)), (l.v221.wrapping_add(1_i64)));
            l.v222 = malloc(&[128_i64]);
            return Some(if (l.v222 == 0_i64) { 823 } else { 824 });
        }
        823 => {
            let _ = sub_16c986(&[8_i64, 128_i64]);
            return Some(824);
        }
        824 => {
            let _ = (l.v222, l.v361);
            let _ = ((l.v222.wrapping_add(1_i64)), l.v382);
            let _ = ((l.v222.wrapping_add(2_i64)), l.v361);
            let _ = ((l.v222.wrapping_add(3_i64)), (l.v112 as i64));
            let _ = ((l.v222.wrapping_add(4_i64)), l.v220);
            let _ = ((l.v222.wrapping_add(5_i64)), (l.v112 as i64));
            let _ = ((l.v222.wrapping_add(6_i64)), (l.v409 as i64));
            let _ = ((l.v222.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v222.wrapping_add(8_i64)), 8_i64);
            let _ = ((l.v222.wrapping_add(9_i64)), 0_i64);
            let _ = _mm_storel_ps(&[(l.v222.wrapping_add(10_i64)), (l.v436 as i64)]);
            let _ = ((l.v222.wrapping_add(22_i64)), 1_i64);
            let _ = qmemcpy(&[(l.v222.wrapping_add(92_i64)), l.v419, 20_i64]);
            let _ = ((l.v222.wrapping_add(14_i64)), ((l.v424 as i64).wrapping_add(0_i64)));
            let _ = ((l.v222.wrapping_add(30_i64)), ((((l.v424 as i64).wrapping_add(1_i64)) as u32) as i64));
            let _ = ((l.v222.wrapping_add(31_i64)), (l.v413 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v221);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v222);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            l.v117 = (l.v354.wrapping_add(89040_i64));
            l.v362 = (l.v354.wrapping_add(89048_i64));
            let _ = sub_3e8a00(&[0_i64, l.v117, l.v362, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 825 } else { 849 });
        }
        825 => {
            l.v223 = l.v221;
            return Some(if (l.v117 != 0_i64) { 826 } else { 836 });
        }
        826 => {
            l.v224 = l.v221;
            l.v225 = l.v362;
            return Some(if (l.v117 == 1_i64) { 827 } else { 831 });
        }
        827 => {
            return Some(if (_InterlockedIncrement64(&[(l.v362.wrapping_add(48_i64))]) <= 0_i64) { 828 } else { 830 });
        }
        828 => {
            return Some(833);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(835);
        }
        831 => {
            l.v226 = _InterlockedIncrement64(&[(l.v362.wrapping_add(14_i64))]);
            return Some(if ((((if (l.v226 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[l.v117, 1_i64])) | (if (l.v226 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 832 } else { 834 });
        }
        832 => {
            return Some(833);
        }
        833 => {
            let _ = sub_220520(&[]);
            return Some(834);
        }
        834 => {
            return Some(835);
        }
        835 => {
            return Some(840);
        }
        836 => {
            l.v225 = l.v362;
            l.v224 = l.v223;
            return Some(if (_InterlockedIncrement64(&[(l.v362.wrapping_add(64_i64))]) <= 0_i64) { 837 } else { 839 });
        }
        837 => {
            return Some(833);
        }
        838 => {
            return Some(839);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part21(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aacf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_28cec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e8a00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3e9880 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 841 } else { 842 });
        }
        841 => {
            let _ = free(&[l.v431]);
            l.v224 = l.v223;
            return Some(842);
        }
        842 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 843 } else { 844 });
        }
        843 => {
            let _ = free(&[(l.v3 as i64)]);
            l.v224 = l.v223;
            return Some(844);
        }
        844 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v224);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775805_i64);
            let _ = sub_3e8a00(&[0_i64, l.v117, l.v225, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 845 } else { 846 });
        }
        845 => {
            let _ = ((l.n.wrapping_add(0_i64)), (l.v392.wrapping_add(0_i64)));
            let _ = (0_i64, 0_i64);
            let _ = sub_3e9880(&[0_i64]);
            return Some(846);
        }
        846 => {
            l.v3 = (l.v354 as u64);
            l.v95 = (3_i64 as u64);
            return Some(if (l.v393 != 0_i64) { 847 } else { 848 });
        }
        847 => {
            let _ = free(&[l.srcf]);
            return Some(848);
        }
        848 => {
            l.v418 = l.v362;
            l.v417 = (l.v223 as u64);
            l.v94 = l.v366;
            return Some(857);
        }
        849 => {
            let _ = ((l.v392.wrapping_add(0_i64)), l.v396);
            let _ = (0_i64, 0_i64);
            let _ = sub_3e9880(&[0_i64]);
            l.v94 = l.v366;
            l.v95 = (3_i64 as u64);
            return Some(850);
        }
        850 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 851 } else { 852 });
        }
        851 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(852);
        }
        852 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 853 } else { 854 });
        }
        853 => {
            let _ = free(&[(l.v3 as i64)]);
            return Some(854);
        }
        854 => {
            l.v117 = -1_i64;
            return Some(if (l.v393 != 0_i64) { 855 } else { 856 });
        }
        855 => {
            let _ = free(&[l.srcf]);
            return Some(856);
        }
        856 => {
            l.v3 = (l.v354 as u64);
            return Some(857);
        }
        857 => {
            return Some(859);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v118 = ((l.v3 as i64).wrapping_add(89208_i64));
            return Some(if (l.v118 != -1_i64) { 861 } else { 864 });
        }
        861 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add((l.v3 as i64))));
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_3e8a00(&[0_i64, l.v118, ((l.v3 as i64).wrapping_add(89216_i64)), 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 862 } else { 863 });
        }
        862 => {
            let _ = sub_3e9880(&[0_i64]);
            return Some(863);
        }
        863 => {
            let _ = sub_28cec0(&[((l.v3 as i64).wrapping_add(89208_i64)), ((l.v3 as i64).wrapping_add(89216_i64))]);
            l.v95 = (3_i64 as u64);
            return Some(864);
        }
        864 => {
            let _ = (((l.v3 as i64).wrapping_add(89208_i64)), l.v117);
            let _ = (((l.v3 as i64).wrapping_add(89216_i64)), l.v418);
            let _ = ((0_i64.wrapping_add((l.v3 as i64))), (l.v417 as i64));
            return Some(483);
        }
        865 => {
            return Some(866);
        }
        866 => {
            l.v142 = (l.ptr.wrapping_add(1_i64));
            l.v143 = (l.size.wrapping_add(0_i64));
            let _ = (0_i64, l.size);
            return Some(if (0_i64 < 3_i64) { 867 } else { 871 });
        }
        867 => {
            return Some(if (0_i64 != 2_i64) { 868 } else { 870 });
        }
        868 => {
            return Some(877);
        }
        869 => {
            return Some(870);
        }
        870 => {
            return Some(883);
        }
        871 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 3_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 2448131358721_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 872 } else { 873 });
        }
        872 => {
            let _ = (0_i64, 0_i64);
            return Some(873);
        }
        873 => {
            l.v145 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 874 } else { 875 });
        }
        874 => {
            l.v145 = 0_i64;
            return Some(875);
        }
        875 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v145, 0_i64]); 0_i64 });
            return Some(if (0_i64 != 2_i64) { 876 } else { 882 });
        }
        876 => {
            return Some(877);
        }
        877 => {
            let _ = sub_1aacf0(&[]);
            return Some(if (0_i64 != 0_i64) { 878 } else { 880 });
        }
        878 => {
            return Some(885);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part22(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a68d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c80a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a03b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cbac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2de080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75f530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_760130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(892);
        }
        881 => {
            return Some(882);
        }
        882 => {
            return Some(883);
        }
        883 => {
            return Some(if (0_i64 != 0_i64) { 884 } else { 891 });
        }
        884 => {
            return Some(885);
        }
        885 => {
            return Some(if (l.v142 == 0_i64) { 886 } else { 888 });
        }
        886 => {
            return Some(898);
        }
        887 => {
            return Some(888);
        }
        888 => {
            return Some(889);
        }
        889 => {
            let _ = free(&[l.v143]);
            return Some(898);
        }
        890 => {
            return Some(891);
        }
        891 => {
            return Some(892);
        }
        892 => {
            l.v146 = (0_i64 as u128);
            return Some(if (0_i64 != 0_i64) { 893 } else { 894 });
        }
        893 => {
            l.v230 = (0_i64.wrapping_add(1_i64));
            l.v231 = (0_i64.wrapping_add(0_i64));
            let _ = sub_19a68d(&[]);
            l.v232 = l.v230;
            l.v94 = l.v366;
            l.v146 = (__PAIR128__(&[l.v232, l.v231]) as u128);
            return Some(894);
        }
        894 => {
            let _ = ({ let _ = 0_i64; ({ let _ = (l.v146 as i64); ((l.v146 as i64).wrapping_add(1_i64)) }) });
            return Some(if (l.v142 != 0_i64) { 895 } else { 897 });
        }
        895 => {
            return Some(889);
        }
        896 => {
            return Some(897);
        }
        897 => {
            return Some(898);
        }
        898 => {
            l.v95 = (3_i64 as u64);
            return Some(685);
        }
        899 => {
            return Some(900);
        }
        900 => {
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add((l.v3 as i64))), ((l.v3 as i64).wrapping_add(88800_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), -2_i64);
            let _ = sub_2de080(&[(l.v3 as i64), 0_i64, 0_i64]);
            let _ = sub_2a03b0(&[l.ptr]);
            return Some(554);
        }
        901 => {
            return Some(902);
        }
        902 => {
            l.v155 = (l.ptr.wrapping_add(1_i64));
            l.v136 = (l.size.wrapping_add(0_i64));
            l.v156 = ((l.size.wrapping_add(1_i64)) as u64);
            let _ = sub_75f530(&[0_i64, (l.size.wrapping_add(0_i64)), (l.size.wrapping_add(1_i64)), (0_i64.wrapping_add((l.v3 as i64))), ((l.v3 as i64).wrapping_add(88800_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 903 } else { 905 });
        }
        903 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), -2_i64);
            l.v240 = 0_i64;
            return Some(551);
        }
        904 => {
            return Some(905);
        }
        905 => {
            let _ = sub_760130(&[l.v136, (l.v156 as i64)]);
            return Some(if (l.v155 != 0_i64) { 906 } else { 908 });
        }
        906 => {
            return Some(907);
        }
        907 => {
            let _ = free(&[l.v136]);
            return Some(908);
        }
        908 => {
            return Some(898);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(if (0_i64 > 2_i64) { 911 } else { 916 });
        }
        911 => {
            let _ = ((l.n.wrapping_add(2_i64)), 3_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            l.v424 = (_mm_shuffle_pd(&[0_i64, 0_i64, 2_i64]) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 6176162971649_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 912 } else { 913 });
        }
        912 => {
            let _ = (0_i64, 0_i64);
            return Some(913);
        }
        913 => {
            l.v141 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 914 } else { 915 });
        }
        914 => {
            l.v141 = 0_i64;
            return Some(915);
        }
        915 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v141, 0_i64]); 0_i64 });
            return Some(916);
        }
        916 => {
            let _ = sub_2cbac0(&[(l.v3 as i64), l.v88]);
            let _ = sub_1c80a50(&[l.v398]);
            return Some(483);
        }
        917 => {
            return Some(918);
        }
        918 => {
            return Some(if (DWORD2(&[(l.v390 as i64)]) == 103_i64) { 919 } else { 955 });
        }
        919 => {
            return Some(if ((l.size.wrapping_add(1_i64)) != 0_i64) { 920 } else { 948 });
        }
        _ => None,
    }
}

// split-helper 24/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part23(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a0310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_737680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v157 = (l.size.wrapping_add(0_i64));
            return Some(if (((l.size.wrapping_add(0_i64)) == ((3.0_f64).to_bits() as i64)) || ((l.size.wrapping_add(0_i64)) == ((4.0_f64).to_bits() as i64))) { 921 } else { 947 });
        }
        921 => {
            l.srcc = (l.ptr.wrapping_add(1_i64));
            l.v180 = (l.v389.wrapping_add(0_i64));
            l.v181 = (l.v389.wrapping_add(1_i64));
            l.v182 = (l.v390 as i64);
            return Some(if ((l.v390 as i64) != 0_i64) { 922 } else { 941 });
        }
        922 => {
            l.v412 = (l.v389.wrapping_add(1_i64));
            l.v183 = ((l.v389.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v184 = ((l.v389.wrapping_add(1_i64)).wrapping_add(2_i64));
            return Some(if ((l.v184 != 0_i64) && (l.v183 == 47_i64)) { 923 } else { 926 });
        }
        923 => {
            let _ = sub_737680(&[0_i64, (0_i64.wrapping_add(l.v354)), (l.v354.wrapping_add(88800_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.n.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v412);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.v399, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 924 } else { 925 });
        }
        924 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(925);
        }
        925 => {
            let _ = sub_2a0310(&[0_i64]);
            return Some(927);
        }
        926 => {
            let _ = sub_30da80(&[l.v399, l.v183, l.v184]);
            return Some(927);
        }
        927 => {
            return Some(if (l.v410 != 0_i64) { 928 } else { 929 });
        }
        928 => {
            let _ = free(&[(0_i64.wrapping_add(l.v354))]);
            return Some(929);
        }
        929 => {
            let _ = qmemcpy(&[l.v410, l.v399, 24_i64]);
            return Some(if (0_i64 <= 2_i64) { 930 } else { 931 });
        }
        930 => {
            l.v187 = (l.v181.wrapping_add(1_i64));
            return Some(936);
        }
        931 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v410);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 3_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 6257767350273_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 932 } else { 933 });
        }
        932 => {
            let _ = (0_i64, 0_i64);
            return Some(933);
        }
        933 => {
            l.v186 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 934 } else { 935 });
        }
        934 => {
            l.v186 = 0_i64;
            return Some(935);
        }
        935 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v186, 0_i64]); 0_i64 });
            l.v187 = (l.v181.wrapping_add(1_i64));
            return Some(936);
        }
        936 => {
            return Some(937);
        }
        937 => {
            return Some(if ((l.v187.wrapping_sub(1_i64)) != 0_i64) { 938 } else { 939 });
        }
        938 => {
            return Some(939);
        }
        939 => {
            l.v187 = (l.v187 as i64).wrapping_add(3_i64);
            l.v182 = (l.v182 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v182 != 0_i64) { 937 } else { 940 });
        }
        940 => {
            return Some(941);
        }
        941 => {
            return Some(if (l.v180 != 0_i64) { 942 } else { 943 });
        }
        942 => {
            let _ = free(&[l.v181]);
            return Some(943);
        }
        943 => {
            l.v3 = (l.v354 as u64);
            l.v95 = (3_i64 as u64);
            return Some(if (l.srcc != 0_i64) { 944 } else { 945 });
        }
        944 => {
            let _ = free(&[l.v157]);
            return Some(945);
        }
        945 => {
            l.v94 = l.v366;
            return Some(685);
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
            return Some(if ((l.ptr.wrapping_add(1_i64)) == 0_i64) { 950 } else { 952 });
        }
        950 => {
            return Some(967);
        }
        951 => {
            return Some(952);
        }
        952 => {
            l.v103 = (l.size.wrapping_add(0_i64));
            return Some(953);
        }
        953 => {
            let _ = free(&[l.v103]);
            return Some(967);
        }
        954 => {
            return Some(955);
        }
        955 => {
            return Some(if (DWORD2(&[(l.v390 as i64)]) != 111_i64) { 956 } else { 958 });
        }
        956 => {
            return Some(949);
        }
        957 => {
            return Some(958);
        }
        958 => {
            l.v103 = (l.size.wrapping_add(0_i64));
            return Some(if ((l.size.wrapping_add(1_i64)) != 0_i64) { 959 } else { 960 });
        }
        959 => {
            let _ = (((l.v104 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            l.v105 = (((((_mm_cmpeq_sd(&[(l.size.wrapping_add(0_i64)), (l.v104 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
            return Some(961);
        }
        _ => None,
    }
}

// split-helper 25/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part24(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2a8c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5ffb00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            l.v105 = (0_i64 as i8);
            return Some(961);
        }
        961 => {
            l.v164 = (l.ptr.wrapping_add(1_i64));
            let _ = (((l.v3 as i64).wrapping_add(88904_i64)), (l.v105 as i64));
            let _ = (((l.v3 as i64).wrapping_add(88856_i64)), 0_i64);
            l.v165 = ((l.v3 as i64).wrapping_add(89328_i64));
            l.v166 = (l.v165.wrapping_add(16_i64));
            return Some(if (l.v165 == 0_i64) { 962 } else { 963 });
        }
        962 => {
            l.v166 = 0_i64;
            return Some(963);
        }
        963 => {
            let _ = sub_5ffb00(&[l.v433, l.v166, ((l.v3 as i64).wrapping_add(89364_i64))]);
            return Some(if (l.v164 != 0_i64) { 964 } else { 966 });
        }
        964 => {
            return Some(953);
        }
        965 => {
            return Some(966);
        }
        966 => {
            return Some(967);
        }
        967 => {
            l.v136 = (l.v389.wrapping_add(1_i64));
            l.v167 = (l.v390 as i64);
            return Some(if ((l.v390 as i64) != 0_i64) { 968 } else { 973 });
        }
        968 => {
            l.v168 = ((l.v389.wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(969);
        }
        969 => {
            return Some(if ((l.v168.wrapping_sub(1_i64)) != 0_i64) { 970 } else { 971 });
        }
        970 => {
            return Some(971);
        }
        971 => {
            l.v168 = (l.v168 as i64).wrapping_add(3_i64);
            l.v167 = (l.v167 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v167 != 0_i64) { 969 } else { 972 });
        }
        972 => {
            return Some(973);
        }
        973 => {
            return Some(if ((l.v389.wrapping_add(0_i64)) != 0_i64) { 974 } else { 976 });
        }
        974 => {
            return Some(907);
        }
        975 => {
            return Some(976);
        }
        976 => {
            return Some(898);
        }
        977 => {
            return Some(978);
        }
        978 => {
            return Some(392);
        }
        979 => {
            return Some(980);
        }
        980 => {
            return Some(985);
        }
        981 => {
            return Some(if ((l.v43 as i64) >= l.v422) { 982 } else { 984 });
        }
        982 => {
            l.v48 = (l.v422.wrapping_shr((32_i64 as u32)));
            return Some(266);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(985);
        }
        985 => {
            let _ = sub_2a8c10(&[0_i64]);
            l.v3 = (l.v354 as u64);
            l.v41 = 2_i64;
            return Some(270);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(988);
        }
        988 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v51 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(989);
        }
        989 => {
            return Some(990);
        }
        990 => {
            l.v51 = ((sub_220540(&[l.v49]) ^ 1_i64) as i8);
            return Some(if (0_i64 == 0_i64) { 991 } else { 993 });
        }
        991 => {
            return Some(138);
        }
        992 => {
            return Some(993);
        }
        993 => {
            return Some(988);
        }
        994 => {
            return Some(995);
        }
        995 => {
            return Some(996);
        }
        996 => {
            let _ = ((l.v57 as i64), sub_b68380(&[l.v49]));
            return Some(160);
        }
        997 => {
            return Some(998);
        }
        998 => {
            l.v28 = sub_18308d0(&[1_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v28);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v29 as i64));
            l.v30 = ((0_i64.wrapping_add((l.v3 as i64))) as u64);
            return Some(if ((l.v30 as i64) == 0_i64) { 999 } else { 1001 });
        }
        999 => {
            l.v30 = (0_i64 as u64);
            return Some(1031);
        }
        _ => None,
    }
}

// split-helper 26/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part25(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c6f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c80a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            l.v365 = ((l.v29 as i64) as i32);
            let _ = ((l.v397 as i64), l.v28);
            l.v31 = ((l.v3 as i64).wrapping_add(89288_i64));
            l.v32 = 16_i64;
            l.v33 = (0_i64 as u64);
            return Some(1002);
        }
        1002 => {
            l.v34 = ((l.v31.wrapping_add((l.v32.wrapping_sub(8_i64)))) as i32);
            let _ = ((l.v400 as i64), (l.v31.wrapping_add((l.v32.wrapping_sub(16_i64)))));
            let _ = (DWORD2(&[(l.v400 as i64)]), (l.v34 as i64));
            let _ = sub_18307c0(&[0_i64, 0_i64, (l.v400 as i64)]);
            l.v35 = (((l.v33 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((0_i64.wrapping_add(0_i64)) == 0_i64) && ((0_i64.wrapping_add(1_i64)) >= 0_i64)) { 1003 } else { 1025 });
        }
        1003 => {
            return Some(if ((l.v35 as i64) < (l.v30 as i64)) { 1004 } else { 1009 });
        }
        1004 => {
            l.v36 = (16_i64.wrapping_mul((l.v30 as i64)));
            return Some(1005);
        }
        1005 => {
            l.v47 = ((l.v31.wrapping_add((l.v32.wrapping_add(8_i64)))) as i32);
            let _ = ((l.v400 as i64), (l.v31.wrapping_add(l.v32)));
            let _ = (DWORD2(&[(l.v400 as i64)]), (l.v47 as i64));
            let _ = sub_18307c0(&[0_i64, 0_i64, (l.v400 as i64)]);
            return Some(if (((0_i64.wrapping_add(0_i64)) != 0_i64) || ((0_i64.wrapping_add(1_i64)) <= 0_i64)) { 1006 } else { 1007 });
        }
        1006 => {
            let _ = ((l.v31.wrapping_add((16_i64.wrapping_mul(0_i64)))), (l.v31.wrapping_add(l.v32)));
            return Some(1007);
        }
        1007 => {
            l.v32 = (l.v32 as i64).wrapping_add(16_i64);
            return Some(if (l.v36 != l.v32) { 1005 } else { 1008 });
        }
        1008 => {
            return Some(1009);
        }
        1009 => {
            l.v3 = (l.v354 as u64);
            let _ = ((0_i64.wrapping_add(l.v354)), (l.v33 as i64));
            l.v30 = ((l.v33 as i64) as u64);
            return Some(if ((l.v33 as i64) <= 2_i64) { 1010 } else { 1012 });
        }
        1010 => {
            return Some(1030);
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            return Some(1013);
        }
        1013 => {
            l.v37 = (l.v398.wrapping_add(7_i64));
            return Some(if (l.v398 == 0_i64) { 1014 } else { 1015 });
        }
        1014 => {
            l.v37 = (l.v398.wrapping_add(16_i64));
            return Some(1015);
        }
        1015 => {
            return Some(if (l.v37 == 0_i64) { 1016 } else { 1023 });
        }
        1016 => {
            return Some(if (0_i64 != 0_i64) { 1017 } else { 1022 });
        }
        1017 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), ((l.v30 as i64).wrapping_add(1_i64)));
            let _ = ((l.v400 as i64), l.ptr);
            let _ = (((l.v400 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(2_i64)), 1_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), (l.v400 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 5188320493569_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1018 } else { 1019 });
        }
        1018 => {
            let _ = (0_i64, 0_i64);
            return Some(1019);
        }
        1019 => {
            l.v39 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1020 } else { 1021 });
        }
        1020 => {
            l.v39 = 0_i64;
            return Some(1021);
        }
        1021 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v39, 0_i64]); 0_i64 });
            return Some(1022);
        }
        1022 => {
            let _ = sub_1c80a50(&[l.v398]);
            return Some(1023);
        }
        1023 => {
            return None;
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            l.v32 = (l.v32 as i64).wrapping_add(16_i64);
            l.v33 = (l.v33 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v30 as i64) != (l.v35 as i64)) { 1002 } else { 1026 });
        }
        1026 => {
            l.v3 = (l.v354 as u64);
            return Some(if ((l.v30 as i64) > 2_i64) { 1027 } else { 1029 });
        }
        1027 => {
            return Some(1013);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return Some(1030);
        }
        1030 => {
            l.v28 = (l.v397 as i64);
            l.v29 = ((l.v365 as i64) as i32);
            return Some(1031);
        }
        1031 => {
            return Some(if ((l.v30 as i64) == ((l.v3 as i64).wrapping_add(89280_i64))) { 1032 } else { 1033 });
        }
        1032 => {
            l.v254 = l.v28;
            l.v255 = ((l.v29 as i64) as i32);
            let _ = sub_16c6f0(&[((l.v3 as i64).wrapping_add(89280_i64))]);
            l.v29 = ((l.v255 as i64) as i32);
            l.v28 = l.v254;
            return Some(1033);
        }
        1033 => {
            l.v241 = ((l.v3 as i64).wrapping_add(89288_i64));
            l.v242 = (16_i64.wrapping_mul((l.v30 as i64)));
            let _ = ((l.v241.wrapping_add(l.v242)), l.v28);
            let _ = ((l.v241.wrapping_add((l.v242.wrapping_add(8_i64)))), (l.v29 as i64));
            let _ = ((0_i64.wrapping_add((l.v3 as i64))), ((l.v30 as i64).wrapping_add(1_i64)));
            l.v243 = ((l.v3 as i64).wrapping_add(89328_i64));
            return Some(if (l.v243 != 0_i64) { 1034 } else { 1077 });
        }
        1034 => {
            return Some(if (_InterlockedIncrement64(&[l.v243]) > 0_i64) { 1035 } else { 1075 });
        }
        1035 => {
            l.v244 = l.v398;
            return Some(if (0_i64 > 1_i64) { 1036 } else { 1041 });
        }
        1036 => {
            let _ = ((l.n.wrapping_add(2_i64)), 2_i64);
            l.v422 = 0_i64;
            let _ = ((l.v423 as i64), 14_i64);
            let _ = (((l.v424 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v424 as i64).wrapping_add(1_i64)), 107_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.n.wrapping_add(0_i64)), 33683462_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 27_i64);
            let _ = (((l.v423 as i64).wrapping_add(1_i64)), 5218385264641_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1037 } else { 1038 });
        }
        1037 => {
            let _ = (0_i64, 0_i64);
            return Some(1038);
        }
        1038 => {
            l.v246 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1039 } else { 1040 });
        }
        1039 => {
            l.v246 = 0_i64;
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/27 | addr=0x2e0440 | source=crates/kr-app/src/native.rs:1632 | blocks=1040..1078
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2e0440_part26(l: &mut Locals2E0440, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c80a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_29f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2de080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2e50d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2f1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v246, 0_i64]); 0_i64 });
            return Some(1041);
        }
        1041 => {
            let _ = _InterlockedIncrement64(&[0_i64]);
            let _ = memcpy(&[0_i64, l.v385, 1056_i64]);
            let _ = (l.v385, -2_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -2_i64) { 1042 } else { 1043 });
        }
        1042 => {
            let _ = sub_29f8f0(&[0_i64]);
            return Some(1043);
        }
        1043 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_2e50d0(&[0_i64, (l.v3 as i64), l.v244, l.v243]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 1044 } else { 1054 });
        }
        1044 => {
            let _ = ((l.size.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (l.ptr, (0_i64.wrapping_add(1_i64)));
            return Some(if (0_i64 != 0_i64) { 1045 } else { 1050 });
        }
        1045 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v403 = 1_i64;
            l.v404 = 0_i64;
            l.v405 = 14_i64;
            l.v407 = 0_i64;
            l.p_dest = 0_i64;
            let _ = ((l.v400 as i64), 0_i64);
            let _ = (((l.v400 as i64).wrapping_add(1_i64)), 0_i64);
            l.v401 = (14_i64 as i128);
            let _ = ((l.v402 as i64), 33683462_i64);
            let _ = (((l.v402 as i64).wrapping_add(1_i64)), 27_i64);
            l.v406 = 5265629904897_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1046 } else { 1047 });
        }
        1046 => {
            let _ = (0_i64, 0_i64);
            return Some(1047);
        }
        1047 => {
            l.v248 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1048 } else { 1049 });
        }
        1048 => {
            l.v248 = 0_i64;
            return Some(1049);
        }
        1049 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v248, (l.v400 as i64)]); 0_i64 });
            return Some(1050);
        }
        1050 => {
            let _ = sub_1c80a50(&[l.v244]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 1051 } else { 1052 });
        }
        1051 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(1052);
        }
        1052 => {
            return Some(1070);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            l.v95 = (((l.v3 as i64).wrapping_add(88800_i64)) as u64);
            return Some(if ((l.v95 as i64) != 0_i64) { 1055 } else { 1062 });
        }
        1055 => {
            l.v249 = (0_i64.wrapping_add((l.v3 as i64)));
            l.v250 = malloc(&[((l.v3 as i64).wrapping_add(88800_i64))]);
            return Some(if (l.v250 != 0_i64) { 1056 } else { 1058 });
        }
        1056 => {
            l.v251 = l.v250;
            let _ = memcpy(&[l.v250, l.v249, (l.v95 as i64)]);
            return Some(1063);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            return Some(1059);
        }
        1059 => {
            let _ = sub_16c973(&[1_i64, (l.v95 as i64)]);
            return Some(1060);
        }
        1060 => {
            let _ = sub_16c973(&[1_i64, (l.v3 as i64)]);
            return Some(1061);
        }
        1061 => {
            let _ = sub_16c973(&[4_i64, (l.v95 as i64)]);
            let _ = sub_2e50d0(&[l.v352, l.v353, l.v350, l.v351]);
            return Some(1073);
        }
        1062 => {
            l.v251 = (0_i64.wrapping_add(1_i64));
            return Some(1063);
        }
        1063 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v95 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v251);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v95 as i64));
            let _ = sub_2de080(&[(l.v3 as i64), l.ptr, 0_i64]);
            return Some(if (0_i64 >= 3_i64) { 1064 } else { 1069 });
        }
        1064 => {
            l.v403 = 3_i64;
            l.v404 = 0_i64;
            l.v405 = 14_i64;
            l.v407 = 0_i64;
            l.p_dest = (0_i64.wrapping_add(2_i64));
            let _ = ((l.v400 as i64), 0_i64);
            let _ = (((l.v400 as i64).wrapping_add(1_i64)), 0_i64);
            l.v401 = (14_i64 as i128);
            let _ = ((l.v402 as i64), 33683462_i64);
            let _ = (((l.v402 as i64).wrapping_add(1_i64)), 27_i64);
            l.v406 = 5252745003009_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1065 } else { 1066 });
        }
        1065 => {
            let _ = (0_i64, 0_i64);
            return Some(1066);
        }
        1066 => {
            l.v253 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1067 } else { 1068 });
        }
        1067 => {
            l.v253 = 0_i64;
            return Some(1068);
        }
        1068 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v253, (l.v400 as i64)]); 0_i64 });
            return Some(1069);
        }
        1069 => {
            return Some(1070);
        }
        1070 => {
            return Some(if (_InterlockedDecrement64(&[l.v243]) == 0_i64) { 1071 } else { 1072 });
        }
        1071 => {
            let _ = sub_2f1ad0(&[l.v243]);
            return Some(1072);
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            return None;
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            let _ = BUG(&[]);
            return Some(1077);
        }
        1077 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2e0440 | size=19591B | source=crates/kr-app/src/native.rs:1632
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2e0440(mut a1: u64, mut a2: i64) {
    let mut l = Locals2E0440 {
        a1,
        a2,
        n: 0_i64,
        p_dest: 0_i64,
        ptr: 0_i64,
        size: 0_i64,
        src: 0.0_f32,
        srca: 0.0_f64,
        srcb: 0_i64,
        srcc: 0_i64,
        srcd: 0_i64,
        srce: 0.0_f64,
        srcf: 0_i64,
        srcg: 0.0_f64,
        srch: 0_i64,
        srci: 0.0_f64,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_i8,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i128,
        v105: 0_i8,
        v106: 0_i64,
        v107: 0_u8,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_u64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_u8,
        v12: 0_u64,
        v120: 0.0_f32,
        v121: 0.0_f32,
        v122: 0_i32,
        v123: 0.0_f32,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0.0_f64,
        v128: 0.0_f64,
        v129: 0_i64,
        v13: 0_i8,
        v130: 0_i64,
        v131: 0_i8,
        v132: 0_u32,
        v133: 0_u32,
        v134: 0.0_f32,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_u64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v145: 0_i64,
        v146: 0_u128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u64,
        v150: 0_u64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i32,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0.0_f64,
        v172: 0_i8,
        v173: 0.0_f64,
        v174: 0.0_f64,
        v175: 0_i32,
        v176: 0_i64,
        v177: 0_i32,
        v178: 0_i8,
        v179: 0_i64,
        v18: 0_i32,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i32,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_u64,
        v196: 0_i64,
        v197: 0_u64,
        v198: 0_i64,
        v199: 0_u64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i32,
        v204: 0_u32,
        v205: 0_i64,
        v206: 0_i128,
        v207: 0_i64,
        v208: 0_u64,
        v209: 0_u64,
        v21: 0_u32,
        v210: 0_i64,
        v211: 0_u64,
        v212: 0_u64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_u64,
        v216: 0.0_f32,
        v217: 0_i128,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_u32,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_u64,
        v228: 0_u64,
        v229: 0_i32,
        v23: 0_u32,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i8,
        v236: 0_i64,
        v237: 0_i8,
        v238: 0_i8,
        v239: 0_i64,
        v24: 0.0_f64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v246: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_u64,
        v250: 0_i64,
        v251: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i32,
        v256: 0_u64,
        v257: 0_u64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_u64,
        v260: 0_i64,
        v261: 0.0_f64,
        v262: 0_i64,
        v263: 0_u64,
        v264: 0_u32,
        v265: 0_u32,
        v266: 0_i64,
        v267: 0_u32,
        v268: 0_i64,
        v269: 0_u32,
        v27: 0_u64,
        v270: 0.0_f64,
        v271: 0_i128,
        v272: 0_i64,
        v273: 0_i32,
        v274: 0_i32,
        v275: 0_i64,
        v276: 0_i32,
        v277: 0_i64,
        v278: 0_i64,
        v279: false,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_u32,
        v283: 0_u32,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v288: 0_i64,
        v29: 0_i32,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0.0_f64,
        v293: 0.0_f64,
        v294: 0_i128,
        v295: 0_i128,
        v296: 0.0_f64,
        v297: 0_i128,
        v298: 0.0_f64,
        v299: 0.0_f64,
        v3: 0_u64,
        v30: 0_u64,
        v300: 0.0_f64,
        v301: 0_i64,
        v302: 0.0_f64,
        v303: 0_i128,
        v304: 0.0_f64,
        v305: 0.0_f64,
        v306: 0.0_f64,
        v307: 0.0_f64,
        v308: 0.0_f64,
        v309: 0_u64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_u64,
        v316: 0_u64,
        v317: 0_i32,
        v318: 0_u64,
        v319: 0_u64,
        v32: 0_i64,
        v320: 0.0_f64,
        v321: 0_i64,
        v322: 0_i32,
        v323: 0.0_f32,
        v324: 0.0_f64,
        v325: 0_u32,
        v326: 0_u32,
        v327: 0.0_f64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_u64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0.0_f64,
        v334: 0_i32,
        v335: 0_i64,
        v336: 0.0_f64,
        v337: 0_i128,
        v338: 0.0_f64,
        v339: 0.0_f64,
        v34: 0_i32,
        v341: 0_i64,
        v342: 0_i128,
        v343: 0_i64,
        v344: 0_i8,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i8,
        v348: 0_i64,
        v349: 0_i8,
        v35: 0_u64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0.0_f32,
        v356: 0_i8,
        v357: 0_u64,
        v358: 0_i64,
        v359: 0.0_f64,
        v36: 0_i64,
        v360: 0.0_f64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0.0_f64,
        v364: 0.0_f64,
        v365: 0_i32,
        v366: 0_i64,
        v367: 0.0_f64,
        v37: 0_i64,
        v378: 0.0_f32,
        v379: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0.0_f64,
        v385: 0_i64,
        v386: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i128,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0.0_f64,
        v396: 0_i64,
        v397: 0_i128,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_u32,
        v40: 0_i64,
        v400: 0_i128,
        v401: 0_i128,
        v402: 0_i128,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v409: 0_u64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0.0_f64,
        v412: 0_i64,
        v413: 0_i32,
        v414: 0_i128,
        v415: 0_i128,
        v416: 0_i64,
        v417: 0_u64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v422: 0_i64,
        v423: 0_i128,
        v424: 0_i128,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_u32,
        v431: 0_i64,
        v432: 0_u64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i128,
        v437: 0_i128,
        v438: 0_i64,
        v439: 0_i128,
        v44: 0_u32,
        v440: 0_i128,
        v441: 0_i128,
        v45: 0_u32,
        v46: 0_i128,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i8,
        v51: 0_i8,
        v52: 0.0_f64,
        v53: 0_i8,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i128,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v62: 0_i64,
        v63: 0_i32,
        v64: 0_i64,
        v65: 0_u32,
        v66: 0_u32,
        v67: 0_u64,
        v68: 0_u32,
        v69: 0_u32,
        v7: 0_u32,
        v70: 0_i64,
        v71: 0_u32,
        v72: 0_i64,
        v73: 0_i32,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i8,
        v77: 0_i64,
        v78: 0_i8,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i8,
        v82: 0_i8,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i8,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_u64,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: false,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2e0440_part0(&mut l, _pc),
            1 => sub_2e0440_part1(&mut l, _pc),
            2 => sub_2e0440_part2(&mut l, _pc),
            3 => sub_2e0440_part3(&mut l, _pc),
            4 => sub_2e0440_part4(&mut l, _pc),
            5 => sub_2e0440_part5(&mut l, _pc),
            6 => sub_2e0440_part6(&mut l, _pc),
            7 => sub_2e0440_part7(&mut l, _pc),
            8 => sub_2e0440_part8(&mut l, _pc),
            9 => sub_2e0440_part9(&mut l, _pc),
            10 => sub_2e0440_part10(&mut l, _pc),
            11 => sub_2e0440_part11(&mut l, _pc),
            12 => sub_2e0440_part12(&mut l, _pc),
            13 => sub_2e0440_part13(&mut l, _pc),
            14 => sub_2e0440_part14(&mut l, _pc),
            15 => sub_2e0440_part15(&mut l, _pc),
            16 => sub_2e0440_part16(&mut l, _pc),
            17 => sub_2e0440_part17(&mut l, _pc),
            18 => sub_2e0440_part18(&mut l, _pc),
            19 => sub_2e0440_part19(&mut l, _pc),
            20 => sub_2e0440_part20(&mut l, _pc),
            21 => sub_2e0440_part21(&mut l, _pc),
            22 => sub_2e0440_part22(&mut l, _pc),
            23 => sub_2e0440_part23(&mut l, _pc),
            24 => sub_2e0440_part24(&mut l, _pc),
            25 => sub_2e0440_part25(&mut l, _pc),
            26 => sub_2e0440_part26(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
