// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/avatars/world_fx.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=1216 | chunks=31
#[allow(dead_code)]
struct Locals7298C0 {
    a1: u64,
    a2: i64,
    a3: u64,
    a4: i64,
    dest: i128,
    i: i64,
    ii: i64,
    j: i64,
    jj: i64,
    k: i64,
    kk: i64,
    m: i64,
    n: i64,
    ptr: i8,
    ptra: i8,
    ptrb: i64,
    ptrc: i32,
    s2: i64,
    s2a: i64,
    s2b: i64,
    s2c: u64,
    s2d: i64,
    s2e: i64,
    s2f: u64,
    s2g: i64,
    s2h: i32,
    s2i: i64,
    s2j: u32,
    s2k: f64,
    s2l: u32,
    s2m: i64,
    s2n: i64,
    s2o: i64,
    s2p: i128,
    s2q: f32,
    si128: i128,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i8,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i8,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i8,
    v111: u64,
    v112: i64,
    v113: i8,
    v114: i8,
    v115: i64,
    v118: u64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: u64,
    v122: i128,
    v123: i128,
    v124: i64,
    v125: i64,
    v126: i8,
    v127: u64,
    v128: u64,
    v129: i128,
    v13: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i128,
    v137: i64,
    v138: i128,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: u64,
    v144: i128,
    v145: i128,
    v147: u64,
    v148: i128,
    v15: u64,
    v150: i64,
    v151: i64,
    v152: u64,
    v153: u64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i8,
    v158: f32,
    v159: f64,
    v160: i64,
    v161: i32,
    v162: i32,
    v163: i16,
    v164: u64,
    v166: i64,
    v167: i64,
    v168: i128,
    v169: i128,
    v17: i64,
    v170: u64,
    v171: i128,
    v173: i64,
    v174: i64,
    v175: u64,
    v176: i64,
    v177: i64,
    v178: i128,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: u64,
    v186: bool,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i128,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i8,
    v194: i8,
    v195: i8,
    v196: i32,
    v197: i32,
    v198: i16,
    v199: i64,
    v20: i128,
    v200: i64,
    v201: u64,
    v203: i64,
    v204: i64,
    v205: i128,
    v206: i128,
    v208: u64,
    v209: i128,
    v21: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: u64,
    v218: i64,
    v219: i32,
    v22: u64,
    v220: i32,
    v221: u64,
    v222: u64,
    v224: i128,
    v225: i128,
    v227: u64,
    v228: i128,
    v23: i128,
    v230: i64,
    v231: i64,
    v232: u64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v238: u64,
    v239: i64,
    v240: u64,
    v241: i64,
    v242: i32,
    v243: u64,
    v244: i64,
    v245: i8,
    v246: i64,
    v247: u64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: u64,
    v254: u64,
    v255: i64,
    v256: i64,
    v257: i8,
    v258: u64,
    v259: u64,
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
    v276: i32,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: u64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: u64,
    v286: i64,
    v287: u64,
    v288: i128,
    v29: u64,
    v290: i32,
    v291: u64,
    v292: i128,
    v293: i64,
    v296: u64,
    v297: i64,
    v298: i64,
    v299: i128,
    v30: i64,
    v300: bool,
    v301: i8,
    v302: i64,
    v303: i128,
    v304: u64,
    v305: u64,
    v306: i64,
    v307: u64,
    v308: i64,
    v309: u64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i128,
    v315: u64,
    v316: i128,
    v318: i64,
    v319: i32,
    v32: i64,
    v320: i128,
    v321: i64,
    v322: u16,
    v325: i8,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i32,
    v33: u64,
    v330: f64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: u64,
    v336: i64,
    v337: i64,
    v338: u64,
    v339: i64,
    v34: u64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: u64,
    v349: i64,
    v35: u64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: u64,
    v358: u64,
    v359: u64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i128,
    v363: i32,
    v364: i64,
    v365: i128,
    v366: i128,
    v367: i64,
    v368: i64,
    v369: i32,
    v37: i64,
    v370: i32,
    v371: i64,
    v372: i32,
    v373: i64,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: u64,
    v380: u32,
    v381: i32,
    v382: bool,
    v383: i64,
    v384: i64,
    v385: u64,
    v386: i64,
    v387: i64,
    v388: i32,
    v389: i32,
    v39: f32,
    v390: i32,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: u64,
    v399: i64,
    v4: u64,
    v40: i64,
    v400: i32,
    v401: f64,
    v402: i64,
    v403: i64,
    v404: i32,
    v405: f64,
    v406: i128,
    v407: i128,
    v408: f64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: f32,
    v414: i128,
    v415: i128,
    v416: i64,
    v417: f32,
    v418: i128,
    v419: f32,
    v42: u64,
    v420: u64,
    v421: u64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: u32,
    v428: i64,
    v429: i64,
    v43: u64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: f64,
    v434: f64,
    v435: f64,
    v436: i64,
    v437: i64,
    v438: u32,
    v439: u32,
    v44: i64,
    v440: i64,
    v441: u32,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: i64,
    v447: f64,
    v448: f64,
    v449: f64,
    v45: i64,
    v450: i64,
    v451: i64,
    v452: i32,
    v453: i64,
    v454: f64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: f64,
    v46: i64,
    v460: f64,
    v461: i64,
    v462: i64,
    v463: f64,
    v464: u64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: f32,
    v469: i128,
    v47: u64,
    v470: i128,
    v471: i128,
    v472: u64,
    v473: i64,
    v474: u64,
    v475: i64,
    v476: i64,
    v477: u64,
    v478: i64,
    v479: u64,
    v48: u64,
    v480: u64,
    v481: i64,
    v482: i64,
    v483: u64,
    v484: i64,
    v485: i64,
    v486: i32,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: u64,
    v491: u64,
    v492: u64,
    v493: i64,
    v494: i128,
    v495: i128,
    v496: i128,
    v497: i128,
    v498: i128,
    v499: i128,
    v5: i128,
    v50: i16,
    v500: i128,
    v501: i128,
    v502: i128,
    v503: i128,
    v504: i128,
    v505: i128,
    v506: i128,
    v507: i128,
    v508: i128,
    v509: i128,
    v51: i64,
    v510: i128,
    v511: i128,
    v512: i128,
    v513: i128,
    v514: i128,
    v515: i128,
    v516: i128,
    v517: i128,
    v518: i128,
    v519: u64,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: u64,
    v523: u64,
    v525: i64,
    v526: i128,
    v527: i128,
    v528: u64,
    v530: u64,
    v531: i128,
    v533: i64,
    v534: i64,
    v535: i8,
    v536: u64,
    v537: i64,
    v538: i64,
    v539: u64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: u64,
    v548: i64,
    v549: u64,
    v55: u64,
    v550: i64,
    v551: u64,
    v552: i128,
    v553: i64,
    v554: u64,
    v555: i64,
    v556: i64,
    v557: u64,
    v558: i128,
    v559: i128,
    v56: i64,
    v560: u32,
    v561: u32,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i128,
    v568: f64,
    v569: i128,
    v57: i8,
    v570: i128,
    v571: f64,
    v572: i128,
    v573: i64,
    v574: i128,
    v575: i128,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: i64,
    v58: i64,
    v580: i64,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: f64,
    v587: f64,
    v588: f64,
    v589: i64,
    v59: i64,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: f64,
    v596: f64,
    v597: f64,
    v598: i128,
    v599: i64,
    v6: i128,
    v60: i32,
    v600: i64,
    v601: i32,
    v602: i64,
    v603: i64,
    v604: i64,
    v605: i64,
    v606: f32,
    v607: u64,
    v609: u64,
    v61: i32,
    v610: u64,
    v611: i64,
    v612: u64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i8,
    v617: i64,
    v618: u64,
    v619: i8,
    v62: i128,
    v620: i8,
    v621: i8,
    v622: i8,
    v623: i64,
    v624: i64,
    v625: i16,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i64,
    v63: i128,
    v630: i64,
    v631: u64,
    v632: i128,
    v633: i128,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: i64,
    v638: i128,
    v639: i64,
    v64: u64,
    v640: i64,
    v641: u64,
    v642: i64,
    v643: u64,
    v644: i64,
    v645: i64,
    v646: f64,
    v647: i32,
    v648: i64,
    v649: i64,
    v65: i64,
    v650: i8,
    v651: u64,
    v652: i64,
    v653: u64,
    v654: u64,
    v655: i64,
    v656: i8,
    v657: u32,
    v658: f64,
    v659: f64,
    v66: u64,
    v660: f64,
    v661: f64,
    v67: i64,
    v68: i64,
    v680: i64,
    v681: i32,
    v682: u64,
    v683: i64,
    v684: i64,
    v685: i64,
    v686: i32,
    v687: i64,
    v688: i64,
    v689: u64,
    v69: f64,
    v690: i8,
    v691: i64,
    v692: i128,
    v693: f64,
    v694: i8,
    v695: i64,
    v696: i64,
    v697: i64,
    v698: i64,
    v7: u64,
    v70: f64,
    v703: i64,
    v704: i128,
    v705: i128,
    v706: i64,
    v707: u64,
    v708: i64,
    v709: i64,
    v71: f64,
    v710: i128,
    v711: u64,
    v712: i64,
    v713: i128,
    v714: i128,
    v715: i64,
    v716: i32,
    v717: i64,
    v718: u64,
    v719: u64,
    v72: i8,
    v720: i64,
    v721: i64,
    v722: i64,
    v723: u64,
    v724: i64,
    v725: u64,
    v726: i64,
    v727: i128,
    v728: i128,
    v729: i128,
    v73: i8,
    v730: i128,
    v731: i128,
    v732: i128,
    v733: i64,
    v734: i64,
    v735: i32,
    v736: i64,
    v737: i128,
    v738: i128,
    v739: u64,
    v74: i8,
    v740: i64,
    v741: u64,
    v742: i64,
    v743: i128,
    v744: i128,
    v745: i64,
    v746: u64,
    v747: u64,
    v748: i64,
    v749: u32,
    v75: i32,
    v750: i64,
    v751: u32,
    v752: i64,
    v753: i32,
    v754: i64,
    v755: i32,
    v756: i64,
    v757: i32,
    v758: i64,
    v759: i32,
    v76: i8,
    v760: i64,
    v761: u32,
    v762: i64,
    v763: i32,
    v764: i128,
    v765: i128,
    v766: i128,
    v768: i64,
    v769: i64,
    v77: f64,
    v770: u64,
    v771: i64,
    v772: i64,
    v773: i64,
    v774: i64,
    v775: i32,
    v777: u64,
    v778: i64,
    v779: i64,
    v78: f64,
    v780: i64,
    v781: i64,
    v782: i64,
    v783: i64,
    v784: i32,
    v785: i32,
    v786: i32,
    v787: i128,
    v788: i128,
    v789: i128,
    v79: f64,
    v790: i128,
    v791: i128,
    v792: i64,
    v793: i128,
    v794: i64,
    v795: i64,
    v796: i32,
    v797: u32,
    v798: i64,
    v799: i32,
    v80: f64,
    v800: i128,
    v801: i128,
    v802: i128,
    v803: i64,
    v804: i64,
    v805: i32,
    v806: i32,
    v807: i32,
    v808: i32,
    v809: i32,
    v81: f64,
    v810: i32,
    v811: i32,
    v812: i32,
    v813: f32,
    v814: i32,
    v815: i32,
    v816: i32,
    v817: i32,
    v818: i32,
    v819: i32,
    v82: u8,
    v820: i32,
    v821: i32,
    v822: i32,
    v823: i32,
    v824: i32,
    v825: i64,
    v826: i16,
    v827: i64,
    v828: i32,
    v829: i32,
    v83: f64,
    v830: bool,
    v831: i32,
    v832: i32,
    v833: i32,
    v834: i32,
    v835: f32,
    v836: i32,
    v837: i32,
    v838: i32,
    v839: i32,
    v84: i8,
    v840: i32,
    v841: i32,
    v842: i32,
    v843: i32,
    v844: i32,
    v845: i32,
    v846: i32,
    v847: i32,
    v848: bool,
    v849: f32,
    v85: i32,
    v850: i32,
    v851: i32,
    v852: i32,
    v853: i32,
    v854: i32,
    v855: i32,
    v856: i32,
    v857: i32,
    v858: i32,
    v859: i32,
    v86: i32,
    v860: i32,
    v861: i32,
    v862: i32,
    v863: i32,
    v864: i32,
    v865: i32,
    v866: i32,
    v867: i32,
    v868: i32,
    v869: i32,
    v87: i32,
    v870: i32,
    v871: i32,
    v872: i8,
    v873: i8,
    v874: i8,
    v875: i8,
    v876: i8,
    v877: i64,
    v878: i64,
    v879: i32,
    v88: u32,
    v880: i64,
    v881: i32,
    v882: i8,
    v883: i32,
    v884: i8,
    v885: i8,
    v886: i8,
    v887: i8,
    v888: i8,
    v889: i64,
    v89: f32,
    v890: i32,
    v891: i16,
    v892: i64,
    v893: i16,
    v894: i64,
    v895: i32,
    v896: i8,
    v897: i8,
    v898: i8,
    v899: i8,
    v90: f32,
    v900: i8,
    v901: i32,
    v902: i8,
    v903: i128,
    v904: i64,
    v905: i128,
    v906: i64,
    v907: i128,
    v908: i128,
    v909: i128,
    v91: f32,
    v910: i128,
    v911: i64,
    v912: i128,
    v913: i128,
    v914: i64,
    v915: i128,
    v917: i128,
    v918: i128,
    v919: i32,
    v92: u64,
    v920: i32,
    v921: i32,
    v922: i32,
    v923: i32,
    v924: i32,
    v925: i32,
    v926: i32,
    v927: i32,
    v928: i32,
    v929: i32,
    v93: f32,
    v930: i32,
    v931: i32,
    v932: i32,
    v933: i32,
    v934: i8,
    v935: i32,
    v936: i64,
    v937: i32,
    v938: i64,
    v939: i128,
    v94: f32,
    v940: i128,
    v941: i128,
    v942: i128,
    v943: i64,
    v944: i128,
    v945: i128,
    v946: i128,
    v947: i128,
    v948: i128,
    v949: i128,
    v95: i32,
    v950: i128,
    v951: i128,
    v952: i128,
    v953: i32,
    v954: i32,
    v955: i16,
    v956: i64,
    v957: i16,
    v958: i32,
    v959: i32,
    v96: f64,
    v960: i8,
    v961: i128,
    v962: i64,
    v963: i64,
    v964: i64,
    v97: f64,
    v98: f64,
    v99: f32,
}

// split-helper 1/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part0(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // __m512i v776;
            l.v7 = ((l.a3 as i64) as u64);
            // _R15 = a2;
            // _RBP = a1;
            return Some(if (0_i64 == 1_i64) { 1 } else { 2 });
        }
        1 => {
            l.v10 = 0_i64;
            l.v11 = (0_i64 as u64);
            return Some(3);
        }
        2 => {
            l.v4 = ((l.a3 as i64) as u64);
            l.v642 = l.a4;
            l.v10 = 0_i64;
            l.a4 = l.v642;
            l.v7 = ((l.v4 as i64) as u64);
            // __writefsqword(0xFFFFFFF0, v11);
            // __writefsbyte(0xFFFFFFF8, 1u);
            return Some(3);
        }
        3 => {
            // __writefsqword(0xFFFFFFE8, v10 + 1);
            // *(_OWORD *)v768 = off_326F5A0;
            // *(__m128i *)&v768[2] = _mm_load_si128((const __m128i *)&off_326F5A0 + 1);
            l.v769 = l.v10;
            l.v770 = ((l.v11 as i64) as u64);
            l.v644 = 0_i64;
            return Some(if (l.a4 != 0_i64) { 4 } else { 1195 });
        }
        4 => {
            l.v12 = (((l.v7 as i64).wrapping_add((832_i64.wrapping_mul(l.a4)))) as u64);
            l.v747 = ((0_i64.wrapping_add(40_i64)) as u64);
            l.v724 = (0_i64.wrapping_add(6528_i64));
            l.v773 = (0_i64.wrapping_add(576_i64));
            l.v689 = (0_i64 as u64);
            l.v725 = ((l.v12 as i64) as u64);
            return Some(5);
        }
        5 => {
            return Some(if (0_i64 == 2_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(1193);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v643 = ((l.v7 as i64) as u64);
            l.v720 = 0_i64;
            l.s2 = l.v720;
            // sub_72FA20(v768, v720);
            return Some(if (0_i64 != 0_i64) { 9 } else { 105 });
        }
        9 => {
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            l.v15 = (0_i64 as u64);
            l.v17 = 0_i64;
            l.v18 = 0_i64;
            l.v19 = (0_i64 as i128);
            l.v20 = (0_i64 as i128);
            l.v21 = 0_i64;
            l.v645 = l.v17;
            return Some(10);
        }
        10 => {
            return Some(if true { 11 } else { 19 });
        }
        11 => {
            l.v22 = ((l.v18 & (l.v15 as i64)) as u64);
            l.v23 = (0_i64 as i128);
            // _EDX = _mm_movemask_epi8(_mm_cmpeq_epi8(v23, v20));
            return Some(if (0_i64 != 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(19);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(if (0_i64 != 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(106);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v15 = ((l.v21.wrapping_add(((l.v22 as i64).wrapping_add(16_i64)))) as u64);
            l.v21 = (l.v21 as i64).wrapping_add(16_i64);
            l.v17 = 0_i64;
            return Some(10);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if true { 21 } else { 28 });
        }
        21 => {
            // __asm { tzcnt   esi, edx }
            return Some(if (0_i64 == l.s2) { 22 } else { 24 });
        }
        22 => {
            return Some(28);
        }
        23 => {
            return Some(24);
        }
        24 => {
            // _RSI = (unsigned int)(_EDX - 1);
            // LOWORD(_RSI) = _EDX & (_EDX - 1);
            // _EDX = _RSI;
            return Some(if (0_i64 == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(15);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(20);
        }
        28 => {
            l.v25 = (l.v645.wrapping_sub((424_i64.wrapping_mul((l.v18 & ((l.v22 as i64).wrapping_add(0_i64)))))));
            return Some(if ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && (0_i64 == 0_i64)))))))))))))))) { 29 } else { 104 });
        }
        29 => {
            l.v26 = 0_i64;
            l.v27 = 0_i64;
            return Some(if (l.v26 != 0_i64) { 30 } else { 37 });
        }
        30 => {
            // _R15 = (__int64)v644;
            return Some(if (l.v27 == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(106);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v28 = (0_i64 as u64);
            return Some(if (((l.v28 as i64) != 0_i64) || (0_i64 != 0_i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(106);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(41);
        }
        37 => {
            // _R15 = (__int64)v644;
            return Some(if (l.v27 != 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(106);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part1(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v29 = (0_i64 as u64);
            return Some(if (((l.v29 as i64) == 0_i64) && (0_i64 == 0_i64)) { 42 } else { 103 });
        }
        42 => {
            l.v616 = (0_i64 as i8);
            return Some(if (0_i64 == 1_i64) { 43 } else { 47 });
        }
        43 => {
            // _R15 = (__int64)v644;
            return Some(if (((l.v616 as i64) == 0_i64) || (0_i64 != 0_i64)) { 44 } else { 46 });
        }
        44 => {
            return Some(106);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(51);
        }
        47 => {
            // _R15 = (__int64)v644;
            return Some(if ((l.v616 as i64) != 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(106);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v617 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 52 } else { 56 });
        }
        52 => {
            // _R15 = (__int64)v644;
            return Some(if (l.v617 != -1_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(106);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(63);
        }
        56 => {
            // _R15 = (__int64)v644;
            return Some(if (l.v617 == -1_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(106);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v618 = (0_i64 as u64);
            return Some(if (((l.v618 as i64) != 0_i64) || (0_i64 != 0_i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(106);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v619 = (0_i64 as i8);
            return Some(if (0_i64 == 1_i64) { 64 } else { 68 });
        }
        64 => {
            // _R15 = (__int64)v644;
            return Some(if (((l.v619 as i64) == 0_i64) || (0_i64 != 0_i64)) { 65 } else { 67 });
        }
        65 => {
            return Some(106);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(72);
        }
        68 => {
            // _R15 = (__int64)v644;
            return Some(if ((l.v619 as i64) != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(106);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v620 = (0_i64 as i8);
            return Some(if (0_i64 == 1_i64) { 73 } else { 77 });
        }
        73 => {
            // _R15 = (__int64)v644;
            return Some(if (((l.v620 as i64) == 0_i64) || (0_i64 != 0_i64)) { 74 } else { 76 });
        }
        74 => {
            return Some(106);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(81);
        }
        77 => {
            // _R15 = (__int64)v644;
            return Some(if ((l.v620 as i64) != 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(106);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part2(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v621 = (0_i64 as i8);
            return Some(if (0_i64 == 1_i64) { 82 } else { 86 });
        }
        82 => {
            // _R15 = (__int64)v644;
            return Some(if (((l.v621 as i64) == 0_i64) || (0_i64 != 0_i64)) { 83 } else { 85 });
        }
        83 => {
            return Some(106);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(90);
        }
        86 => {
            // _R15 = (__int64)v644;
            return Some(if ((l.v621 as i64) != 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(106);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v622 = (0_i64 as i8);
            return Some(if (0_i64 == 1_i64) { 91 } else { 95 });
        }
        91 => {
            // _R15 = (__int64)v644;
            return Some(if (((l.v622 as i64) == 0_i64) || (0_i64 != 0_i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(106);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(99);
        }
        95 => {
            // _R15 = (__int64)v644;
            return Some(if ((l.v622 as i64) != 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(106);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if ((0_i64 == 0_i64) && ((0_i64 == 0_i64) && (0_i64 == 0_i64))) { 100 } else { 102 });
        }
        100 => {
            l.v4 = ((l.v723 as i64) as u64);
            l.v139 = l.v645;
            return Some(227);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            // sub_7328A0(v963, v747, s2);
            return Some(if (0_i64 != 2_i64) { 107 } else { 108 });
        }
        107 => {
            // sub_732A10(_R15, v963);
            return Some(108);
        }
        108 => {
            l.v33 = (0_i64 as u64);
            l.v34 = (0_i64 as u64);
            l.v35 = ((l.v643 as i64) as u64);
            return Some(if ((l.v34 as i64) <= (l.v33 as i64)) { 109 } else { 111 });
        }
        109 => {
            return Some(250);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v36 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(123);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v692 = (0_i64 as i128);
            l.v646 = (0_i64 as f64);
            l.v37 = ((296_i64.wrapping_mul((l.v33 as i64))).wrapping_add(l.v36));
            // v776.m512i_i32[0] = 0;
            // sub_BB7810(&v715, v37, &v776);
            l.v38 = (0_i64 as u64);
            return Some(if ((l.v38 as i64) <= l.v715) { 115 } else { 116 });
        }
        115 => {
            panic!("index out of bounds");
            return Some(116);
        }
        116 => {
            l.v39 = ((l.v646 as i64) as f32);
            l.v40 = 0_i64;
            l.v41 = (432_i64.wrapping_mul(l.v715));
            // *(_QWORD *)(v40 + v41 + 328) = v692;
            // *(float *)(v40 + v41 + 336) = v39;
            // *(_BYTE *)(v40 + v41 + 412) = 1;
            l.v42 = (0_i64 as u64);
            l.v30 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 117 } else { 118 });
        }
        117 => {
            l.v42 = (0_i64 as u64);
            return Some(118);
        }
        118 => {
            l.v43 = (0_i64 as u64);
            return Some(if ((l.v43 as i64) <= (l.v42 as i64)) { 119 } else { 121 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part3(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            panic!("index out of bounds");
            return Some(121);
        }
        121 => {
            l.v44 = 0_i64;
            l.v45 = (296_i64.wrapping_mul((l.v42 as i64)));
            return Some(if (0_i64 == -1_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(123);
        }
        123 => {
            panic!("runtime panic");
            return Some(124);
        }
        124 => {
            l.v46 = (l.v45.wrapping_add(l.v44));
            l.v47 = (0_i64 as u64);
            l.v48 = (0_i64 as u64);
            return Some(if ((l.v48 as i64) <= (l.v47 as i64)) { 125 } else { 126 });
        }
        125 => {
            panic!("index out of bounds");
            return Some(126);
        }
        126 => {
            l.v49 = 0_i64;
            l.v50 = (0_i64 as i16);
            // v776.m512i_i32[0] = *(_DWORD *)(v46 + 284);
            // v776.m512i_i32[1] = v49;
            // v776.m512i_i16[4] = v50;
            // sub_BC5DA0(v46, &v776, &v715, v49, v31, *(double *)&v692);
            l.v54 = 0_i64;
            l.v55 = (-1_i64 as u64);
            return Some(if (l.v54 != 0_i64) { 127 } else { 137 });
        }
        127 => {
            l.v55 = (0_i64 as u64);
            return Some(if (((l.v55 as i64) & -9223372036854775808_i64) != 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(329);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if ((l.v55 as i64) != 0_i64) { 131 } else { 135 });
        }
        131 => {
            l.v56 = 0_i64;
            return Some(if (l.v56 == 0_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(183);
        }
        133 => {
            return Some(134);
        }
        134 => {
            // v703[0] = v56;
            // memcpy: memcpy(v56, v54, v55);
            return Some(136);
        }
        135 => {
            // v703[0] = &dword_0 + 1;
            l.v55 = (0_i64 as u64);
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v693 = (0_i64 as f64);
            l.v57 = (0_i64 as i8);
            l.v4 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 138 } else { 145 });
        }
        138 => {
            l.v58 = 0_i64;
            l.v59 = 0_i64;
            return Some(if (l.v59 == 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(312);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v680 = l.v59;
            // memcpy: memcpy(v59, v58, v4);
            l.v685 = (l.v4 as i64);
            l.v35 = ((l.v643 as i64) as u64);
            l.v60 = (0_i64 as i32);
            return Some(if (0_i64 == 1_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v61 = (0_i64 as i32);
            l.v62 = (0_i64 as i128);
            // v62.m128_f32[0] = (float)BYTE1(v61);
            l.v63 = (0_i64 as i128);
            // v63.m128_f32[0] = (float)BYTE2(v61);
            l.v5 = (0_i64 as i128);
            // v6.m128_f32[0] = (float)(unsigned __int8)v61 / 255.0;
            l.v60 = (1_i64 as i32);
            return Some(144);
        }
        144 => {
            return Some(149);
        }
        145 => {
            l.v685 = -1_i64;
            l.v680 = 1_i64;
            l.v60 = (0_i64 as i32);
            return Some(if (0_i64 == 1_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(143);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v647 = ((l.v60 as i64) as i32);
            return Some(if (0_i64 == -1_i64) { 150 } else { 151 });
        }
        150 => {
            l.v68 = -1_i64;
            return Some(158);
        }
        151 => {
            l.v64 = (0_i64 as u64);
            return Some(if ((l.v64 as i64) != 0_i64) { 152 } else { 156 });
        }
        152 => {
            l.v705 = ((l.v5 as i64) as i128);
            l.v65 = 0_i64;
            l.v66 = ((l.v64 as i64) as u64);
            l.v67 = 0_i64;
            return Some(if (l.v67 == 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(182);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v745 = l.v67;
            // memcpy: memcpy(v67, v65, v66);
            l.v746 = ((l.v66 as i64) as u64);
            l.v68 = (l.v66 as i64);
            l.v35 = ((l.v643 as i64) as u64);
            l.v5 = ((l.v705 as i64) as i128);
            return Some(157);
        }
        156 => {
            l.v745 = 1_i64;
            l.v746 = (0_i64 as u64);
            l.v68 = 0_i64;
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v69 = (0_i64 as f64);
            l.v70 = (0_i64 as f64);
            // v705.m128_i8[0] = *(_BYTE *)(v35 + 273);
            l.v71 = (0_i64 as f64);
            l.ptr = (0_i64 as i8);
            l.v650 = (0_i64 as i8);
            return Some(if ((l.v57 as i64) != 0_i64) { 159 } else { 162 });
        }
        159 => {
            l.v72 = (0_i64 as i8);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part4(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v73 = (((l.v72 as i64) ^ 1_i64) as i8);
            return Some(166);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v72 = (0_i64 as i8);
            l.v73 = (2_i64 as i8);
            return Some(if ((((l.v72 as i64) & 1_i64) | 0_i64) != 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(160);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v74 = ((2_i64.wrapping_sub(0_i64)) as i8);
            l.v75 = (0_i64 as i32);
            l.v76 = ((2_i64.wrapping_mul(0_i64)) as i8);
            return Some(if ((l.v75 as i64) == 1_i64) { 167 } else { 168 });
        }
        167 => {
            l.v76 = (1_i64 as i8);
            return Some(168);
        }
        168 => {
            l.v77 = (0_i64 as f64);
            l.v78 = (0_i64 as f64);
            l.v79 = (0_i64 as f64);
            l.v80 = (0_i64 as f64);
            l.v81 = (0_i64 as f64);
            l.v82 = ((0_i64 & 0_i64) as u8);
            l.v83 = (0_i64 as f64);
            l.v84 = (0_i64 as i8);
            l.v694 = (0_i64 as i8);
            l.v85 = (0_i64 as i32);
            l.v86 = (0_i64 as i32);
            l.v87 = (0_i64 as i32);
            // v776.m512i_i64[6] = v68;
            // *(float *)&v88 = v70;
            // v776.m512i_i64[7] = v745;
            l.v777 = ((l.v746 as i64) as u64);
            l.v778 = -1_i64;
            l.v796 = (0_i64 as i32);
            l.v882 = ((l.v57 as i64) as i8);
            l.v779 = -1_i64;
            l.v883 = (0_i64 as i32);
            l.v798 = (((l.v798 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            // v894[14] = v74;
            l.v780 = -1_i64;
            l.v799 = (1_i64 as i32);
            // v800.m128i_i64[0] = v88;
            // v801.m128_i32[1] = 0;
            l.v884 = (0_i64 as i8);
            // DWORD1(v802) = v647;
            // _mm_storel_ps((double *)&v802 + 1, v5);
            l.v803 = 0_i64;
            l.v885 = ((l.v84 as i64) as i8);
            l.v886 = (0_i64 as i8);
            l.v781 = -1_i64;
            l.v805 = (0_i64 as i32);
            l.v806 = (0_i64 as i32);
            l.v877 = 0_i64;
            l.v782 = -1_i64;
            l.v807 = (0_i64 as i32);
            l.v808 = (0_i64 as i32);
            l.v809 = (0_i64 as i32);
            l.v887 = ((l.ptr as i64) as i8);
            l.v888 = ((l.v650 as i64) as i8);
            l.v872 = (-1_i64 as i8);
            l.v810 = ((l.v82 as i64) as i32);
            l.v811 = (0_i64 as i32);
            l.v812 = ((l.v87 as i64) as i32);
            l.v89 = ((l.v83 as i64) as f32);
            l.v813 = ((l.v89 as i64) as f32);
            l.v814 = (0_i64 as i32);
            l.v879 = (-1_i64 as i32);
            l.v815 = (0_i64 as i32);
            l.v816 = (0_i64 as i32);
            l.v817 = (0_i64 as i32);
            l.v818 = (0_i64 as i32);
            l.v819 = (0_i64 as i32);
            // *(_QWORD *)v783 = -1;
            // *(_QWORD *)&v787 = -1;
            // v788.m128i_i64[1] = -1;
            l.v820 = (0_i64 as i32);
            l.v821 = (0_i64 as i32);
            l.v822 = (0_i64 as i32);
            l.v823 = (0_i64 as i32);
            l.v824 = (0_i64 as i32);
            l.v825 = (((l.v825 as i64) & 0xFFFF_FFFF_i64) | (0_i64.wrapping_shl(32)));
            // *(_DWORD *)&v827[2] = v85;
            l.v90 = ((l.v78 as i64) as f32);
            // *(float *)&v827[6] = v90;
            // *(_DWORD *)&v827[10] = v86;
            l.v91 = ((l.v81 as i64) as f32);
            // *(float *)&v827[14] = v91;
            l.v828 = (0_i64 as i32);
            // *(float *)&v77 = v77;
            l.v829 = (((l.v77 as i64) & 0xFFFF_FFFF_i64) as i32);
            l.v830 = (0_i64 != 0_i64);
            l.v92 = ((l.v643 as i64) as u64);
            // *(float *)&v77 = v79;
            l.v831 = (((l.v77 as i64) & 0xFFFF_FFFF_i64) as i32);
            l.v832 = (0_i64 as i32);
            l.v889 = 0_i64;
            l.v900 = ((l.v76 as i64) as i8);
            l.v93 = ((l.v71 as i64) as f32);
            l.v901 = (-1_i64 as i32);
            // v776.m512i_i64[0] = 0;
            l.v873 = (-1_i64 as i8);
            // v776.m512i_i64[2] = 0;
            l.v874 = (-1_i64 as i8);
            l.v875 = (-1_i64 as i8);
            l.v876 = (-1_i64 as i8);
            l.v895 = (0_i64 as i32);
            l.v833 = (0_i64 as i32);
            l.v896 = (2_i64 as i8);
            l.v897 = (0_i64 as i8);
            l.v834 = (1_i64 as i32);
            l.v835 = ((l.v93 as i64) as f32);
            l.v890 = (0_i64 as i32);
            l.v891 = (0_i64 as i16);
            l.v836 = (0_i64 as i32);
            l.v837 = (0_i64 as i32);
            l.v838 = (0_i64 as i32);
            l.v839 = (0_i64 as i32);
            l.v840 = (0_i64 as i32);
            l.v898 = ((l.v73 as i64) as i8);
            l.v841 = (0_i64 as i32);
            l.v842 = (0_i64 as i32);
            l.v843 = (0_i64 as i32);
            l.v844 = (0_i64 as i32);
            l.v899 = (2_i64 as i8);
            l.v845 = (0_i64 as i32);
            // *(_DWORD *)&v892[3] = 0;
            // *(_DWORD *)v892 = 0;
            // *(_QWORD *)&v790 = v55;
            // *((void **)&v790 + 1) = v703[0];
            // *(_QWORD *)&v791 = v55;
            l.v846 = (0_i64 as i32);
            // v776.m512i_i64[4] = 0;
            l.v847 = (0_i64 as i32);
            l.v848 = (0_i64 != 0_i64);
            l.v94 = ((l.v69 as i64) as f32);
            l.v849 = ((l.v94 as i64) as f32);
            // *((_QWORD *)&v791 + 1) = v685;
            l.v792 = l.v680;
            // *(_QWORD *)&v793 = v4;
            // *(_DWORD *)&v892[7] = 0;
            // *((_QWORD *)&v793 + 1) = -1;
            l.v850 = (0_i64 as i32);
            // v892[11] = 0;
            l.v851 = (0_i64 as i32);
            // v892[12] = v694;
            l.v893 = (0_i64 as i16);
            l.v902 = (-1_i64 as i8);
            l.v852 = (0_i64 as i32);
            l.v853 = (0_i64 as i32);
            l.v854 = (0_i64 as i32);
            l.v855 = (0_i64 as i32);
            l.v856 = (0_i64 as i32);
            l.v857 = (0_i64 as i32);
            l.v858 = (0_i64 as i32);
            l.v878 = 0_i64;
            l.v859 = (0_i64 as i32);
            l.v860 = (0_i64 as i32);
            l.v861 = (0_i64 as i32);
            l.v862 = (0_i64 as i32);
            l.v863 = (0_i64 as i32);
            l.v864 = (0_i64 as i32);
            l.v865 = (0_i64 as i32);
            l.v866 = (0_i64 as i32);
            l.v867 = (0_i64 as i32);
            l.v880 = 0_i64;
            l.v881 = (0_i64 as i32);
            l.v868 = (0_i64 as i32);
            l.v869 = (0_i64 as i32);
            l.v870 = (0_i64 as i32);
            l.v871 = (0_i64 as i32);
            // memset: memset(v894, 0, 14);
            // *(float *)&v95 = *(double *)(v643 + 256);
            // v906[1] = v95;
            // v906[0] = 0;
            l.v96 = (0_i64 as f64);
            l.v97 = (0_i64 as f64);
            // *(float *)&v96 = v96;
            // *(float *)&v97 = v97;
            l.v98 = (0_i64 as f64);
            // *(float *)&v98 = v98;
            l.v99 = (0_i64 as f32);
            return Some(if (0_i64 != 0_i64) { 169 } else { 170 });
        }
        169 => {
            // dest.m128i_i32[3] = v716;
            // *(__int64 *)((char *)dest.m128i_i64 + 4) = v715;
            // dest.m128i_i32[0] = 1;
            // sub_C6C560(v734, v644, &v776, v906, &dest, 0, v96, v97, v98, v99);
            return Some(171);
        }
        170 => {
            // dest.m128i_i32[3] = v716;
            // *(__int64 *)((char *)dest.m128i_i64 + 4) = v715;
            // dest.m128i_i32[0] = 1;
            // sub_C1F780((int)v734, (int)v644, (int)&v776, (int)v906, (int)&dest, 0, nullptr);
            return Some(171);
        }
        171 => {
            l.v648 = 0_i64;
            l.v100 = 0_i64;
            l.v695 = 0_i64;
            l.v101 = (0_i64 as i8);
            l.v4 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 172 } else { 176 });
        }
        172 => {
            l.v102 = 0_i64;
            l.v103 = 0_i64;
            return Some(if (l.v103 == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(312);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v55 = (l.v103 as u64);
            // memcpy: memcpy(v103, v102, v4);
            l.v92 = ((l.v643 as i64) as u64);
            return Some(177);
        }
        176 => {
            l.v55 = (1_i64 as u64);
            return Some(177);
        }
        177 => {
            l.v681 = (0_i64 as i32);
            l.v686 = (0_i64 as i32);
            l.v382 = (0_i64 != 0_i64);
            // v705.m128_u64[0] = v55;
            return Some(if ((l.v382 as i64) != 0_i64) { 178 } else { 179 });
        }
        178 => {
            // v713.m128i_i64[0] = -1;
            return Some(188);
        }
        179 => {
            l.v66 = (0_i64 as u64);
            return Some(if ((l.v66 as i64) != 0_i64) { 180 } else { 186 });
        }
        180 => {
            l.v104 = 0_i64;
            l.v105 = 0_i64;
            return Some(if (l.v105 == 0_i64) { 181 } else { 185 });
        }
        181 => {
            return Some(182);
        }
        182 => {
            panic!("allocation failed");
            return Some(183);
        }
        183 => {
            panic!("allocation failed");
            return Some(184);
        }
        184 => {
            panic!("index out of bounds");
            return Some(185);
        }
        185 => {
            l.v733 = l.v105;
            // memcpy: memcpy(v105, v104, v66);
            l.v723 = ((l.v66 as i64) as u64);
            // v713.m128i_i64[0] = v66;
            l.v92 = ((l.v643 as i64) as u64);
            return Some(187);
        }
        186 => {
            l.v733 = 1_i64;
            l.v723 = (0_i64 as u64);
            // v713.m128i_i64[0] = 0;
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v732 = (0_i64 as i128);
            l.v106 = (0_i64 as i8);
            l.v107 = 0_i64;
            l.v108 = 0_i64;
            l.v109 = 0_i64;
            l.v110 = (0_i64 as i8);
            l.v721 = 0_i64;
            l.v722 = 0_i64;
            l.v111 = (0_i64 as u64);
            // v727.m128_u64[0] = *(_QWORD *)(v92 + 72);
            l.v738 = (0_i64 as i128);
            // v731.m128i_i64[0] = *(_QWORD *)(v92 + 224);
            l.v717 = 0_i64;
            l.v712 = 0_i64;
            l.v112 = 0_i64;
            // v729.m128_u64[0] = *(_QWORD *)(v92 + 104);
            l.v113 = (0_i64 as i8);
            l.v114 = (0_i64 as i8);
            // v917.m128i_i64[0] = *(_QWORD *)(v92 + 248);
            l.dest = (0_i64 as i128);
            l.v730 = (0_i64 as i128);
            l.ptra = ((l.v101 as i64) as i8);
            // v703[0] = v100;
            l.v706 = (((l.v706 as i64) & !0xFF_i64) | (l.v109 & 0xFF_i64));
            // v714.m128i_i8[0] = v108;
            l.v718 = ((((l.v718 as i64) & !0xFF_i64) | (l.v107 & 0xFF_i64)) as u64);
            l.v726 = (((l.v726 as i64) & !0xFF_i64) | ((l.v106 as i64) & 0xFF_i64));
            l.v690 = ((l.v114 as i64) as i8);
            // v704.m128_i8[0] = v113;
            // *(_QWORD *)&v728 = v112;
            l.v711 = ((l.v111 as i64) as u64);
            return Some(if (0_i64 == 1_i64) { 189 } else { 190 });
        }
        189 => {
            l.v115 = 0_i64;
            l.v651 = (0_i64 as u64);
            return Some(191);
        }
        190 => {
            l.v115 = 0_i64;
            l.v651 = ((l.v610 as i64) as u64);
            // __writefsqword(0xFFFFFFF0, v610);
            // __writefsbyte(0xFFFFFFF8, 1u);
            return Some(191);
        }
        191 => {
            // __writefsqword(0xFFFFFFE8, v115 + 1);
            // v710.m128_i8[0] = *(_BYTE *)(v92 + 827);
            l.v962 = 0_i64;
            l.v961 = ((l.dest as i64) as i128);
            // *(_OWORD *)((char *)&src[2] + 4) = *(&off_326F5A0 + 1);
            // *(_OWORD *)((char *)src + 4) = off_326F5A0;
            l.v118 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 192 } else { 193 });
        }
        192 => {
            // sub_189BD0(v747, v689 + 72);
            return Some(193);
        }
        193 => {
            l.v119 = 0_i64;
            l.v120 = 0_i64;
            l.v121 = (((l.v118 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v122 = (0_i64 as i128);
            l.v123 = (0_i64 as i128);
            l.v124 = 0_i64;
            l.v125 = 0_i64;
            l.v126 = ((l.v110 as i64) as i8);
            l.v127 = (0_i64 as u64);
            return Some(194);
        }
        194 => {
            return Some(if true { 195 } else { 211 });
        }
        195 => {
            l.v128 = ((l.v120 & (l.v118 as i64)) as u64);
            l.v129 = (0_i64 as i128);
            // _R8 = (unsigned int)_mm_movemask_epi8(_mm_cmpeq_epi8(v129, v123));
            return Some(if (0_i64 != 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(211);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(if (l.v124 != 1_i64) { 200 } else { 204 });
        }
        _ => None,
    }
}

// split-helper 6/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part5(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            // _RDX = (unsigned int)_mm_movemask_epi8(v129);
            return Some(if (0_i64 == 0_i64) { 201 } else { 203 });
        }
        201 => {
            l.v124 = 0_i64;
            return Some(210);
        }
        202 => {
            return Some(203);
        }
        203 => {
            // __asm { tzcnt   edx, edx }
            // _RDX = v120 & (v128 + _RDX);
            return Some(204);
        }
        204 => {
            return Some(if (0_i64 != 0_i64) { 205 } else { 209 });
        }
        205 => {
            l.v135 = 0_i64;
            return Some(if ((l.v135 & 128_i64) == 0_i64) { 206 } else { 207 });
        }
        206 => {
            // _RDX = (unsigned int)_mm_movemask_epi8(_mm_load_si128(v119));
            // __asm { tzcnt   edx, edx }
            l.v135 = 0_i64;
            return Some(207);
        }
        207 => {
            // v119->m128i_i8[_RDX] = v121;
            // v119[1].m128i_i8[v120 & (_RDX - 16)] = v121;
            l.v135 = (((l.v135 as i64) & !0xFF_i64) | ((l.v135 & 1_i64) & 0xFF_i64));
            // *(__m128i *)(v689 + 56) = _mm_sub_epi64( _mm_loadu_si128((const __m128i *)(v689 + 56)), (__m128i)_mm_shuffle_pd( (__m128d)_mm_cvtsi32_si1...
            l.v133 = (0_i64.wrapping_neg());
            l.v137 = (424_i64.wrapping_mul(l.v133));
            // *(_QWORD *)((char *)&v119[-26] + v137 - 8) = v720;
            // v119[-26].m128i_i64[(unsigned __int64)v137 / 8] = v721;
            // *(_QWORD *)((char *)&v119[-25] + v137 - 8) = v722;
            // v119[-25].m128i_i64[(unsigned __int64)v137 / 8] = v711;
            // *(_QWORD *)((char *)&v119[-24] + v137 - 8) = v727.m128_u64[0];
            // v119[-24].m128i_i64[(unsigned __int64)v137 / 8] = (__int64)v717;
            // *(_QWORD *)((char *)&v119[-23] + v137 - 8) = v712;
            // v119[-23].m128i_i64[(unsigned __int64)v137 / 8] = v728;
            // *(_QWORD *)((char *)&v119[-22] + v137 - 8) = v729.m128_u64[0];
            // v119[-22].m128i_i64[(unsigned __int64)v137 / 8] = v4;
            // *(_QWORD *)((char *)&v119[-21] + v137 - 8) = v127;
            // v119[-21].m128i_i64[(unsigned __int64)v137 / 8] = v4;
            // *(_QWORD *)((char *)&v119[-20] + v137 - 8) = v713.m128i_i64[0];
            // v119[-20].m128i_i64[(unsigned __int64)v137 / 8] = v733;
            l.v4 = ((l.v723 as i64) as u64);
            // *(_QWORD *)((char *)&v119[-19] + v137 - 8) = v723;
            // v119[-19].m128i_i32[(unsigned __int64)v137 / 4] = v681;
            // *(_DWORD *)((char *)&v119[-18] + v137 - 12) = v686;
            // *(_QWORD *)((char *)&v119[-18] + v137 - 8) = v648;
            // v119[-18].m128i_i64[(unsigned __int64)v137 / 8] = (__int64)v703[0];
            // *(_QWORD *)((char *)&v119[-17] + v137 - 8) = v695;
            // *(__m128i *)((char *)v119 + v137 - 272) = v732;
            // *(__m128i *)((char *)v119 + v137 - 256) = v738;
            // v119[-15].m128i_i64[(unsigned __int64)v137 / 8] = v731.m128i_i64[0];
            // *(_QWORD *)((char *)&v119[-13] + v137 - 8) = v962;
            // *(__m128i *)((char *)v119 + v137 - 232) = v961;
            // *(__m128i *)((char *)v119 + v137 - 208) = v730;
            // v119[-12].m128i_i8[v137] = ptra;
            // *((_BYTE *)&v119[-11] + v137 - 15) = (_BYTE)v726;
            // *((_BYTE *)&v119[-11] + v137 - 14) = v718;
            // *((_BYTE *)&v119[-11] + v137 - 13) = v714.m128i_i8[0];
            // *((_BYTE *)&v119[-11] + v137 - 12) = v706;
            // *((_BYTE *)&v119[-11] + v137 - 11) = v126;
            // *((_BYTE *)&v119[-11] + v137 - 10) = v704.m128_i8[0];
            // *((_BYTE *)&v119[-11] + v137 - 9) = v690;
            // *(_QWORD *)((char *)&v119[-11] + v137 - 8) = 0;
            // v119[-11].m128i_i64[(unsigned __int64)v137 / 8] = 8;
            // *(const __m128i *)((char *)&v119[-10] + v137 - 8) = 0;
            // *(_QWORD *)((char *)&v119[-9] + v137 - 8) = 4;
            // v119[-9].m128i_i64[(unsigned __int64)v137 / 8] = 0;
            // *(_QWORD *)((char *)&v119[-8] + v137 - 8) = -1;
            // v119[-7].m128i_i64[(unsigned __int64)v137 / 8] = -1;
            // *(_DWORD *)((char *)&v119[-5] + v137 - 8) = 0;
            // *(_DWORD *)((char *)&v119[-3] + v137 - 4) = src[4];
            l.v138 = (0_i64 as i128);
            // *(const __m128i *)((char *)&v119[-4] + v137 - 4) = _mm_loadu_si128((const __m128i *)&src[2]);
            // *(__m128i *)((char *)v119 + v137 - 84) = v138;
            // v119[-3].m128i_i64[(unsigned __int64)v137 / 8] = v115;
            // *(_QWORD *)((char *)&v119[-2] + v137 - 8) = v651;
            // v119[-2].m128i_i64[(unsigned __int64)v137 / 8] = v715;
            // *(_DWORD *)((char *)&v119[-1] + v137 - 8) = v716;
            // *(_QWORD *)((char *)&v119[-1] + v137 - 4) = *(_QWORD *)v734;
            // v119->m128i_i32[(unsigned __int64)v137 / 4 - 3] = v735;
            l.v134 = 0_i64;
            // v119->m128i_i8[v137 - 8] = v710.m128_i8[0];
            return Some(223);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v124 = 1_i64;
            return Some(210);
        }
        210 => {
            l.v118 = ((l.v125.wrapping_add(((l.v128 as i64).wrapping_add(16_i64)))) as u64);
            l.v125 = (l.v125 as i64).wrapping_add(16_i64);
            return Some(194);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(if true { 213 } else { 220 });
        }
        213 => {
            // __asm { tzcnt   r9d, r8d }
            l.v131 = (-424_i64.wrapping_mul((l.v120 & ((l.v128 as i64).wrapping_add(0_i64)))));
            return Some(if (0_i64 == l.s2) { 214 } else { 216 });
        }
        214 => {
            return Some(220);
        }
        215 => {
            return Some(216);
        }
        216 => {
            // _R9 = (unsigned int)(_R8 - 1);
            // LOWORD(_R9) = _R8 & (_R8 - 1);
            // _R8 = (unsigned int)_R9;
            return Some(if (0_i64 == 0_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(199);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(212);
        }
        220 => {
            l.v132 = (l.v119.wrapping_add(l.v131));
            // memcpy: memcpy(&dest, &v132[-26], 0x1A0u);
            // v132[-26].m128i_i64[0] = v721;
            // v132[-26].m128i_i64[1] = v722;
            // v132[-25].m128i_i64[0] = v711;
            // v132[-25].m128i_i64[1] = v727.m128_u64[0];
            // v132[-24].m128i_i64[0] = (__int64)v717;
            // v132[-24].m128i_i64[1] = v712;
            // v132[-23].m128i_i64[0] = v728;
            // v132[-23].m128i_i64[1] = v729.m128_u64[0];
            // v132[-22].m128i_i64[0] = v4;
            // v132[-22].m128i_i64[1] = v127;
            // v132[-21].m128i_i64[0] = v4;
            // v132[-21].m128i_i64[1] = v713.m128i_i64[0];
            // v132[-20].m128i_i64[0] = v733;
            l.v4 = ((l.v723 as i64) as u64);
            // v132[-20].m128i_i64[1] = v723;
            // v132[-19].m128i_i32[0] = v681;
            // v132[-19].m128i_i32[1] = v686;
            // v132[-19].m128i_i64[1] = v648;
            // v132[-18].m128i_i64[0] = (__int64)v703[0];
            // v132[-18].m128i_i64[1] = v695;
            // v132[-17] = v732;
            // v132[-16] = v738;
            // v132[-15].m128i_i64[0] = v731.m128i_i64[0];
            // v132[-14].m128i_i64[1] = v962;
            // *(__m128i *)((char *)v132 - 232) = v961;
            // v132[-13] = v730;
            // v132[-12].m128i_i8[0] = ptra;
            // v132[-12].m128i_i8[1] = (char)v726;
            // v132[-12].m128i_i8[2] = v718;
            // v132[-12].m128i_i8[3] = v714.m128i_i8[0];
            // v132[-12].m128i_i8[4] = v706;
            // v132[-12].m128i_i8[5] = v126;
            // v132[-12].m128i_i8[6] = v704.m128_i8[0];
            // v132[-12].m128i_i8[7] = v690;
            // v132[-12].m128i_i64[1] = 0;
            // v132[-11].m128i_i64[0] = 8;
            // *(__m128i *)((char *)&v132[-11] + 8) = 0;
            // v132[-10].m128i_i64[1] = 4;
            // v132[-9].m128i_i64[0] = 0;
            // v132[-9].m128i_i64[1] = -1;
            // v132[-7].m128i_i64[0] = -1;
            // v132[-6].m128i_i32[2] = 0;
            // v132[-4].m128i_i32[3] = src[4];
            l.v136 = (0_i64 as i128);
            // *(__m128i *)((char *)v132 - 68) = _mm_loadu_si128((const __m128i *)&src[2]);
            // *(__m128i *)((char *)v132 - 84) = v136;
            // v132[-3].m128i_i64[0] = v115;
            // v132[-3].m128i_i64[1] = v651;
            // v132[-2].m128i_i64[0] = v715;
            // v132[-2].m128i_i32[2] = v716;
            // *(__int64 *)((char *)&v132[-2].m128i_i64[1] + 4) = *(_QWORD *)v734;
            // v132[-1].m128i_i32[1] = v735;
            // v132[-1].m128i_i8[8] = v710.m128_i8[0];
            return Some(if (0_i64 != 2_i64) { 221 } else { 222 });
        }
        221 => {
            // sub_732BB0(&dest);
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            // sub_612930(&v776, v135, v133, v134, _R8);
            // _R15 = (__int64)v644;
            return Some(if (0_i64 == 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(225);
        }
        225 => {
            panic!("runtime panic");
            return Some(226);
        }
        226 => {
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            l.v139 = 0_i64;
            l.v18 = 0_i64;
            return Some(227);
        }
        227 => {
            l.v140 = l.v13;
            l.v141 = l.s2;
            l.v142 = (0_i64 as u64);
            l.v144 = (0_i64 as i128);
            l.v145 = (0_i64 as i128);
            return Some(228);
        }
        228 => {
            return Some(if true { 229 } else { 237 });
        }
        229 => {
            l.v147 = ((l.v18 & (l.v142 as i64)) as u64);
            l.v148 = (0_i64 as i128);
            // _EDX = _mm_movemask_epi8(_mm_cmpeq_epi8(v148, v145));
            return Some(if (0_i64 != 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(237);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(if (0_i64 != 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(225);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v142 = ((l.i.wrapping_add(((l.v147 as i64).wrapping_add(16_i64)))) as u64);
            l.v141 = l.s2;
            return Some(228);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(if true { 239 } else { 246 });
        }
        239 => {
            // __asm { tzcnt   esi, edx }
            l.v31 = (-424_i64.wrapping_mul((l.v18 & ((l.v147 as i64).wrapping_add(0_i64)))));
            return Some(if (0_i64 == l.v141) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part6(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(246);
        }
        241 => {
            return Some(242);
        }
        242 => {
            // _RSI = (unsigned int)(_EDX - 1);
            // LOWORD(_RSI) = _EDX & (_EDX - 1);
            // _EDX = _RSI;
            return Some(if (0_i64 == 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(233);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(238);
        }
        246 => {
            l.v33 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 247 } else { 248 });
        }
        247 => {
            l.v33 = (0_i64 as u64);
            return Some(248);
        }
        248 => {
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) <= (l.v33 as i64)) { 249 } else { 251 });
        }
        249 => {
            return Some(250);
        }
        250 => {
            panic!("index out of bounds");
            return Some(251);
        }
        251 => {
            l.v30 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(123);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v150 = (l.v31.wrapping_add(l.v139));
            l.v151 = ((296_i64.wrapping_mul((l.v33 as i64))).wrapping_add(l.v30));
            l.v152 = (0_i64 as u64);
            return Some(if ((0_i64 > (l.v152 as i64)) && (0_i64 == 0_i64)) { 255 } else { 263 });
        }
        255 => {
            l.v153 = (0_i64 as u64);
            return Some(if ((l.v153 as i64) <= (l.v152 as i64)) { 256 } else { 258 });
        }
        256 => {
            return Some(703);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v154 = 0_i64;
            l.v155 = (432_i64.wrapping_mul((l.v152 as i64)));
            return Some(if (0_i64 != 0_i64) { 259 } else { 262 });
        }
        259 => {
            l.v156 = (l.v155.wrapping_add(l.v154));
            l.v157 = (0_i64 as i8);
            // *(_BYTE *)(v156 + 405) = v157;
            return Some(if ((l.v157 as i64) != 0_i64) { 260 } else { 261 });
        }
        260 => {
            l.v158 = (0_i64 as f32);
            // *(_QWORD *)(v156 + 328) = *(_QWORD *)(v643 + 280);
            // *(float *)(v156 + 336) = v158;
            // *(_BYTE *)(v156 + 412) = 1;
            l.v159 = (0_i64 as f64);
            // *(float *)&v159 = v159;
            // sub_BB7A10( v156, *(double *)_mm_cvtsi32_si128(*(_DWORD *)(v156 + 340)).m128i_i64, v159, *(double *)_mm_cvtsi32_si128(*(_DWORD *)(v156 + ...
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v649 = l.v150;
            l.v723 = ((l.v4 as i64) as u64);
            l.v55 = ((l.v643 as i64) as u64);
            return Some(if ((0_i64 != 0_i64) && ((0_i64 == 1_i64) && (0_i64 == 1_i64))) { 264 } else { 333 });
        }
        264 => {
            return Some(if (0_i64 == -1_i64) { 265 } else { 269 });
        }
        265 => {
            return Some(if (0_i64 > 0_i64) { 266 } else { 267 });
        }
        266 => {
            // free(*(void **)(v150 - 104));
            return Some(267);
        }
        267 => {
            // *(_QWORD *)(v150 - 112) = -1;
            // v776.m512i_i32[2] = *(_DWORD *)(v150 - 12);
            // v776.m512i_i64[0] = *(_QWORD *)(v150 - 20);
            // sub_C87AC0(v644, &v776, *(_QWORD *)(v643 + 552), *(_QWORD *)(v643 + 560), 0, 0.0);
            return Some(334);
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.s2a = 0_i64;
            l.v4 = (0_i64 as u64);
            l.v160 = 0_i64;
            return Some(if (((l.v160 == -1_i64) || ((0_i64 != (l.v4 as i64)) || (0_i64 != 0_i64))) && (0_i64 != 0_i64)) { 270 } else { 332 });
        }
        270 => {
            l.v161 = (0_i64 as i32);
            l.v162 = (0_i64 as i32);
            l.v163 = (0_i64 as i16);
            l.v696 = (l.v649.wrapping_sub(20_i64));
            l.v164 = (0_i64 as u64);
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v168 = (0_i64 as i128);
            l.v169 = (0_i64 as i128);
            return Some(271);
        }
        271 => {
            return Some(if true { 272 } else { 280 });
        }
        272 => {
            l.v170 = ((l.v167 & (l.v164 as i64)) as u64);
            l.v171 = (0_i64 as i128);
            // _EDI = _mm_movemask_epi8(_mm_cmpeq_epi8(v171, v169));
            return Some(if (0_i64 != 0_i64) { 273 } else { 275 });
        }
        273 => {
            return Some(280);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v55 = ((l.v643 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(334);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v164 = ((l.j.wrapping_add(((l.v170 as i64).wrapping_add(16_i64)))) as u64);
            return Some(271);
        }
        _ => None,
    }
}

// split-helper 8/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part7(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(if true { 282 } else { 291 });
        }
        282 => {
            // __asm { tzcnt   r8d, edi }
            l.v173 = (-3_i64.wrapping_mul((l.v167 & ((l.v170 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v161 as i64) == 0_i64) { 283 } else { 287 });
        }
        283 => {
            l.v174 = (l.v166.wrapping_add((8_i64.wrapping_mul(l.v173))));
            return Some(if (((l.v162 as i64) == 0_i64) && ((l.v163 as i64) == 0_i64)) { 284 } else { 286 });
        }
        284 => {
            return Some(291);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            // _R8 = (unsigned int)(_EDI - 1);
            // LOWORD(_R8) = _EDI & (_EDI - 1);
            // _EDI = _R8;
            return Some(if (0_i64 == 0_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(276);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(281);
        }
        291 => {
            l.v175 = (0_i64 as u64);
            l.v55 = ((l.v643 as i64) as u64);
            return Some(if ((l.v175 as i64) < 0_i64) { 292 } else { 331 });
        }
        292 => {
            l.v176 = 0_i64;
            l.v178 = ((480_i64.wrapping_mul((l.v175 as i64))) as i128);
            l.v177 = (480_i64.wrapping_mul((l.v175 as i64)));
            l.v51 = 0_i64;
            l.v179 = 0_i64;
            return Some(if (((0_i64 ^ 0_i64) | 0_i64) != 0_i64) { 293 } else { 294 });
        }
        293 => {
            panic!("BUG()");
            return Some(294);
        }
        294 => {
            l.v180 = (l.v177.wrapping_add(l.v176));
            l.v52 = 0_i64;
            return Some(if ((0_i64 == -1_i64) || (0_i64 == 0_i64)) { 295 } else { 296 });
        }
        295 => {
            l.v186 = (0_i64 != 0_i64);
            return Some(303);
        }
        296 => {
            l.v682 = (0_i64 as u64);
            l.v687 = 0_i64;
            l.v182 = 0_i64;
            l.v183 = (56_i64.wrapping_mul(l.v181));
            l.v184 = 0_i64;
            l.v185 = (0_i64 as u64);
            return Some(297);
        }
        297 => {
            return Some(if ((0_i64 == (l.v4 as i64)) && (0_i64 == 0_i64)) { 298 } else { 300 });
        }
        298 => {
            l.v186 = (0_i64 != 0_i64);
            return Some(302);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v185 = (l.v185 as i64).wrapping_add(1_i64) as u64;
            l.v184 = (l.v184 as i64).wrapping_add(56_i64);
            return Some(if (l.v183 != l.v184) { 297 } else { 301 });
        }
        301 => {
            l.v186 = (0_i64 != 0_i64);
            return Some(302);
        }
        302 => {
            l.v52 = l.v687;
            return Some(303);
        }
        303 => {
            return Some(if (0_i64 == 0_i64) { 304 } else { 305 });
        }
        304 => {
            // sub_9895B0(v52, j);
            return Some(305);
        }
        305 => {
            l.v55 = ((l.v643 as i64) as u64);
            return Some(if ((l.v186 as i64) != 0_i64) { 306 } else { 330 });
        }
        306 => {
            return Some(if (((l.v4 as i64) & -9223372036854775808_i64) == 0_i64) { 307 } else { 328 });
        }
        307 => {
            return Some(if ((l.v4 as i64) != 0_i64) { 308 } else { 314 });
        }
        308 => {
            l.v187 = 0_i64;
            return Some(if (l.v187 != 0_i64) { 309 } else { 311 });
        }
        309 => {
            l.v188 = l.v187;
            // memcpy: memcpy(v187, s2a, v4);
            return Some(315);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            panic!("allocation failed");
            return Some(313);
        }
        313 => {
            panic!("index out of bounds");
            return Some(314);
        }
        314 => {
            l.v188 = 1_i64;
            return Some(315);
        }
        315 => {
            l.v189 = l.v644;
            l.v190 = l.v649;
            return Some(if (l.v160 > 0_i64) { 316 } else { 317 });
        }
        316 => {
            // free(*(void **)(v649 - 104));
            l.v189 = l.v644;
            return Some(317);
        }
        317 => {
            // *(_QWORD *)(v649 - 112) = v4;
            // *(_QWORD *)(v649 - 104) = v188;
            // *(_QWORD *)(v649 - 96) = v4;
            l.v191 = (l.v649.wrapping_sub(20_i64));
            // v776.m512i_i32[2] = *(_DWORD *)(v696 + 8);
            // v776.m512i_i64[0] = *(_QWORD *)v696;
            l.v192 = l.v189;
            l.v193 = (0_i64 as i8);
            l.v194 = (0_i64 as i8);
            return Some(if ((l.v193 as i64) != 0_i64) { 318 } else { 322 });
        }
        318 => {
            l.v55 = ((l.v643 as i64) as u64);
            return Some(if ((l.v194 as i64) != 0_i64) { 319 } else { 321 });
        }
        319 => {
            l.v191 = (l.v649.wrapping_sub(20_i64));
            // v776.m512i_i32[2] = *(_DWORD *)(v696 + 8);
            // v776.m512i_i64[0] = *(_QWORD *)v696;
            l.v192 = l.v644;
            // sub_C87AC0(v644, &v776, s2a, v4, 1, 0.0);
            l.v190 = l.v649;
            return Some(324);
        }
        _ => None,
    }
}

// split-helper 9/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part8(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(326);
        }
        322 => {
            // v776.m512i_i32[2] = *(_DWORD *)(v696 + 8);
            // v776.m512i_i64[0] = *(_QWORD *)v696;
            l.v195 = ((l.v194 as i64) as i8);
            // sub_C87AC0(v192, &v776, s2a, v4, 1, 0.0);
            return Some(if ((l.v195 as i64) != 0_i64) { 323 } else { 325 });
        }
        323 => {
            return Some(324);
        }
        324 => {
            // v776.m512i_i32[2] = *(_DWORD *)(v191 + 8);
            // v776.m512i_i64[0] = *(_QWORD *)v191;
            // sub_C84140(v192, &v776);
            return Some(325);
        }
        325 => {
            // *(_BYTE *)(v190 - 8) = 0;
            l.v55 = ((l.v643 as i64) as u64);
            return Some(326);
        }
        326 => {
            return Some(334);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(329);
        }
        329 => {
            panic!("capacity overflow");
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
            l.v7 = ((l.v55 as i64) as u64);
            return Some(if (0_i64 == 0_i64) { 335 } else { 338 });
        }
        335 => {
            // _R15 = (__int64)v644;
            // _RBP = v689;
            return Some(336);
        }
        336 => {
            l.v12 = ((l.v725 as i64) as u64);
            return Some(1193);
        }
        337 => {
            return Some(338);
        }
        338 => {
            // _RBP = v689;
            l.v12 = ((l.v725 as i64) as u64);
            return Some(if (0_i64 != 1_i64) { 339 } else { 341 });
        }
        339 => {
            // _R15 = (__int64)v644;
            return Some(1193);
        }
        340 => {
            return Some(341);
        }
        341 => {
            // _R15 = (__int64)v644;
            return Some(if ((0_i64 == 1_i64) && (0_i64 != 0_i64)) { 342 } else { 1192 });
        }
        342 => {
            l.v771 = (l.v649.wrapping_sub(32_i64));
            l.v196 = (0_i64 as i32);
            l.v4 = (l.v644 as u64);
            l.v197 = (0_i64 as i32);
            l.v198 = (0_i64 as i16);
            l.v199 = 0_i64;
            l.v200 = 0_i64;
            l.s2b = l.v199;
            l.v706 = (l.v649.wrapping_sub(20_i64));
            l.v201 = (0_i64 as u64);
            l.v203 = 0_i64;
            l.v204 = 0_i64;
            l.v205 = (0_i64 as i128);
            l.v206 = (0_i64 as i128);
            return Some(343);
        }
        343 => {
            return Some(if true { 344 } else { 352 });
        }
        344 => {
            l.v208 = ((l.v204 & (l.v201 as i64)) as u64);
            l.v209 = (0_i64 as i128);
            // _EDX = _mm_movemask_epi8(_mm_cmpeq_epi8(v209, v206));
            return Some(if (0_i64 != 0_i64) { 345 } else { 347 });
        }
        345 => {
            return Some(352);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(if (0_i64 != 0_i64) { 349 } else { 351 });
        }
        349 => {
            // _R15 = (__int64)v644;
            // _RBP = v689;
            l.v7 = ((l.v643 as i64) as u64);
            return Some(336);
        }
        350 => {
            return Some(351);
        }
        351 => {
            l.v201 = ((l.k.wrapping_add(((l.v208 as i64).wrapping_add(16_i64)))) as u64);
            return Some(343);
        }
        352 => {
            l.v688 = l.v204;
            return Some(353);
        }
        353 => {
            return Some(if true { 354 } else { 363 });
        }
        354 => {
            // __asm { tzcnt   esi, edx }
            l.v211 = (-3_i64.wrapping_mul((l.v204 & ((l.v208 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v196 as i64) == 0_i64) { 355 } else { 359 });
        }
        355 => {
            l.v212 = (l.v203.wrapping_add((8_i64.wrapping_mul(l.v211))));
            return Some(if (((l.v197 as i64) == 0_i64) && ((l.v198 as i64) == 0_i64)) { 356 } else { 358 });
        }
        356 => {
            return Some(363);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            // _RSI = (unsigned int)(_EDX - 1);
            // LOWORD(_RSI) = _EDX & (_EDX - 1);
            // _EDX = _RSI;
            l.v204 = l.v688;
            return Some(if (0_i64 == 0_i64) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part9(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(348);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(353);
        }
        363 => {
            return Some(if ((0_i64 == 1_i64) && ((0_i64 == 0_i64) && (0_i64 != -1_i64))) { 364 } else { 1043 });
        }
        364 => {
            l.v691 = 0_i64;
            return Some(if (l.v691 == 0_i64) { 365 } else { 1042 });
        }
        365 => {
            l.v213 = 0_i64;
            return Some(if (l.v691 != 0_i64) { 366 } else { 379 });
        }
        366 => {
            l.v214 = 0_i64;
            l.v215 = 16_i64;
            l.v216 = 0_i64;
            return Some(367);
        }
        367 => {
            return Some(if true { 368 } else { 378 });
        }
        368 => {
            l.v217 = (0_i64 as u64);
            return Some(if ((l.v217 as i64) != 0_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(1044);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v218 = l.v213;
            return Some(if (0_i64 != 0_i64) { 372 } else { 374 });
        }
        372 => {
            return Some(1044);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v213 = l.v218;
            l.v216 = (l.v216 as i64).wrapping_add(1_i64) as i64;
            l.v215 = (l.v215 as i64).wrapping_add(24_i64);
            return Some(if (l.v691 == l.v216) { 375 } else { 377 });
        }
        375 => {
            return Some(380);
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
            l.v691 = 0_i64;
            return Some(380);
        }
        380 => {
            // _RBP = v689;
            l.v7 = ((l.v643 as i64) as u64);
            return Some(381);
        }
        381 => {
            l.v698 = l.v213;
            // _R15 = (__int64)v644;
            l.v718 = (0_i64 as u64);
            l.v4 = ((l.v718 as i64) as u64);
            return Some(if ((l.v718 as i64) == 0_i64) { 382 } else { 387 });
        }
        382 => {
            return Some(if (0_i64 == 0_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(1020);
        }
        384 => {
            return Some(385);
        }
        385 => {
            // v732.m128i_i64[0] = sub_B68380(v204);
            l.v278 = 8_i64;
            l.v721 = 0_i64;
            l.v722 = l.v721;
            return Some(397);
        }
        386 => {
            return Some(387);
        }
        387 => {
            // v732.m128i_i64[0] = sub_B68380(v204);
            l.v277 = 0_i64;
            l.s2e = (24_i64.wrapping_mul((l.v4 as i64)));
            l.v278 = 0_i64;
            return Some(if (l.v278 != 0_i64) { 388 } else { 1039 });
        }
        388 => {
            l.v721 = (l.v277.wrapping_add((56_i64.wrapping_mul((l.v4 as i64)))));
            l.v722 = l.v277;
            l.v279 = (l.v277.wrapping_add(16_i64));
            l.v280 = 0_i64;
            return Some(389);
        }
        389 => {
            l.v55 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 390 } else { 394 });
        }
        390 => {
            l.v282 = l.v278;
            l.v283 = 0_i64;
            l.v284 = 0_i64;
            return Some(if (l.v284 == 0_i64) { 391 } else { 393 });
        }
        391 => {
            return Some(183);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v281 = l.v284;
            // memcpy: memcpy(v284, v283, v55);
            l.v278 = l.v282;
            return Some(395);
        }
        394 => {
            l.v281 = 1_i64;
            return Some(395);
        }
        395 => {
            // *(_QWORD *)(v278 + v280) = v55;
            // *(_QWORD *)(v278 + v280 + 8) = v281;
            // *(_QWORD *)(v278 + v280 + 16) = v55;
            l.v280 = (l.v280 as i64).wrapping_add(24_i64);
            l.v279 = (l.v279 as i64).wrapping_add(7_i64);
            return Some(if (l.s2e != l.v280) { 389 } else { 396 });
        }
        396 => {
            // _R15 = (__int64)v644;
            // _RBP = v689;
            l.v4 = ((l.v718 as i64) as u64);
            return Some(397);
        }
        397 => {
            l.v739 = ((l.v4 as i64) as u64);
            l.v285 = ((l.v4 as i64) as u64);
            l.v286 = l.v278;
            l.v740 = l.v278;
            l.v741 = ((l.v4 as i64) as u64);
            l.v4 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 398 } else { 404 });
        }
        398 => {
            l.v611 = 0_i64;
            // sub_18AE00(&v739, v718, *(_QWORD *)(v649 - 168), 8, 24);
            l.v612 = ((l.v741 as i64) as u64);
            l.v286 = l.v740;
            l.v613 = 0_i64;
            l.v4 = (((l.v4 as i64).wrapping_neg()) as u64);
            l.v614 = (l.v611.wrapping_add(16_i64));
            l.v615 = 0_i64;
            return Some(399);
        }
        399 => {
            // sub_30DA80(&v776, *(v614 - 1), *v614);
            // v613[1].m128i_i64[0] = v776.m512i_i64[2];
            // *v613 = _mm_loadu_si128((const __m128i *)&v776);
            l.v615 = (l.v615 as i64).wrapping_sub(1_i64) as i64;
            l.v613 = (l.v613.wrapping_add(24_i64));
            l.v614 = (l.v614 as i64).wrapping_add(9_i64);
            return Some(if ((l.v4 as i64) != l.v615) { 399 } else { 400 });
        }
        _ => None,
    }
}

// split-helper 11/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part10(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            l.v285 = (((l.v612 as i64).wrapping_sub(l.v615)) as u64);
            // _R15 = (__int64)v644;
            // _RBP = v689;
            l.v741 = ((l.v285 as i64) as u64);
            return Some(if ((l.v285 as i64) == 0_i64) { 401 } else { 403 });
        }
        401 => {
            return Some(1017);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(408);
        }
        404 => {
            l.v741 = ((l.v285 as i64) as u64);
            return Some(if ((l.v285 as i64) == 0_i64) { 405 } else { 407 });
        }
        405 => {
            return Some(1017);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            l.v726 = 0_i64;
            // *(double *)v732.m128i_i64 = *(double *)v732.m128i_i64 * 0.006;
            l.ptrc = (0_i64 as i32);
            return Some(409);
        }
        409 => {
            return Some(if (2_i64 != 0_i64) { 410 } else { 1024 });
        }
        410 => {
            l.v684 = l.v286;
            return Some(if ((l.v718 as i64) == 0_i64) { 411 } else { 416 });
        }
        411 => {
            // v705.m128_u64[0] = 0;
            l.s2f = (0_i64 as u64);
            return Some(if ((l.s2f as i64) != 0_i64) { 412 } else { 414 });
        }
        412 => {
            return Some(660);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(423);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v4 = (0_i64 as u64);
            l.v304 = (0_i64 as u64);
            l.v305 = (l.v722 as u64);
            // _R15 = v721;
            return Some(417);
        }
        417 => {
            return Some(if (2_i64 != 0_i64) { 418 } else { 656 });
        }
        418 => {
            return Some(if ((0_i64 == (l.v304 as i64)) && (0_i64 == 0_i64)) { 419 } else { 651 });
        }
        419 => {
            // v705.m128_u64[0] = v305;
            l.s2f = (0_i64 as u64);
            return Some(if ((l.s2f as i64) != 0_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(660);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(if (0_i64 == 0_i64) { 424 } else { 427 });
        }
        424 => {
            return Some(425);
        }
        425 => {
            // _R15 = (__int64)v644;
            return Some(1006);
        }
        426 => {
            return Some(427);
        }
        427 => {
            l.v55 = (0_i64 as u64);
            l.s2g = 0_i64;
            l.v309 = (0_i64 as u64);
            l.v310 = 0_i64;
            l.v311 = 0_i64;
            l.v312 = (0_i64 as i128);
            l.si128 = (0_i64 as i128);
            return Some(428);
        }
        428 => {
            return Some(if true { 429 } else { 437 });
        }
        429 => {
            l.v315 = ((l.v311 & (l.v309 as i64)) as u64);
            l.v316 = (0_i64 as i128);
            // _R14D = _mm_movemask_epi8(_mm_cmpeq_epi8(v316, si128));
            return Some(if (0_i64 != 0_i64) { 430 } else { 432 });
        }
        430 => {
            return Some(437);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            // v320.m128i_i64[0] = -1;
            // _R15 = (__int64)v644;
            return Some(if (0_i64 != 0_i64) { 434 } else { 436 });
        }
        434 => {
            return Some(456);
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v309 = ((l.m.wrapping_add(((l.v315 as i64).wrapping_add(16_i64)))) as u64);
            return Some(428);
        }
        437 => {
            l.v654 = ((l.v315 as i64) as u64);
            // *(__m128i *)v703 = si128;
            // v710.m128_u64[0] = m;
            l.v714 = ((l.v316 as i64) as i128);
            return Some(438);
        }
        438 => {
            return Some(if true { 439 } else { 446 });
        }
        439 => {
            // __asm { tzcnt   r15d, r14d }
            // _R15 = v311 & (v315 + _R15);
            l.v318 = (l.v310.wrapping_sub((0_i64.wrapping_shl((6_i64 as u32)))));
            return Some(if (((l.v55 as i64) == 0_i64) && (0_i64 == 0_i64)) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part11(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(446);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v319 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v319 = ((((l.v319 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64)) as i32);
            l.v382 = (0_i64 != 0_i64);
            // _R14D = v319;
            l.v315 = ((l.v654 as i64) as u64);
            l.si128 = (0_i64 as i128);
            l.m = 0_i64;
            l.v316 = (0_i64 as i128);
            return Some(if ((l.v382 as i64) != 0_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(433);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(438);
        }
        446 => {
            l.v321 = (l.v311 & (0_i64.wrapping_sub(16_i64)));
            // si128.m128i_i64[0] = -1;
            l.v320 = (0_i64 as i128);
            // _BitScanReverse( &v322, _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)(v310 + v321)), (__m128i)-1LL)));
            // _EDX = _mm_movemask_epi8(v320) | 0x10000;
            // __asm { tzcnt   edx, edx }
            l.v325 = (128_i64 as i8);
            return Some(if ((((l.v322 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 447 } else { 448 });
        }
        447 => {
            // ++*(_QWORD *)(v649 - 64);
            l.v325 = (-1_i64 as i8);
            return Some(448);
        }
        448 => {
            // *(_BYTE *)(v310 + _R15) = v325;
            // *(_BYTE *)(v310 + v321 + 16) = v325;
            // --*(_QWORD *)(v649 - 56);
            l.v326 = 0_i64;
            // _R15 = (__int64)v644;
            return Some(if (l.v326 != -1_i64) { 449 } else { 455 });
        }
        449 => {
            l.v327 = 0_i64;
            l.v328 = 0_i64;
            l.v320 = (0_i64 as i128);
            l.v915 = ((l.v320 as i64) as i128);
            l.v329 = (0_i64 as i32);
            l.v749 = (0_i64 as u32);
            l.v748 = 0_i64;
            return Some(if (l.v326 != 0_i64) { 450 } else { 451 });
        }
        450 => {
            // free(v327);
            return Some(451);
        }
        451 => {
            return Some(if (l.v328 != -1_i64) { 452 } else { 454 });
        }
        452 => {
            l.s2h = ((l.v329 as i64) as i32);
            l.v330 = (0_i64 as f64);
            l.v905 = ((l.v915 as i64) as i128);
            l.v750 = l.v748;
            l.v751 = ((l.v749 as i64) as u32);
            return Some(465);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(456);
        }
        456 => {
            l.v331 = 0_i64;
            l.v332 = 0_i64;
            l.v742 = 0_i64;
            l.v743 = (4_i64 as i128);
            // LODWORD(src[1]) = *(_DWORD *)(v706 + 8);
            // src[0] = *(_QWORD *)v706;
            // sub_C86D90(&v776, _R15, src, v331, v332, *(double *)v320.m128i_i64, *(double *)si128.m128i_i64);
            l.v717 = 0_i64;
            l.v333 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 457 } else { 458 });
        }
        457 => {
            l.v333 = 0_i64;
            return Some(458);
        }
        458 => {
            l.v334 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 459 } else { 460 });
        }
        459 => {
            l.v334 = 0_i64;
            return Some(460);
        }
        460 => {
            return Some(if (l.v333 == 0_i64) { 461 } else { 493 });
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(if (l.v717 > 0_i64) { 463 } else { 464 });
        }
        463 => {
            // free(v334);
            return Some(464);
        }
        464 => {
            l.v328 = l.v742;
            l.v330 = (0_i64 as f64);
            l.v905 = ((l.v743 as i64) as i128);
            l.s2h = (0_i64 as i32);
            return Some(465);
        }
        465 => {
            l.v306 = (((l.v306 as i64) & !0xFFFF_FFFF_i64) | (l.v684 & 0xFFFF_FFFF_i64));
            // LODWORD(src[1]) = *(_DWORD *)(v706 + 8);
            // src[0] = *(_QWORD *)v706;
            // sub_C86D90(&v776, _R15, src, v684[1], v684[2], v330, *(double *)si128.m128i_i64);
            l.v394 = 0_i64;
            return Some(if (0_i64 > 0_i64) { 466 } else { 467 });
        }
        466 => {
            // free((void *)v776.m512i_i64[2]);
            return Some(467);
        }
        467 => {
            l.v4 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 468 } else { 472 });
        }
        468 => {
            l.v306 = 0_i64;
            l.v395 = 0_i64;
            return Some(if (l.v395 == 0_i64) { 469 } else { 471 });
        }
        469 => {
            return Some(312);
        }
        470 => {
            return Some(471);
        }
        471 => {
            l.v221 = (l.v395 as u64);
            // memcpy: memcpy(v395, v306, v4);
            return Some(473);
        }
        472 => {
            l.v221 = (1_i64 as u64);
            return Some(473);
        }
        473 => {
            // _RBP = *(_QWORD *)(v649 - 168);
            l.v308 = l.v698;
            return Some(if (0_i64 == 0_i64) { 474 } else { 475 });
        }
        474 => {
            // sub_18CCF0(v649 - 184, v698);
            l.v308 = l.v698;
            return Some(475);
        }
        475 => {
            l.v396 = 0_i64;
            l.v397 = (9_i64.wrapping_mul(0_i64));
            // *(_QWORD *)(v396 + 8 * v397) = v4;
            // *(_QWORD *)(v396 + 8 * v397 + 8) = v221;
            // *(_QWORD *)(v396 + 8 * v397 + 16) = v4;
            // *(_QWORD *)(v396 + 8 * v397 + 24) = v328;
            // *(__m128i *)(v396 + 8 * v397 + 32) = v905;
            // *(_DWORD *)(v396 + 8 * v397 + 48) = s2h;
            // *(_QWORD *)(v396 + 8 * v397 + 52) = v750;
            // *(_QWORD *)(v396 + 8 * v397 + 60) = v751;
            // *(_BYTE *)(v396 + 8 * v397 + 68) = v394 != -1;
            // *(_BYTE *)(v396 + 8 * v397 + 69) = 0;
            l.v4 = ((0_i64.wrapping_add(1_i64)) as u64);
            // *(_QWORD *)(v649 - 168) = _RBP + 1;
            // _R15 = (__int64)v644;
            l.v306 = (((l.v306 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64));
            return Some(if (l.v691 == 0_i64) { 476 } else { 478 });
        }
        476 => {
            return Some(670);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            l.v398 = ((l.v4 as i64) as u64);
            l.v221 = (0_i64 as u64);
            l.v399 = 0_i64;
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part12(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(if true { 481 } else { 490 });
        }
        481 => {
            return Some(if (0_i64 == (l.v221 as i64)) { 482 } else { 486 });
        }
        482 => {
            l.v400 = (0_i64 as i32);
            l.v308 = l.v698;
            return Some(if ((l.v400 as i64) == 0_i64) { 483 } else { 485 });
        }
        483 => {
            return Some(490);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v399 = (l.v399 as i64).wrapping_add(24_i64);
            return Some(if ((24_i64.wrapping_mul(l.v691)) == l.v399) { 487 } else { 489 });
        }
        487 => {
            return Some(491);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(480);
        }
        490 => {
            l.v306 = (((l.v306 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            return Some(491);
        }
        491 => {
            l.v4 = ((l.v398 as i64) as u64);
            return Some(670);
        }
        492 => {
            return Some(493);
        }
        493 => {
            l.v335 = (0_i64 as u64);
            l.v336 = l.v334;
            // v737.m128_u64[0] = (unsigned __int64)v334;
            // v766.m128_u64[0] = v335;
            return Some(494);
        }
        494 => {
            return Some(if (2_i64 != 0_i64) { 495 } else { 521 });
        }
        495 => {
            l.v33 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 496 } else { 497 });
        }
        496 => {
            l.v33 = (0_i64 as u64);
            return Some(497);
        }
        497 => {
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) <= (l.v33 as i64)) { 498 } else { 500 });
        }
        498 => {
            return Some(250);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v30 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 501 } else { 503 });
        }
        501 => {
            return Some(123);
        }
        502 => {
            return Some(503);
        }
        503 => {
            l.v55 = (0_i64 as u64);
            l.v337 = ((296_i64.wrapping_mul((l.v33 as i64))).wrapping_add(l.v30));
            return Some(if (0_i64 <= (l.v55 as i64)) { 504 } else { 506 });
        }
        504 => {
            return Some(514);
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v32 = 0_i64;
            return Some(if (0_i64 != l.v32) { 507 } else { 509 });
        }
        507 => {
            return Some(514);
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v338 = (0_i64 as u64);
            return Some(if ((l.v338 as i64) <= (l.v55 as i64)) { 510 } else { 512 });
        }
        510 => {
            return Some(313);
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v339 = 0_i64;
            l.v31 = (432_i64.wrapping_mul((l.v55 as i64)));
            return Some(if (0_i64 == 0_i64) { 513 } else { 519 });
        }
        513 => {
            return Some(514);
        }
        514 => {
            l.v336 = (l.v336 as i64).wrapping_add(12_i64);
            return Some(if (l.v336 == (l.v335 as i64)) { 515 } else { 517 });
        }
        515 => {
            return Some(462);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(494);
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(521);
        }
        _ => None,
    }
}

// split-helper 14/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part13(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(494);
        }
        521 => {
            l.v340 = (l.v31.wrapping_add(l.v339));
            return Some(match 0_i64 {
                0_i64 => 523, /* unrecovered variant at 0x7298c0 */
                2_i64 => 524, /* unrecovered variant at 0x7298c0 */
                3_i64 => 525, /* unrecovered variant at 0x7298c0 */
                4_i64 => 526, /* unrecovered variant at 0x7298c0 */
                5_i64 => 527, /* unrecovered variant at 0x7298c0 */
                1_i64 => 529, /* unrecovered variant at 0x7298c0 */
                6_i64 => 626, /* unrecovered variant at 0x7298c0 */
                _ => 650, /* unrecovered default arm at 0x7298c0 */
            });
        }
        522 => {
            return Some(523);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(526);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(514);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(if (0_i64 == -1_i64) { 530 } else { 531 });
        }
        530 => {
            // v764.m128_i32[0] = *((_DWORD *)v336 + 1);
            // v765.m128_u64[0] = 432 * v55;
            l.v344 = 0_i64;
            return Some(622);
        }
        531 => {
            l.v341 = 0_i64;
            return Some(if (l.v341 == 0_i64) { 532 } else { 537 });
        }
        532 => {
            l.v707 = (0_i64 as u64);
            l.v708 = 0_i64;
            l.v709 = 0_i64;
            // v736[0] = &byte_4;
            l.v355 = 0_i64;
            // v744.m128_i32[0] = 0;
            l.v356 = l.v644;
            return Some(if ((l.v34 as i64) <= (l.v33 as i64)) { 533 } else { 535 });
        }
        533 => {
            return Some(250);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(578);
        }
        536 => {
            return Some(537);
        }
        537 => {
            // v764.m128_i32[0] = *((_DWORD *)v336 + 1);
            // v765.m128_u64[0] = 432 * v55;
            l.v342 = 0_i64;
            l.v4 = ((8_i64.wrapping_mul(l.v341)) as u64);
            l.v343 = 0_i64;
            return Some(if (l.v343 == 0_i64) { 538 } else { 540 });
        }
        538 => {
            panic!("allocation failed");
            return Some(539);
        }
        539 => {
            panic!("index out of bounds");
            return Some(540);
        }
        540 => {
            l.v344 = l.v343;
            // memcpy: memcpy(v343, v342, 8 * v341);
            return Some(if (l.v341 != -1_i64) { 541 } else { 621 });
        }
        541 => {
            // _RBP = 8 * v341;
            l.v345 = 0_i64;
            return Some(if (l.v345 == 0_i64) { 542 } else { 544 });
        }
        542 => {
            return Some(640);
        }
        543 => {
            return Some(544);
        }
        544 => {
            l.v4 = (l.v345 as u64);
            l.v346 = 0_i64;
            l.v346 = (((l.v346 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64));
            // v744.m128_i32[0] = (int)v346;
            return Some(545);
        }
        545 => {
            // v736[0] = (void *)v344;
            // _RBP = 8 * v341;
            l.v353 = 0_i64;
            return Some(if (l.v353 == 0_i64) { 546 } else { 548 });
        }
        546 => {
            return Some(640);
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v707 = (l.v341 as u64);
            l.v708 = l.v353;
            l.v709 = 0_i64;
            l.v355 = 0_i64;
            l.v772 = (l.v4 as i64);
            l.v356 = l.v644;
            l.v357 = (((l.v4 as i64).wrapping_add(0_i64)) as u64);
            l.v719 = (((l.v4 as i64).wrapping_add(0_i64)) as u64);
            return Some(549);
        }
        549 => {
            l.v358 = (0_i64 as u64);
            l.v370 = (0_i64 as i32);
            return Some(if ((0_i64 <= (l.v358 as i64)) || (0_i64 != (l.v370 as i64))) { 550 } else { 552 });
        }
        550 => {
            return Some(556);
        }
        551 => {
            return Some(552);
        }
        552 => {
            l.v359 = (0_i64 as u64);
            return Some(if ((l.v359 as i64) <= (l.v358 as i64)) { 553 } else { 554 });
        }
        553 => {
            panic!("index out of bounds");
            return Some(554);
        }
        554 => {
            l.v360 = 0_i64;
            l.v354 = 0_i64;
            return Some(if (l.v354 == 2_i64) { 555 } else { 559 });
        }
        555 => {
            return Some(556);
        }
        556 => {
            return Some(if (l.v355 == (l.v707 as i64)) { 557 } else { 558 });
        }
        557 => {
            l.v369 = (0_i64 as i32);
            // sub_1BAFC0(&v707, v354, v357);
            l.v370 = ((l.v369 as i64) as i32);
            l.v357 = ((l.v719 as i64) as u64);
            l.v353 = l.v708;
            return Some(558);
        }
        558 => {
            // *((_DWORD *)v353 + 2 * v355) = v358;
            // *((_DWORD *)v353 + 2 * v355++ + 1) = v370;
            l.v709 = l.v355;
            l.v356 = l.v644;
            return Some(571);
        }
        559 => {
            l.v720 = (((l.v720 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            l.v361 = ((880_i64.wrapping_mul((l.v358 as i64))).wrapping_add(l.v360));
            // LODWORD(v703[0]) = *(_DWORD *)(v361 + 592);
            l.v757 = (0_i64 as i32);
            l.v756 = 0_i64;
            l.v656 = (0_i64 as i8);
            l.v754 = 0_i64;
            l.v755 = (0_i64 as i32);
            l.s2j = (0_i64 as u32);
            l.v752 = 0_i64;
            l.v753 = (0_i64 as i32);
            l.v362 = (0_i64 as i128);
            l.v913 = (0_i64 as i128);
            l.v912 = ((l.v362 as i64) as i128);
            l.v914 = 0_i64;
            // v727.m128_i32[0] = v354;
            // memcpy: memcpy(src, (const void *)(v361 + 340), sizeof(src));
            // v710.m128_i16[0] = *(_WORD *)(v361 + 852);
            l.v758 = 0_i64;
            l.v759 = (0_i64 as i32);
            // v714.m128i_i64[0] = *(_QWORD *)(v361 + 692);
            // memcpy: memcpy(&v961, (const void *)(v361 + 700), 0x90u);
            l.v911 = 0_i64;
            l.v910 = (0_i64 as i128);
            l.v363 = (0_i64 as i32);
            l.v711 = ((((l.v711 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            // v704.m128_i8[0] = *(_BYTE *)(v361 + 871);
            // *(_OWORD *)v906 = *(_OWORD *)(v361 + 504);
            l.v907 = (0_i64 as i128);
            l.v908 = (0_i64 as i128);
            l.v909 = (0_i64 as i128);
            // v713.m128i_i8[0] = *(_BYTE *)(v361 + 872);
            l.v730 = (0_i64 as i128);
            l.v729 = (0_i64 as i128);
            l.v728 = (0_i64 as i128);
            l.v364 = 0_i64;
            l.v712 = 0_i64;
            // v738.m128i_i64[0] = *(_QWORD *)(v361 + 844);
            l.v731 = (0_i64 as i128);
            // v776.m512i_i32[0] = v727.m128_i32[0];
            // *(__int64 *)((char *)v776.m512i_i64 + 4) = v364;
            // *(__int64 *)((char *)&v776.m512i_i64[5] + 4) = v914;
            // *(_OWORD *)((char *)&v776.m512i_u64[3] + 4) = v913;
            // *(_OWORD *)((char *)&v776.m512i_u64[1] + 4) = v912;
            // memcpy: memcpy((char *)&v776.m512i_u64[6] + 4, src, 0x90u);
            l.v784 = ((l.v759 as i64) as i32);
            // *(_QWORD *)&v783[1] = v758;
            l.v785 = ((l.v363 as i64) as i32);
            l.v786 = ((l.v711 as i64) as i32);
            l.v365 = (0_i64 as i128);
            l.v366 = (0_i64 as i128);
            l.v790 = ((l.v909 as i64) as i128);
            l.v789 = ((l.v366 as i64) as i128);
            l.v788 = ((l.v365 as i64) as i128);
            l.v787 = (0_i64 as i128);
            l.v791 = ((l.v910 as i64) as i128);
            l.v792 = l.v911;
            l.v363 = ((((l.v363 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64)) as i32);
            l.v793 = ((((l.v793 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as i128);
            l.v793 = ((((l.v793 as i64) & 0xFFFF_FFFF_i64) | ((l.v757 as i64).wrapping_shl(32))) as i128);
            // *(_QWORD *)((char *)&v793 + 4) = v756;
            l.v794 = l.v712;
            l.v795 = l.v754;
            l.v796 = ((l.v755 as i64) as i32);
            l.v797 = ((l.s2j as i64) as u32);
            l.v798 = l.v752;
            l.v799 = ((l.v753 as i64) as i32);
            l.v800 = ((l.v730 as i64) as i128);
            l.v801 = ((l.v729 as i64) as i128);
            l.v802 = ((l.v728 as i64) as i128);
            l.v803 = 0_i64;
            // memcpy: memcpy(v804, &v961, 0x90u);
            l.v825 = 0_i64;
            l.v826 = (0_i64 as i16);
            // *(__m128i *)v827 = _mm_load_si128(&v731);
            // v827[16] = v656;
            // v827[17] = v704.m128_i8[0];
            l.v828 = ((((l.v828 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64)) as i32);
            return Some(if (((l.v363 as i64) & 251_i64) != 0_i64) { 560 } else { 567 });
        }
        _ => None,
    }
}

// split-helper 15/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part14(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            l.v763 = ((l.v796 as i64) as i32);
            l.v762 = l.v795;
            l.v760 = 0_i64;
            l.v761 = (((((l.v793 as i64) as u64) >> 32) as i64) as u32);
            l.v372 = (0_i64 as i32);
            l.v374 = 0_i64;
            return Some(if (l.v374 == 0_i64) { 561 } else { 562 });
        }
        561 => {
            l.v657 = (l.v371 as u32);
            // sub_1BAFC0(v649 - 160, v373, v371);
            l.v371 = (l.v657 as i64);
            return Some(562);
        }
        562 => {
            l.v375 = 0_i64;
            // *(_DWORD *)(v375 + 8 * v374) = v372;
            // *(_DWORD *)(v375 + 8 * v374 + 4) = v371;
            // *(_QWORD *)(v649 - 144) = v374 + 1;
            l.v376 = 0_i64;
            return Some(if (0_i64 == l.v742) { 563 } else { 564 });
        }
        563 => {
            l.v380 = (l.v371 as u32);
            // sub_18D3C0(&v742);
            l.v371 = (l.v380 as i64);
            return Some(564);
        }
        564 => {
            l.v377 = 0_i64;
            l.v378 = (9_i64.wrapping_mul(l.v376));
            // *(_DWORD *)(v743.m128i_i64[0] + 4 * v378) = v372;
            // *(_DWORD *)(v377 + 4 * v378 + 4) = v371;
            // *(_DWORD *)(v377 + 4 * v378 + 8) = _mm_cvtsi128_si32(_mm_cvtsi32_si128(s2j));
            // *(_DWORD *)(v377 + 4 * v378 + 20) = v763;
            // *(_QWORD *)(v377 + 4 * v378 + 12) = v762;
            // *(_QWORD *)(v377 + 4 * v378 + 24) = v760;
            l.v354 = (l.v761 as i64);
            // *(_DWORD *)(v377 + 4 * v378 + 32) = v761;
            // v743.m128i_i64[1] = v376 + 1;
            l.v379 = l.v709;
            return Some(if (l.v709 == (l.v707 as i64)) { 565 } else { 566 });
        }
        565 => {
            l.v381 = (l.v371 as i32);
            // sub_1BAFC0(&v707, v354, v371);
            l.v371 = (((l.v371 as i64) & !0xFFFF_FFFF_i64) | ((l.v381 as i64) & 0xFFFF_FFFF_i64));
            return Some(566);
        }
        566 => {
            l.v353 = l.v708;
            // *((_DWORD *)v708 + 2 * v379) = v372;
            // *((_DWORD *)v353 + 2 * v379 + 1) = v371;
            l.v355 = (l.v379.wrapping_add(1_i64));
            l.v709 = l.v355;
            l.v356 = l.v644;
            l.v357 = ((l.v719 as i64) as u64);
            return Some(570);
        }
        567 => {
            l.v368 = l.v709;
            l.v356 = l.v644;
            return Some(if (l.v709 == (l.v707 as i64)) { 568 } else { 569 });
        }
        568 => {
            // sub_1BAFC0(&v707, v354, v367);
            return Some(569);
        }
        569 => {
            l.v353 = l.v708;
            // *((_DWORD *)v708 + 2 * v368) = v358;
            // *((_DWORD *)v353 + 2 * v368 + 1) = v720;
            l.v355 = (l.v368.wrapping_add(1_i64));
            l.v709 = l.v355;
            l.v357 = ((l.v719 as i64) as u64);
            return Some(570);
        }
        570 => {
            return Some(571);
        }
        571 => {
            l.v4 = ((l.v4 as i64).wrapping_add(8_i64) as u64);
            return Some(if ((l.v4 as i64) != (l.v357 as i64)) { 549 } else { 572 });
        }
        572 => {
            // free(v772);
            l.v33 = (0_i64 as u64);
            l.v34 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 573 } else { 574 });
        }
        573 => {
            l.v33 = (0_i64 as u64);
            return Some(574);
        }
        574 => {
            l.v31 = 0_i64;
            l.v32 = 0_i64;
            return Some(if ((l.v34 as i64) <= (l.v33 as i64)) { 575 } else { 577 });
        }
        575 => {
            return Some(250);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(578);
        }
        578 => {
            l.v383 = 0_i64;
            l.v30 = (296_i64.wrapping_mul((l.v33 as i64)));
            return Some(if (0_i64 == -1_i64) { 579 } else { 581 });
        }
        579 => {
            return Some(123);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v384 = (l.v30.wrapping_add(l.v383));
            return Some(if ((0_i64 > (l.v55 as i64)) && (0_i64 == l.v32)) { 582 } else { 616 });
        }
        582 => {
            l.v385 = (0_i64 as u64);
            return Some(if ((l.v385 as i64) <= (l.v55 as i64)) { 583 } else { 585 });
        }
        583 => {
            return Some(957);
        }
        584 => {
            return Some(585);
        }
        585 => {
            l.v386 = 0_i64;
            return Some(if (0_i64 == 1_i64) { 586 } else { 615 });
        }
        586 => {
            l.v387 = (l.v31.wrapping_add(l.v386));
            return Some(if (l.v355 != 1_i64) { 587 } else { 602 });
        }
        587 => {
            l.v55 = ((l.v707 as i64) as u64);
            l.v391 = l.v708;
            return Some(if ((l.v355 != 0_i64) && (0_i64 == 1_i64)) { 588 } else { 596 });
        }
        588 => {
            return Some(if (0_i64 > 0_i64) { 589 } else { 590 });
        }
        589 => {
            // free(*(void **)(v387 + 232));
            return Some(590);
        }
        590 => {
            // *(_QWORD *)(v387 + 224) = v55;
            // *(_QWORD *)(v387 + 232) = v391;
            // *(_QWORD *)(v387 + 240) = v355;
            return Some(591);
        }
        591 => {
            l.v382 = (0_i64 != 0_i64);
            // _R15 = (__int64)v644;
            l.v334 = 0_i64;
            return Some(592);
        }
        592 => {
            l.v335 = (0_i64 as u64);
            return Some(if (!((l.v382 as i64) != 0_i64)) { 593 } else { 594 });
        }
        593 => {
            // free(v736[0]);
            return Some(594);
        }
        594 => {
            return Some(514);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(if ((l.v707 as i64) == 0_i64) { 597 } else { 599 });
        }
        597 => {
            return Some(591);
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v392 = l.v708;
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part15(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            // free(v392);
            return Some(591);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v388 = (0_i64 as i32);
            l.v389 = (0_i64 as i32);
            l.v390 = (0_i64 as i32);
            return Some(match (l.v390 as i64) {
                3_i64 => 604, /* unrecovered variant at 0x7298c0 */
                2_i64 => 606, /* unrecovered variant at 0x7298c0 */
                1_i64 => 608, /* unrecovered variant at 0x7298c0 */
                _ => 612, /* unrecovered default arm at 0x7298c0 */
            });
        }
        603 => {
            return Some(604);
        }
        604 => {
            l.v393 = 0_i64;
            // *(_DWORD *)(v393 + 32) = v388;
            // *(_DWORD *)(v393 + 36) = v389;
            return Some(614);
        }
        605 => {
            return Some(606);
        }
        606 => {
            // *(_DWORD *)(v387 + 212) = v388;
            // *(_DWORD *)(v387 + 216) = v389;
            return Some(614);
        }
        607 => {
            return Some(608);
        }
        608 => {
            return Some(if (0_i64 > 0_i64) { 609 } else { 610 });
        }
        609 => {
            // free(*(void **)(v387 + 232));
            return Some(610);
        }
        610 => {
            // *(_QWORD *)(v387 + 224) = -1;
            // *(_DWORD *)(v387 + 232) = v388;
            // *(_DWORD *)(v387 + 236) = v389;
            return Some(614);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(614);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(if ((l.v707 as i64) == 0_i64) { 617 } else { 619 });
        }
        617 => {
            return Some(591);
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v392 = l.v708;
            return Some(600);
        }
        620 => {
            return Some(621);
        }
        621 => {
            return Some(622);
        }
        622 => {
            l.v352 = 0_i64;
            return Some(if (l.v352 == 0_i64) { 623 } else { 624 });
        }
        623 => {
            panic!("allocation failed");
            return Some(624);
        }
        624 => {
            l.v4 = (l.v352 as u64);
            // *v352 = v344;
            l.v341 = 1_i64;
            // v744.m128_i32[0] = 0;
            return Some(545);
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.v347 = 0_i64;
            l.v4 = (4_i64 as u64);
            l.v55 = (0_i64 as u64);
            l.s2i = 0_i64;
            return Some(if (l.s2i != 0_i64) { 627 } else { 631 });
        }
        627 => {
            // _RBP = v347[1];
            l.v348 = ((12_i64.wrapping_mul(l.s2i)) as u64);
            l.v349 = 0_i64;
            return Some(if (l.v349 == 0_i64) { 628 } else { 630 });
        }
        628 => {
            return Some(639);
        }
        629 => {
            return Some(630);
        }
        630 => {
            l.v55 = (l.v349 as u64);
            // memcpy: memcpy(v349, (const void *)_RBP, v348);
            l.v334 = 0_i64;
            return Some(631);
        }
        631 => {
            l.v655 = 0_i64;
            return Some(if (l.v655 != 0_i64) { 632 } else { 636 });
        }
        632 => {
            // _RBP = v347[4];
            l.v348 = ((4_i64.wrapping_mul(l.v655)) as u64);
            l.v350 = 0_i64;
            return Some(if (l.v350 == 0_i64) { 633 } else { 635 });
        }
        633 => {
            return Some(639);
        }
        634 => {
            return Some(635);
        }
        635 => {
            l.v4 = (l.v350 as u64);
            // memcpy: memcpy(v350, (const void *)_RBP, v348);
            l.v334 = 0_i64;
            return Some(636);
        }
        636 => {
            // v703[0] = (void *)v4;
            l.v4 = (0_i64 as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 637 } else { 643 });
        }
        637 => {
            // _RBP = v347[7];
            l.v348 = ((4_i64.wrapping_mul((l.v4 as i64))) as u64);
            l.v351 = 0_i64;
            return Some(if (l.v351 == 0_i64) { 638 } else { 642 });
        }
        638 => {
            return Some(639);
        }
        639 => {
            panic!("allocation failed");
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part16(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            panic!("allocation failed");
            return Some(641);
        }
        641 => {
            panic!("index out of bounds");
            return Some(642);
        }
        642 => {
            // v736[0] = v351;
            // memcpy: memcpy(v351, (const void *)_RBP, 4 * v4);
            // _R15 = (__int64)v644;
            l.v334 = 0_i64;
            return Some(644);
        }
        643 => {
            // v736[0] = &byte_4;
            // _R15 = (__int64)v644;
            return Some(644);
        }
        644 => {
            return Some(if (l.s2i != 0_i64) { 645 } else { 646 });
        }
        645 => {
            // free((void *)v55);
            return Some(646);
        }
        646 => {
            return Some(if (l.v655 != 0_i64) { 647 } else { 648 });
        }
        647 => {
            // free(v703[0]);
            return Some(648);
        }
        648 => {
            l.v382 = (0_i64 != 0_i64);
            return Some(592);
        }
        649 => {
            return Some(650);
        }
        650 => {
            return Some(651);
        }
        651 => {
            l.v305 = ((l.v305 as i64).wrapping_add(56_i64) as u64);
            return Some(if ((l.v305 as i64) != 0_i64) { 652 } else { 654 });
        }
        652 => {
            return Some(417);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(656);
        }
        655 => {
            return Some(417);
        }
        656 => {
            // v705.m128_u64[0] = 0;
            l.s2f = (0_i64 as u64);
            return Some(if ((l.s2f as i64) == 0_i64) { 657 } else { 659 });
        }
        657 => {
            return Some(423);
        }
        658 => {
            return Some(659);
        }
        659 => {
            return Some(660);
        }
        660 => {
            l.v306 = 0_i64;
            // _R15 = 72 * s2f;
            l.v221 = (0_i64 as u64);
            l.v307 = (0_i64 as u64);
            l.v4 = (0_i64 as u64);
            // _RBP = 0;
            return Some(661);
        }
        661 => {
            return Some(if ((0_i64 != (l.v307 as i64)) || (0_i64 != 0_i64)) { 662 } else { 666 });
        }
        662 => {
            // ++_RBP;
            l.v4 = ((l.v4 as i64).wrapping_add(72_i64) as u64);
            return Some(if (0_i64 == (l.v4 as i64)) { 663 } else { 665 });
        }
        663 => {
            return Some(423);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(661);
        }
        666 => {
            // _R15 = (__int64)v644;
            l.v308 = l.v698;
            l.v4 = ((l.s2f as i64) as u64);
            l.v306 = (((l.v306 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64));
            return Some(if (l.v691 != 0_i64) { 667 } else { 669 });
        }
        667 => {
            return Some(479);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(670);
        }
        670 => {
            return Some(if (0_i64 == 0_i64) { 671 } else { 673 });
        }
        671 => {
            l.v405 = (0_i64 as f64);
            // v714.m128i_i64[0] = 0;
            l.v306 = (((l.v306 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            // LODWORD(v703[0]) = 1039200497;
            l.v406 = (0_i64 as i128);
            l.v710 = ((l.v406 as i64) as i128);
            return Some(684);
        }
        672 => {
            return Some(673);
        }
        673 => {
            return Some(if (0_i64 >= (l.v4 as i64)) { 674 } else { 676 });
        }
        674 => {
            return Some(1198);
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v401 = (0_i64 as f64);
            return Some(if ((l.v306 & 0_i64) != 0_i64) { 677 } else { 678 });
        }
        677 => {
            l.v401 = (0_i64 as f64);
            return Some(678);
        }
        678 => {
            // *(double *)v714.m128i_i64 = v401;
            l.v306 = (((l.v306 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
            l.v658 = (0_i64 as f64);
            l.v402 = 0_i64;
            l.v403 = 0_i64;
            return Some(if (l.v402 == 0_i64) { 679 } else { 680 });
        }
        679 => {
            l.v403 = 0_i64;
            l.v402 = 7_i64;
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part17(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            // sub_BDB190(&v776, v403, v402);
            return Some(if (0_i64 != 0_i64) { 681 } else { 682 });
        }
        681 => {
            l.v404 = (0_i64 as i32);
            return Some(683);
        }
        682 => {
            l.v404 = (1039200497_i64 as i32);
            return Some(683);
        }
        683 => {
            // LODWORD(v703[0]) = v404;
            l.v407 = (0_i64 as i128);
            l.v406 = (0_i64 as i128);
            l.v710 = (0_i64 as i128);
            l.v4 = (0_i64 as u64);
            l.v405 = ((l.v658 as i64) as f64);
            return Some(684);
        }
        684 => {
            l.v408 = ((((l.v405 as i64).wrapping_mul(0_i64)).wrapping_add(0_i64)) as f64);
            return Some(if (0_i64 >= (l.v4 as i64)) { 685 } else { 686 });
        }
        685 => {
            panic!("index out of bounds");
            return Some(686);
        }
        686 => {
            l.v409 = 0_i64;
            l.v32 = (9_i64.wrapping_mul(0_i64));
            l.v410 = 0_i64;
            return Some(if (l.v410 != 0_i64) { 687 } else { 704 });
        }
        687 => {
            l.v659 = ((l.v408 as i64) as f64);
            l.v269 = 0_i64;
            l.v221 = ((36_i64.wrapping_mul(l.v410)) as u64);
            l.v411 = 0_i64;
            return Some(if (l.v411 != 0_i64) { 688 } else { 701 });
        }
        688 => {
            l.v412 = l.v411;
            // memcpy: memcpy(v411, v269, v221);
            l.v414 = (0_i64 as i128);
            l.v413 = ((0_i64.wrapping_mul((l.v659 as i64))) as f32);
            // *(double *)v414.m128_u64 = *(double *)v714.m128i_i64 * -0.75 + 1.0;
            // v414.m128_f32[0] = *(double *)v414.m128_u64;
            l.v415 = (0_i64 as i128);
            l.v416 = l.v412;
            return Some(689);
        }
        689 => {
            l.v420 = (0_i64 as u64);
            return Some(if ((0_i64 > (l.v420 as i64)) && (0_i64 == 0_i64)) { 690 } else { 698 });
        }
        690 => {
            l.v421 = (0_i64 as u64);
            return Some(if ((l.v421 as i64) <= (l.v420 as i64)) { 691 } else { 692 });
        }
        691 => {
            panic!("index out of bounds");
            return Some(692);
        }
        692 => {
            l.v422 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 693 } else { 697 });
        }
        693 => {
            l.v417 = (0_i64 as f32);
            l.v418 = (0_i64 as i128);
            l.v419 = (0_i64 as f32);
            l.v423 = ((880_i64.wrapping_mul((l.v420 as i64))).wrapping_add(l.v422));
            // *(_BYTE *)(v423 + 284) = 1;
            return Some(if (l.v306 != 0_i64) { 694 } else { 695 });
        }
        694 => {
            // _mm_storel_ps((double *)(v423 + 616), v710);
            // *(_DWORD *)(v423 + 624) = v703[0];
            l.v417 = (((l.v417 as i64).wrapping_add((l.v413 as i64))) as f32);
            l.v418 = (0_i64 as i128);
            l.v419 = (((l.v419 as i64).wrapping_mul(0_i64)) as f32);
            return Some(696);
        }
        695 => {
            // *(_DWORD *)(v423 + 624) = v416[5];
            // *(_QWORD *)(v423 + 616) = *(_QWORD *)(v416 + 3);
            return Some(696);
        }
        696 => {
            // *(float *)(v423 + 628) = v417;
            // _mm_storel_ps((double *)(v423 + 596), v418);
            // *(float *)(v423 + 604) = v419;
            return Some(697);
        }
        697 => {
            return Some(698);
        }
        698 => {
            l.v416 = (l.v416 as i64).wrapping_add(9_i64);
            return Some(if (l.v416 != (l.v412.wrapping_add((l.v221 as i64)))) { 689 } else { 699 });
        }
        699 => {
            // free(v412);
            l.v408 = ((l.v659 as i64) as f64);
            l.v4 = (0_i64 as u64);
            l.v32 = (9_i64.wrapping_mul(0_i64));
            return Some(705);
        }
        700 => {
            return Some(701);
        }
        701 => {
            panic!("allocation failed");
            return Some(702);
        }
        702 => {
            panic!("allocation failed");
            return Some(703);
        }
        703 => {
            panic!("index out of bounds");
            return Some(704);
        }
        704 => {
            return Some(705);
        }
        705 => {
            return Some(if (l.v306 != 0_i64) { 706 } else { 854 });
        }
        706 => {
            return Some(if (0_i64 >= (l.v4 as i64)) { 707 } else { 708 });
        }
        707 => {
            panic!("index out of bounds");
            return Some(708);
        }
        708 => {
            l.v424 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 709 } else { 853 });
        }
        709 => {
            l.v425 = (l.v424.wrapping_add((8_i64.wrapping_mul(l.v32))));
            return Some(if (0_i64 == 1_i64) { 710 } else { 852 });
        }
        710 => {
            l.v382 = (0_i64 != 0_i64);
            l.v660 = ((l.v408 as i64) as f64);
            // v713.m128i_i32[0] = (int)v306;
            return Some(if (!((l.v382 as i64) != 0_i64)) { 711 } else { 713 });
        }
        711 => {
            return Some(752);
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(if (0_i64 == 1_i64) { 714 } else { 718 });
        }
        714 => {
            l.v426 = (((l.v426 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            l.v427 = (0_i64 as u32);
            return Some(if (0_i64 != 0_i64) { 715 } else { 717 });
        }
        715 => {
            return Some(746);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(718);
        }
        718 => {
            l.v428 = 0_i64;
            return Some(if (l.v428 == 0_i64) { 719 } else { 721 });
        }
        719 => {
            panic!("allocation failed");
            return Some(1135);
        }
        _ => None,
    }
}

// split-helper 19/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part18(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            l.v429 = l.v428;
            // memset: memset(v428, 255, (size_t)&stru_10000);
            l.v430 = (l.v429.wrapping_add(3_i64));
            l.v431 = 0_i64;
            return Some(722);
        }
        722 => {
            return Some(if (2_i64 != 0_i64) { 723 } else { 743 });
        }
        723 => {
            l.s2k = ((l.v431.wrapping_add((0_i64.wrapping_add((0_i64.wrapping_neg()))))) as f64);
            l.v432 = 0_i64;
            l.v433 = (0_i64 as f64);
            return Some(724);
        }
        724 => {
            return Some(if (2_i64 != 0_i64) { 725 } else { 734 });
        }
        725 => {
            l.v435 = (((l.v433 as i64).wrapping_mul(0_i64)) as f64);
            return Some(if ((l.v435 as i64) < 0_i64) { 726 } else { 732 });
        }
        726 => {
            l.v434 = (0_i64 as f64);
            // v430[4 * v432++] = (int)fmin(255.0, fmax(0.0, sub_1FA1E30(v434 * 255.0)));
            return Some(if (l.v432 == 128_i64) { 727 } else { 729 });
        }
        727 => {
            return Some(738);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(730);
        }
        730 => {
            l.v433 = (0_i64 as f64);
            return Some(724);
        }
        731 => {
            return Some(732);
        }
        732 => {
            return Some(734);
        }
        733 => {
            return Some(724);
        }
        734 => {
            // v430[4 * v432++] = 0;
            return Some(if (l.v432 != 128_i64) { 735 } else { 737 });
        }
        735 => {
            return Some(730);
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v431 = (l.v431 as i64).wrapping_add(1_i64) as i64;
            l.v430 = (l.v430 as i64).wrapping_add(512_i64);
            return Some(if (l.v431 != 128_i64) { 739 } else { 741 });
        }
        739 => {
            return Some(722);
        }
        740 => {
            return Some(741);
        }
        741 => {
            return Some(743);
        }
        742 => {
            return Some(722);
        }
        743 => {
            l.v436 = l.v724;
            l.v437 = 0_i64;
            l.v439 = ((l.v438 as i64) as u32);
            // v776.m512i_i64[3] = 0x8000000080LL;
            // v776.m512i_i64[0] = (__int64)&stru_10000;
            // v776.m512i_i64[1] = (__int64)v429;
            // v776.m512i_i64[2] = (__int64)&stru_10000;
            // v776.m512i_i8[32] = 0;
            // sub_C05020(v436, v773, v437, v438, &v776, 1);
            // free(v429);
            l.v426 = 0_i64;
            l.v440 = l.v436;
            l.v427 = ((l.v441 as i64) as u32);
            l.v442 = 0_i64;
            return Some(if (l.v442 != 0_i64) { 744 } else { 745 });
        }
        744 => {
            // *(_BYTE *)(v442 + 64) = 1;
            return Some(745);
        }
        745 => {
            // *(_DWORD *)(v689 + 488) = 1;
            // *(_DWORD *)(v689 + 492) = v426;
            // *(_DWORD *)(v689 + 496) = v427;
            // _R15 = (__int64)v644;
            return Some(746);
        }
        746 => {
            l.v935 = (4_i64 as i32);
            l.v936 = 4575657222473777152_i64;
            l.v937 = (1065353216_i64 as i32);
            // _mm_storel_ps((double *)v938, (__m128)0x3F800000u);
            // v938[4] = 0;
            // *(_QWORD *)&v938[2] = 0;
            l.v939 = (0_i64 as i128);
            l.v940 = (0_i64 as i128);
            l.v941 = (0_i64 as i128);
            l.v957 = (257_i64 as i16);
            // dest.m128i_i32[0] = 0;
            // dest.m128i_i32[3] = 0;
            l.v919 = (0_i64 as i32);
            l.v920 = (0_i64 as i32);
            l.v921 = (0_i64 as i32);
            l.v922 = (0_i64 as i32);
            l.v923 = (0_i64 as i32);
            l.v924 = (0_i64 as i32);
            l.v925 = (0_i64 as i32);
            l.v926 = (0_i64 as i32);
            l.v927 = (0_i64 as i32);
            l.v928 = (0_i64 as i32);
            l.v929 = (0_i64 as i32);
            l.v930 = (0_i64 as i32);
            l.v955 = (0_i64 as i16);
            l.v931 = (0_i64 as i32);
            l.v942 = (1065353216_i64 as i128);
            l.v958 = (0_i64 as i32);
            l.v943 = 4916664156846522368_i64;
            l.v952 = (0_i64 as i128);
            l.v951 = (0_i64 as i128);
            l.v950 = (0_i64 as i128);
            l.v949 = (0_i64 as i128);
            l.v948 = (0_i64 as i128);
            l.v947 = (0_i64 as i128);
            l.v946 = (0_i64 as i128);
            l.v945 = (0_i64 as i128);
            l.v944 = (0_i64 as i128);
            l.v953 = (0_i64 as i32);
            l.v934 = (2_i64 as i8);
            l.v932 = (0_i64 as i32);
            l.v933 = (2_i64 as i32);
            l.v960 = (0_i64 as i8);
            l.v954 = (1065353216_i64 as i32);
            l.v959 = (131072_i64 as i32);
            l.v956 = 16777217_i64;
            // v704.m128_i32[0] = sub_BC7660(v724, *(_QWORD *)(_R15 + 1272), &dest);
            l.s2l = (l.v443 as u32);
            // sub_C04440(_R15, v704.m128_u32[0], v443, 0, (unsigned int)v426, v427);
            l.v450 = 0_i64;
            return Some(if (l.v450 == 0_i64) { 747 } else { 748 });
        }
        747 => {
            // sub_1BAFC0(v649 - 160, v445, v444);
            return Some(748);
        }
        748 => {
            l.v451 = 0_i64;
            l.v452 = (0_i64 as i32);
            // *(_DWORD *)(v451 + 8 * v450) = v704.m128_i32[0];
            // *(_DWORD *)(v451 + 8 * v450 + 4) = s2l;
            // *(_QWORD *)(v649 - 144) = v450 + 1;
            l.v453 = 0_i64;
            // *(__int64 *)((char *)v776.m512i_i64 + 4) = __PAIR64__(s2l, v452);
            // v776.m512i_i32[0] = 2;
            l.v454 = (0_i64 as f64);
            l.v461 = 0_i64;
            // v776.m512i_i32[2] = *(_DWORD *)(v771 + 8);
            // v776.m512i_i64[0] = *(_QWORD *)v771;
            // sub_BC5DA0(v461, &v776, &v774, v776.m512i_i64[0], v462, v463);
            l.v464 = (0_i64 as u64);
            return Some(if (0_i64 >= (l.v464 as i64)) { 749 } else { 751 });
        }
        749 => {
            return Some(1041);
        }
        750 => {
            return Some(751);
        }
        751 => {
            l.v465 = 0_i64;
            l.v32 = (9_i64.wrapping_mul(0_i64));
            // *(_DWORD *)(v465 + 8 * v32 + 48) = 1;
            // *(_DWORD *)(v465 + 8 * v32 + 60) = v775;
            // *(_QWORD *)(v465 + 8 * v32 + 52) = v774;
            l.v4 = (0_i64 as u64);
            l.v306 = (((l.v306 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
            return Some(752);
        }
        752 => {
            return Some(if (0_i64 >= (l.v4 as i64)) { 753 } else { 755 });
        }
        753 => {
            return Some(641);
        }
        754 => {
            return Some(755);
        }
        755 => {
            // *(_BYTE *)(*(_QWORD *)(v649 - 176) + 8 * v32 + 69) = 1;
            // LODWORD(src[1]) = *(_DWORD *)(v706 + 8);
            // src[0] = *(_QWORD *)v706;
            // sub_C86D90(&v776, _R15, src, v684[1], v684[2], *(double *)v406.m128_u64, v408);
            l.v466 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 756 } else { 757 });
        }
        756 => {
            l.v406 = (0_i64 as i128);
            l.v32 = (9_i64.wrapping_mul(0_i64));
            l.v408 = ((l.v660 as i64) as f64);
            return Some(849);
        }
        757 => {
            l.v467 = 0_i64;
            l.v468 = (0_i64 as f32);
            l.v469 = (4286578688_i64 as i128);
            l.v470 = (0_i64 as i128);
            l.v471 = (0_i64 as i128);
            l.v32 = (9_i64.wrapping_mul(0_i64));
            l.v408 = ((l.v660 as i64) as f64);
            return Some(if (0_i64 != 0_i64) { 758 } else { 843 });
        }
        758 => {
            l.s2m = (0_i64.wrapping_add((12_i64.wrapping_mul(0_i64))));
            l.v472 = ((0_i64 & 0xFFFF_i64) as u64);
            l.v473 = 0_i64;
            l.v474 = (0_i64 as u64);
            // v704.m128_u64[0] = (unsigned __int64)&v473[37 * LOWORD(src[1])];
            l.v475 = (296_i64.wrapping_mul((l.v474 as i64)));
            // v731.m128i_i64[0] = *(_QWORD *)(_R15 + 6592);
            // v738.m128i_i64[0] = *(_QWORD *)(_R15 + 6584);
            l.v712 = 0_i64;
            l.v711 = (0_i64 as u64);
            l.v469 = (4286578688_i64 as i128);
            l.v468 = (0_i64 as f32);
            l.v476 = 0_i64;
            l.v470 = (0_i64 as i128);
            l.v471 = (0_i64 as i128);
            return Some(759);
        }
        759 => {
            return Some(if true { 760 } else { 826 });
        }
        _ => None,
    }
}

// split-helper 20/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part19(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            l.v477 = (0_i64 as u64);
            l.v478 = 0_i64;
            return Some(if ((l.v474 as i64) <= (l.v472 as i64)) { 761 } else { 763 });
        }
        761 => {
            return Some(826);
        }
        762 => {
            return Some(763);
        }
        763 => {
            return Some(if (0_i64 == -1_i64) { 764 } else { 766 });
        }
        764 => {
            return Some(830);
        }
        765 => {
            return Some(766);
        }
        766 => {
            l.v479 = ((l.v472 as i64) as u64);
            return Some(if (0_i64 != (l.v472 as i64)) { 767 } else { 769 });
        }
        767 => {
            return Some(830);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(if ((l.v479 as i64) >= (l.v474 as i64)) { 771 } else { 773 });
        }
        771 => {
            return Some(839);
        }
        772 => {
            return Some(773);
        }
        773 => {
            l.v481 = (37_i64.wrapping_mul((l.v479 as i64)));
            return Some(if (0_i64 == -1_i64) { 774 } else { 776 });
        }
        774 => {
            return Some(839);
        }
        775 => {
            return Some(776);
        }
        776 => {
            l.v482 = 0_i64;
            return Some(777);
        }
        777 => {
            l.v476 = (l.v476 as i64).wrapping_add(3_i64);
            return Some(if ((0_i64 <= (l.v477 as i64)) || (0_i64 != l.v478)) { 778 } else { 780 });
        }
        778 => {
            return Some(821);
        }
        779 => {
            return Some(780);
        }
        780 => {
            l.v483 = (0_i64 as u64);
            return Some(if ((l.v483 as i64) <= (l.v477 as i64)) { 781 } else { 782 });
        }
        781 => {
            panic!("index out of bounds");
            return Some(782);
        }
        782 => {
            l.v484 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 783 } else { 785 });
        }
        783 => {
            return Some(821);
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v485 = ((432_i64.wrapping_mul((l.v477 as i64))).wrapping_add(l.v484));
            l.v486 = (0_i64 as i32);
            return Some(if ((l.v486 as i64) == 3_i64) { 786 } else { 817 });
        }
        786 => {
            l.v489 = 0_i64;
            l.v487 = (l.v489.wrapping_add(24_i64));
            l.v488 = (l.v489.wrapping_add(28_i64));
            return Some(787);
        }
        787 => {
            l.v490 = (0_i64 as u64);
            return Some(if (0_i64 <= (l.v490 as i64)) { 788 } else { 790 });
        }
        788 => {
            return Some(821);
        }
        789 => {
            return Some(790);
        }
        790 => {
            l.v31 = 0_i64;
            return Some(if (l.v31 != 0_i64) { 791 } else { 793 });
        }
        791 => {
            return Some(821);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(if ((l.v711 as i64) <= (l.v490 as i64)) { 794 } else { 795 });
        }
        794 => {
            panic!("index out of bounds");
            return Some(795);
        }
        795 => {
            l.v31 = (280_i64.wrapping_mul((l.v490 as i64)));
            return Some(if (0_i64 == -1_i64) { 796 } else { 798 });
        }
        796 => {
            return Some(821);
        }
        797 => {
            return Some(798);
        }
        798 => {
            return Some(if (((l.v474 as i64) <= (l.v472 as i64)) || ((0_i64 == -1_i64) || (0_i64 != (l.v472 as i64)))) { 799 } else { 806 });
        }
        799 => {
            l.v492 = (0_i64 as u64);
            l.v491 = (0_i64 as u64);
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part20(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            return Some(if ((0_i64 == -1_i64) || ((0_i64 & 0xFFFF_i64) != (l.v472 as i64))) { 801 } else { 805 });
        }
        801 => {
            l.v491 = (l.v491 as i64).wrapping_add(1_i64) as u64;
            l.v492 = ((l.v492 as i64).wrapping_add(296_i64) as u64);
            return Some(if (l.v475 == (l.v492 as i64)) { 802 } else { 804 });
        }
        802 => {
            l.v491 = (-1_i64 as u64);
            return Some(805);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(800);
        }
        805 => {
            return Some(806);
        }
        806 => {
            return Some(if ((l.v491 as i64) >= (l.v474 as i64)) { 807 } else { 808 });
        }
        807 => {
            l.v491 = (0_i64 as u64);
            return Some(808);
        }
        808 => {
            return Some(if ((l.v491 as i64) >= (l.v474 as i64)) { 809 } else { 810 });
        }
        809 => {
            panic!("index out of bounds");
            return Some(810);
        }
        810 => {
            l.v719 = ((l.v474 as i64) as u64);
            l.v727 = ((l.v471 as i64) as i128);
            // *(float *)&v728 = v468;
            l.v729 = ((l.v470 as i64) as i128);
            l.v720 = l.v466;
            // v730.m128i_i32[0] = v469.m128i_i32[0];
            l.v717 = l.v467;
            return Some(if (0_i64 == -1_i64) { 811 } else { 813 });
        }
        811 => {
            return Some(1138);
        }
        812 => {
            return Some(813);
        }
        813 => {
            l.v493 = (l.v712.wrapping_add(l.v31));
            l.v764 = (0_i64 as i128);
            l.v765 = (0_i64 as i128);
            l.v744 = (0_i64 as i128);
            // *(_OWORD *)v736 = v493[65];
            l.v766 = (0_i64 as i128);
            l.v737 = (0_i64 as i128);
            // sub_C29A20(&v776, &v473[37 * v491], v477, v478);
            l.v494 = (0_i64 as i128);
            l.v495 = (0_i64 as i128);
            l.v496 = (0_i64 as i128);
            l.v497 = (0_i64 as i128);
            l.v498 = (0_i64 as i128);
            l.v469 = (0_i64 as i128);
            l.v499 = (0_i64 as i128);
            l.v500 = (0_i64 as i128);
            l.v501 = (0_i64 as i128);
            l.v502 = (0_i64 as i128);
            l.v503 = (0_i64 as i128);
            l.v504 = (0_i64 as i128);
            l.v505 = (0_i64 as i128);
            l.v506 = (0_i64 as i128);
            l.v507 = (0_i64 as i128);
            l.v508 = (0_i64 as i128);
            l.v509 = (0_i64 as i128);
            l.v510 = (0_i64 as i128);
            l.v511 = (0_i64 as i128);
            l.v468 = (0_i64 as f32);
            // *(float *)v469.m128i_i32 = fmaxf( fmaxf( fmaxf( fmaxf( fmaxf( fmaxf( fmaxf( fmaxf(*(float *)v730.m128i_i32, v498.m128_f32[0]), v501.m128_...
            l.v512 = (0_i64 as i128);
            l.v513 = (0_i64 as i128);
            l.v514 = (0_i64 as i128);
            l.v515 = (0_i64 as i128);
            l.v516 = (0_i64 as i128);
            l.v6 = (0_i64 as i128);
            l.v5 = (0_i64 as i128);
            l.v517 = (0_i64 as i128);
            l.v471 = (0_i64 as i128);
            l.v470 = (0_i64 as i128);
            l.v467 = l.v717;
            l.v32 = (9_i64.wrapping_mul(0_i64));
            l.v408 = ((l.v660 as i64) as f64);
            l.v466 = l.v720;
            l.v474 = ((l.v719 as i64) as u64);
            return Some(if (l.v476 == l.s2m) { 814 } else { 816 });
        }
        814 => {
            return Some(844);
        }
        815 => {
            return Some(816);
        }
        816 => {
            return Some(825);
        }
        817 => {
            return Some(if ((l.v486 as i64) == 1_i64) { 818 } else { 820 });
        }
        818 => {
            l.v487 = (l.v485.wrapping_add(53_i64));
            l.v488 = (l.v485.wrapping_add(54_i64));
            return Some(787);
        }
        819 => {
            return Some(820);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(if (l.v476 == l.s2m) { 822 } else { 824 });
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
            return Some(759);
        }
        826 => {
            return Some(if ((l.v474 as i64) == 0_i64) { 827 } else { 829 });
        }
        827 => {
            return Some(184);
        }
        828 => {
            return Some(829);
        }
        829 => {
            return Some(830);
        }
        830 => {
            l.v480 = (0_i64 as u64);
            l.v479 = (0_i64 as u64);
            return Some(831);
        }
        831 => {
            return Some(if ((0_i64 != -1_i64) && ((0_i64 & 0xFFFF_i64) == (l.v472 as i64))) { 832 } else { 834 });
        }
        832 => {
            return Some(770);
        }
        833 => {
            return Some(834);
        }
        834 => {
            l.v479 = (l.v479 as i64).wrapping_add(1_i64) as u64;
            l.v480 = ((l.v480 as i64).wrapping_add(296_i64) as u64);
            return Some(if (l.v475 != (l.v480 as i64)) { 831 } else { 835 });
        }
        835 => {
            return Some(if ((l.v474 as i64) == 0_i64) { 836 } else { 838 });
        }
        836 => {
            return Some(184);
        }
        837 => {
            return Some(838);
        }
        838 => {
            return Some(839);
        }
        839 => {
            l.v482 = l.v473;
            return Some(if (0_i64 == -1_i64) { 840 } else { 841 });
        }
        _ => None,
    }
}

// split-helper 22/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part21(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            panic!("runtime panic");
            return Some(841);
        }
        841 => {
            return Some(777);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(if (l.v466 != 0_i64) { 845 } else { 846 });
        }
        845 => {
            // v730.m128i_i32[0] = v469.m128i_i32[0];
            l.v729 = ((l.v470 as i64) as i128);
            // *(float *)&v728 = v468;
            l.v727 = ((l.v471 as i64) as i128);
            // free(v467);
            l.v471 = ((l.v727 as i64) as i128);
            l.v468 = (0_i64 as f32);
            l.v470 = ((l.v729 as i64) as i128);
            l.v469 = (0_i64 as i128);
            l.v408 = ((l.v660 as i64) as f64);
            l.v32 = (9_i64.wrapping_mul(0_i64));
            return Some(846);
        }
        846 => {
            l.v406 = (0_i64 as i128);
            l.v306 = (((l.v306 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
            return Some(if (0_i64 >= (l.v468 as i64)) { 847 } else { 848 });
        }
        847 => {
            l.v518 = (0_i64 as i128);
            // *(float *)v469.m128i_i32 = fmaxf( *(float *)v469.m128i_i32 - v468, fmaxf( v518.m128_f32[0], _mm_shuffle_ps(v518, v518, 85).m128_f32[0])) ...
            l.v406 = ((l.v469 as i64) as i128);
            return Some(848);
        }
        848 => {
            return Some(849);
        }
        849 => {
            l.v519 = (0_i64 as u64);
            return Some(if (0_i64 >= (l.v519 as i64)) { 850 } else { 851 });
        }
        850 => {
            panic!("index out of bounds");
            return Some(851);
        }
        851 => {
            // *(_DWORD *)(*(_QWORD *)(v649 - 176) + 8 * v32 + 64) = _mm_cvtsi128_si32((__m128i)v406);
            l.v4 = (0_i64 as u64);
            return Some(852);
        }
        852 => {
            return Some(853);
        }
        853 => {
            return Some(854);
        }
        854 => {
            return Some(if (0_i64 >= (l.v4 as i64)) { 855 } else { 856 });
        }
        855 => {
            panic!("index out of bounds");
            return Some(856);
        }
        856 => {
            l.v520 = 0_i64;
            return Some(if (0_i64 == 1_i64) { 857 } else { 963 });
        }
        857 => {
            l.v521 = (l.v520.wrapping_add((8_i64.wrapping_mul(l.v32))));
            return Some(if (0_i64 != 0_i64) { 858 } else { 962 });
        }
        858 => {
            l.v55 = (0_i64 as u64);
            l.v4 = (0_i64 as u64);
            return Some(if (l.v306 != 0_i64) { 859 } else { 945 });
        }
        859 => {
            l.v661 = ((l.v408 as i64) as f64);
            // LODWORD(src[1]) = *(_DWORD *)(v706 + 8);
            // src[0] = *(_QWORD *)v706;
            // sub_C86D90(&v776, _R15, src, v684[1], v684[2], *(double *)v406.m128_u64, v408);
            return Some(if (0_i64 == -1_i64) { 860 } else { 862 });
        }
        860 => {
            return Some(890);
        }
        861 => {
            return Some(862);
        }
        862 => {
            l.v522 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 863 } else { 864 });
        }
        863 => {
            // free((void *)v776.m512i_i64[2]);
            return Some(864);
        }
        864 => {
            return Some(if (0_i64 == 0_i64) { 865 } else { 867 });
        }
        865 => {
            return Some(890);
        }
        866 => {
            return Some(867);
        }
        867 => {
            l.v523 = (0_i64 as u64);
            l.v525 = 0_i64;
            l.v31 = 0_i64;
            l.v526 = (0_i64 as i128);
            l.v527 = (0_i64 as i128);
            l.v528 = ((0_i64 & 0xFFFF_i64) as u64);
            return Some(868);
        }
        868 => {
            return Some(if true { 869 } else { 877 });
        }
        869 => {
            l.v530 = ((l.v31 & (l.v523 as i64)) as u64);
            l.v531 = (0_i64 as i128);
            // _R10D = _mm_movemask_epi8(_mm_cmpeq_epi8(v531, v527));
            return Some(if (0_i64 != 0_i64) { 870 } else { 872 });
        }
        870 => {
            return Some(877);
        }
        871 => {
            return Some(872);
        }
        872 => {
            return Some(873);
        }
        873 => {
            return Some(if (0_i64 != 0_i64) { 874 } else { 876 });
        }
        874 => {
            return Some(890);
        }
        875 => {
            return Some(876);
        }
        876 => {
            l.v523 = ((l.n.wrapping_add(((l.v530 as i64).wrapping_add(16_i64)))) as u64);
            return Some(868);
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(if true { 879 } else { 888 });
        }
        879 => {
            // __asm { tzcnt   r11d, r10d }
            l.v533 = (-3_i64.wrapping_mul((l.v31 & ((l.v530 as i64).wrapping_add(0_i64)))));
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) == 0_i64) { 880 } else { 884 });
        }
        _ => None,
    }
}

// split-helper 23/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part22(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            l.v534 = (l.v525.wrapping_add((8_i64.wrapping_mul(l.v533))));
            return Some(if (((((0_i64 as u64) >> 32) as i64) == 0_i64) && ((0_i64 & 0xFFFF_i64) == 0_i64)) { 881 } else { 883 });
        }
        881 => {
            return Some(888);
        }
        882 => {
            return Some(883);
        }
        883 => {
            return Some(884);
        }
        884 => {
            // _R11 = (unsigned int)(_R10D - 1);
            // LOWORD(_R11) = _R10D & (_R10D - 1);
            // _R10D = _R11;
            return Some(if (0_i64 == 0_i64) { 885 } else { 887 });
        }
        885 => {
            return Some(873);
        }
        886 => {
            return Some(887);
        }
        887 => {
            return Some(878);
        }
        888 => {
            l.v536 = (0_i64 as u64);
            return Some(if (((l.v536 as i64) >= 0_i64) || ((0_i64.wrapping_mul(0_i64)) >= 0_i64)) { 889 } else { 891 });
        }
        889 => {
            return Some(890);
        }
        890 => {
            l.v535 = (0_i64 as i8);
            l.v32 = (9_i64.wrapping_mul(0_i64));
            return Some(944);
        }
        891 => {
            l.v538 = 0_i64;
            l.v539 = (0_i64 as u64);
            // v731.m128i_i32[0] = v4;
            return Some(if ((l.v539 as i64) <= (0_i64 & 0xFFFF_i64)) { 892 } else { 897 });
        }
        892 => {
            return Some(if ((l.v539 as i64) == 0_i64) { 893 } else { 896 });
        }
        893 => {
            return Some(894);
        }
        894 => {
            l.v528 = (-1_i64 as u64);
            return Some(908);
        }
        895 => {
            return Some(896);
        }
        896 => {
            return Some(901);
        }
        897 => {
            return Some(if ((0_i64 != -1_i64) && (0_i64 == (0_i64 & 0xFFFF_i64))) { 898 } else { 900 });
        }
        898 => {
            return Some(908);
        }
        899 => {
            return Some(900);
        }
        900 => {
            return Some(901);
        }
        901 => {
            l.v553 = 0_i64;
            l.v554 = (0_i64 as u64);
            return Some(902);
        }
        902 => {
            return Some(if ((0_i64 == -1_i64) || (0_i64 != (0_i64 & 0xFFFF_i64))) { 903 } else { 907 });
        }
        903 => {
            l.v554 = (l.v554 as i64).wrapping_add(1_i64) as u64;
            l.v553 = (l.v553 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v539 as i64))) == l.v553) { 904 } else { 906 });
        }
        904 => {
            return Some(894);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(902);
        }
        907 => {
            l.v528 = ((l.v554 as i64) as u64);
            return Some(908);
        }
        908 => {
            return Some(if ((l.v528 as i64) >= (l.v539 as i64)) { 909 } else { 910 });
        }
        909 => {
            l.v528 = (0_i64 as u64);
            return Some(910);
        }
        910 => {
            return Some(if ((l.v528 as i64) >= (l.v539 as i64)) { 911 } else { 912 });
        }
        911 => {
            panic!("index out of bounds");
            return Some(912);
        }
        912 => {
            return Some(if (0_i64 == -1_i64) { 913 } else { 915 });
        }
        913 => {
            return Some(1138);
        }
        914 => {
            return Some(915);
        }
        915 => {
            // *(_OWORD *)s2o = *(_OWORD *)(*(_QWORD *)(v537 + v31 + 80) + (v522 << 6) + 48);
            // sub_C29A20(&v776, 296 * v528 + v538, LODWORD(src[0]), HIDWORD(src[0]));
            l.v557 = (0_i64 as u64);
            return Some(if (0_i64 >= (l.v557 as i64)) { 916 } else { 917 });
        }
        916 => {
            panic!("index out of bounds");
            return Some(917);
        }
        917 => {
            l.v558 = (0_i64 as i128);
            l.v559 = (0_i64 as i128);
            l.s2p = (0_i64 as i128);
            l.v704 = (0_i64 as i128);
            // v713.m128i_i32[0] = *(_DWORD *)(*(_QWORD *)(v649 - 176) + 72 * _RBP + 64);
            l.v560 = (0_i64 as u32);
            l.v561 = (0_i64 as u32);
            l.v562 = 0_i64;
            // sub_C29A20(&v776, v562, v560, v561);
            l.v568 = ((((l.v568 as i64) & 0xFFFF_FFFF_i64) | (0_i64.wrapping_shl(32))) as f64);
            l.v567 = ((l.s2p as i64) as i128);
            // *(float *)&v568 = *(float *)&v776.m512i_i32[12] - s2p.m128_f32[0];
            l.v569 = (0_i64 as i128);
            l.v570 = (0_i64 as i128);
            l.v571 = ((((l.v571 as i64) & 0xFFFF_FFFF_i64) | (0_i64.wrapping_shl(32))) as f64);
            // *(float *)&v571 = fsqrt( _mm_shuffle_ps(v570, v570, 85).m128_f32[0] + (float)((float)(*(float *)&v568 * *(float *)&v568) + v570.m128_f32[...
            return Some(if (0_i64 > 0_i64) { 918 } else { 919 });
        }
        918 => {
            l.v572 = (0_i64 as i128);
            // v572.m128_f32[0] = fminf(*(float *)v713.m128i_i32, *(float *)&v571 * 0.5) / *(float *)&v571;
            // *(float *)&v568 = *(float *)&v568 * v572.m128_f32[0];
            l.v569 = (0_i64 as i128);
            // v567.m128_f32[0] = s2p.m128_f32[0] + *(float *)&v568;
            l.s2p = ((l.v567 as i64) as i128);
            l.v704 = (0_i64 as i128);
            return Some(919);
        }
        919 => {
            l.v573 = 0_i64;
            // sub_C29A20(src, v573, *(unsigned int *)(v649 - 32), *(unsigned int *)(v649 - 28));
            // sub_3F8010(&v776, src);
            l.v574 = (0_i64 as i128);
            l.v575 = (0_i64 as i128);
            l.v704 = (0_i64 as i128);
            l.v580 = 0_i64;
            l.v581 = 0_i64;
            // *(_QWORD *)&v588 = 1065353216;
            return Some(if (l.v581 != 0_i64) { 920 } else { 921 });
        }
        _ => None,
    }
}

// split-helper 24/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part23(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        920 => {
            // *(_QWORD *)&v588 = *(unsigned int *)(v581 + 352);
            // *(float *)&v588 = fmaxf(*(float *)&v588, 0.001);
            return Some(921);
        }
        921 => {
            l.s2q = (0_i64 as f32);
            l.v589 = 0_i64;
            l.v4 = (0_i64 as u64);
            l.v590 = 0_i64;
            return Some(if (l.v590 != 0_i64) { 922 } else { 923 });
        }
        922 => {
            l.v595 = ((((l.v595 as i64) & 0xFFFF_FFFF_i64) | (((((l.v661 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            // *(float *)&v595 = v661;
            // *(float *)&v595 = (float)((float)((float)(*(float *)&v595 * 0.15000001) + 1.2) * (float)(*(float *)v713.m128i_i32 + *(float *)v713.m128i_...
            l.v598 = ((l.v704 as i64) as i128);
            // _mm_storel_ps((double *)(v590 + 328), v704);
            // *(_QWORD *)&v596 = _mm_movehl_ps(v598, v598).m128_u64[0];
            // *(_DWORD *)(v590 + 336) = LODWORD(v596);
            // *(_DWORD *)(v590 + 352) = LODWORD(v595);
            // *(_DWORD *)(v590 + 356) = LODWORD(v595);
            // *(_DWORD *)(v590 + 360) = 1065353216;
            // *(_BYTE *)(v590 + 412) = 1;
            return Some(923);
        }
        923 => {
            l.v599 = 0_i64;
            l.v600 = 0_i64;
            l.v32 = (9_i64.wrapping_mul(0_i64));
            return Some(if (l.v600 != 0_i64) { 924 } else { 943 });
        }
        924 => {
            l.v601 = (0_i64 as i32);
            return Some(match (l.v601 as i64) {
                3_i64 => 926, /* unrecovered variant at 0x7298c0 */
                2_i64 => 928, /* unrecovered variant at 0x7298c0 */
                1_i64 => 930, /* unrecovered variant at 0x7298c0 */
                _ => 940, /* unrecovered default arm at 0x7298c0 */
            });
        }
        925 => {
            return Some(926);
        }
        926 => {
            l.v604 = 0_i64;
            l.v602 = (l.v604.wrapping_add(32_i64));
            l.v603 = (l.v604.wrapping_add(36_i64));
            return Some(936);
        }
        927 => {
            return Some(928);
        }
        928 => {
            l.v602 = (l.v600.wrapping_add(212_i64));
            l.v603 = (l.v600.wrapping_add(216_i64));
            return Some(936);
        }
        929 => {
            return Some(930);
        }
        930 => {
            return Some(if (0_i64 == -1_i64) { 931 } else { 932 });
        }
        931 => {
            l.v602 = (l.v600.wrapping_add(232_i64));
            l.v603 = (l.v600.wrapping_add(236_i64));
            return Some(935);
        }
        932 => {
            return Some(if (0_i64 == 0_i64) { 933 } else { 934 });
        }
        933 => {
            panic!("index out of bounds");
            return Some(934);
        }
        934 => {
            l.v602 = 0_i64;
            l.v603 = (l.v602.wrapping_add(1_i64));
            return Some(935);
        }
        935 => {
            return Some(936);
        }
        936 => {
            l.v605 = 0_i64;
            l.v32 = (9_i64.wrapping_mul(0_i64));
            return Some(if (l.v605 != 0_i64) { 937 } else { 938 });
        }
        937 => {
            // _mm_storel_ps((double *)(v605 + 308), v710);
            // *(_DWORD *)(v605 + 316) = v703[0];
            l.v606 = (0_i64 as f32);
            // *(float *)(v605 + 320) = v606;
            return Some(938);
        }
        938 => {
            return Some(942);
        }
        939 => {
            return Some(940);
        }
        940 => {
            return Some(942);
        }
        941 => {
            return Some(942);
        }
        942 => {
            return Some(943);
        }
        943 => {
            l.v535 = (1_i64 as i8);
            return Some(944);
        }
        944 => {
            return Some(946);
        }
        945 => {
            l.v535 = (0_i64 as i8);
            return Some(946);
        }
        946 => {
            l.v33 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 947 } else { 948 });
        }
        947 => {
            l.v33 = (0_i64 as u64);
            return Some(948);
        }
        948 => {
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) <= (l.v33 as i64)) { 949 } else { 951 });
        }
        949 => {
            return Some(250);
        }
        950 => {
            return Some(951);
        }
        951 => {
            l.v30 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 952 } else { 954 });
        }
        952 => {
            return Some(123);
        }
        953 => {
            return Some(954);
        }
        954 => {
            l.v540 = ((296_i64.wrapping_mul((l.v33 as i64))).wrapping_add(l.v30));
            return Some(if ((0_i64 > (l.v55 as i64)) && (0_i64 == (l.v4 as i64))) { 955 } else { 961 });
        }
        955 => {
            l.v385 = (0_i64 as u64);
            return Some(if ((l.v385 as i64) <= (l.v55 as i64)) { 956 } else { 958 });
        }
        956 => {
            return Some(957);
        }
        957 => {
            panic!("index out of bounds");
            return Some(958);
        }
        958 => {
            l.v541 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 959 } else { 960 });
        }
        959 => {
            // *(_BYTE *)(432 * v55 + v541 + 405) = v535;
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part24(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            return Some(962);
        }
        962 => {
            return Some(963);
        }
        963 => {
            return Some(if (0_i64 != 0_i64) { 964 } else { 966 });
        }
        964 => {
            return Some(1006);
        }
        965 => {
            return Some(966);
        }
        966 => {
            l.v4 = (0_i64 as u64);
            return Some(if (0_i64 >= (l.v4 as i64)) { 967 } else { 968 });
        }
        967 => {
            panic!("index out of bounds");
            return Some(968);
        }
        968 => {
            l.v542 = (0_i64.wrapping_add((8_i64.wrapping_mul(l.v32))));
            return Some(if ((0_i64 != 0_i64) && ((0_i64 & 1_i64) != 0_i64)) { 969 } else { 986 });
        }
        969 => {
            l.v42 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 970 } else { 971 });
        }
        970 => {
            l.v42 = (0_i64 as u64);
            return Some(971);
        }
        971 => {
            l.v43 = (0_i64 as u64);
            return Some(if ((l.v43 as i64) <= (l.v42 as i64)) { 972 } else { 974 });
        }
        972 => {
            return Some(120);
        }
        973 => {
            return Some(974);
        }
        974 => {
            l.v30 = 0_i64;
            l.v543 = (296_i64.wrapping_mul((l.v42 as i64)));
            return Some(if (0_i64 == -1_i64) { 975 } else { 977 });
        }
        975 => {
            return Some(123);
        }
        976 => {
            return Some(977);
        }
        977 => {
            l.v152 = (0_i64 as u64);
            l.v544 = (l.v543.wrapping_add(l.v30));
            return Some(if ((0_i64 > (l.v152 as i64)) && (0_i64 == 0_i64)) { 978 } else { 985 });
        }
        978 => {
            l.v153 = (0_i64 as u64);
            return Some(if ((l.v153 as i64) <= (l.v152 as i64)) { 979 } else { 981 });
        }
        979 => {
            return Some(703);
        }
        980 => {
            return Some(981);
        }
        981 => {
            l.v545 = 0_i64;
            l.v546 = (432_i64.wrapping_mul((l.v152 as i64)));
            return Some(if ((0_i64 == 1_i64) && (0_i64 != 0_i64)) { 982 } else { 984 });
        }
        982 => {
            return Some(1006);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(985);
        }
        985 => {
            return Some(986);
        }
        986 => {
            l.v547 = (0_i64 as u64);
            l.v548 = 0_i64;
            l.v549 = (0_i64 as u64);
            // v776.m512i_i64[2] = *(_QWORD *)(v542 + 40);
            // *(_OWORD *)v776.m512i_i8 = *(_OWORD *)(v542 + 24);
            // *(_OWORD *)src = *(_OWORD *)(v542 + 48);
            // memcpy: memmove((void *)v542, (const void *)(v542 + 72), 72 * (v4 + ~_RBP));
            // *(_QWORD *)(v649 - 168) = --v4;
            return Some(if ((l.v547 as i64) == -1_i64) { 987 } else { 988 });
        }
        987 => {
            panic!("slice index out of bounds");
            return Some(988);
        }
        988 => {
            // v705.m128_u64[0] = v547;
            // v904[0].m128i_i64[0] = v776.m512i_i64[2];
            l.v903 = (0_i64 as i128);
            // *(__m128i *)((char *)v904 + 8) = *(__m128i *)src;
            l.s2n = l.v548;
            l.v296 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 989 } else { 990 });
        }
        989 => {
            l.v607 = ((l.v296 as i64) as u64);
            // sub_182C10(v649 - 80, v649 - 48);
            l.v296 = ((l.v607 as i64) as u64);
            return Some(990);
        }
        990 => {
            l.v550 = 0_i64;
            l.v291 = (0_i64 as u64);
            l.v551 = (((l.v296 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v552 = (0_i64 as i128);
            l.v292 = (0_i64 as i128);
            // _RCX = 0;
            l.v293 = 0_i64;
            return Some(991);
        }
        991 => {
            l.v287 = (((l.v291 as i64) & (l.v296 as i64)) as u64);
            l.v288 = (0_i64 as i128);
            // _EBX = _mm_movemask_epi8(_mm_cmpeq_epi8(v288, v292));
            return Some(if (0_i64 != 0_i64) { 992 } else { 1022 });
        }
        992 => {
            l.v653 = ((l.v287 as i64) as u64);
            // v703[0] = (void *)v291;
            l.v710 = ((l.v292 as i64) as i128);
            // v714.m128i_i64[0] = v293;
            // v704.m128_u64[0] = _RCX;
            l.v713 = ((l.v288 as i64) as i128);
            return Some(993);
        }
        993 => {
            return Some(if true { 994 } else { 1001 });
        }
        994 => {
            // __asm { tzcnt   ecx, ebx }
            l.v4 = (0_i64 as u64);
            return Some(if (((l.v549 as i64) == 0_i64) && (0_i64 == 0_i64)) { 995 } else { 997 });
        }
        995 => {
            return Some(1001);
        }
        996 => {
            return Some(997);
        }
        997 => {
            l.v290 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v290 = ((((l.v290 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64)) as i32);
            l.v382 = (0_i64 != 0_i64);
            // _EBX = v290;
            l.v287 = ((l.v653 as i64) as u64);
            l.v291 = (0_i64 as u64);
            l.v292 = (0_i64 as i128);
            l.v293 = 0_i64;
            // _RCX = v704.m128_u64[0];
            l.v288 = (0_i64 as i128);
            return Some(if ((l.v382 as i64) != 0_i64) { 998 } else { 1000 });
        }
        998 => {
            return Some(1025);
        }
        999 => {
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part25(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        1000 => {
            return Some(993);
        }
        1001 => {
            l.v297 = 0_i64;
            l.v298 = 0_i64;
            l.v299 = (0_i64 as i128);
            // memcpy: qmemcpy((void *)(v4 - 24), v904, 24);
            // *(__m128i *)(v4 - 40) = v299;
            return Some(if (0_i64 != 0_i64) { 1002 } else { 1003 });
        }
        1002 => {
            // free(s2n);
            return Some(1003);
        }
        1003 => {
            l.v300 = (0_i64 != 0_i64);
            // _R15 = (__int64)v644;
            return Some(if ((l.v300 as i64) != 0_i64) { 1004 } else { 1005 });
        }
        1004 => {
            // free(v298);
            return Some(1005);
        }
        1005 => {
            return Some(1006);
        }
        1006 => {
            l.v286 = (l.v684.wrapping_add(3_i64));
            l.ptrc = (l.ptrc as i64).wrapping_add(1_i64) as i32;
            // _RBP = v689;
            return Some(if ((l.v684.wrapping_add(3_i64)) != l.v726) { 1007 } else { 1009 });
        }
        1007 => {
            return Some(409);
        }
        1008 => {
            return Some(1009);
        }
        1009 => {
            l.v609 = ((l.v741 as i64) as u64);
            return Some(if ((l.v741 as i64) != 0_i64) { 1010 } else { 1015 });
        }
        1010 => {
            l.v286 = l.v740;
            l.v4 = ((l.v740.wrapping_add(1_i64)) as u64);
            return Some(1011);
        }
        1011 => {
            return Some(if (0_i64 != 0_i64) { 1012 } else { 1013 });
        }
        1012 => {
            // free(*(void **)v4);
            return Some(1013);
        }
        1013 => {
            l.v4 = ((l.v4 as i64).wrapping_add(24_i64) as u64);
            l.v609 = (l.v609 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v609 as i64) != 0_i64) { 1011 } else { 1014 });
        }
        1014 => {
            return Some(1016);
        }
        1015 => {
            l.v286 = l.v740;
            return Some(1016);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            l.v7 = ((l.v643 as i64) as u64);
            return Some(if ((l.v739 as i64) != 0_i64) { 1018 } else { 1019 });
        }
        1018 => {
            // free(v286);
            return Some(1019);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v12 = ((l.v725 as i64) as u64);
            return Some(1193);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            return Some(1024);
        }
        1023 => {
            return Some(409);
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            return Some(if (0_i64 == 1_i64) { 1026 } else { 1033 });
        }
        1026 => {
            return Some(1027);
        }
        1027 => {
            return Some(if (0_i64 != 0_i64) { 1028 } else { 1032 });
        }
        1028 => {
            l.v301 = (0_i64 as i8);
            return Some(if ((l.v301 as i64) >= 0_i64) { 1029 } else { 1030 });
        }
        1029 => {
            // _EAX = _mm_movemask_epi8(_mm_load_si128(v550));
            // __asm { tzcnt   ebp, eax }
            l.v301 = (0_i64 as i8);
            return Some(1030);
        }
        1030 => {
            // v550->m128i_i8[_RBP] = v551;
            // v550[1].m128i_i8[v291 & (_RBP - 16)] = v551;
            // *(__m128i *)(v649 - 64) = _mm_sub_epi64( _mm_loadu_si128((const __m128i *)(v649 - 64)), (__m128i)_mm_shuffle_pd( (__m128d)_mm_cvtsi32_si1...
            l.v302 = 0_i64;
            // v302[-4].m128i_i64[0] = v705.m128_u64[0];
            // v302[-4].m128i_i64[1] = (__int64)s2n;
            // v302[-3].m128i_i64[0] = v549;
            // v302[-1].m128i_i64[1] = v904[1].m128i_i64[0];
            l.v303 = (0_i64 as i128);
            // *(__m128i *)((char *)v302 - 40) = v903;
            // *(__m128i *)((char *)v302 - 24) = v303;
            return Some(425);
        }
        1031 => {
            return Some(1032);
        }
        1032 => {
            // _RCX = 1;
            return Some(1037);
        }
        1033 => {
            // _ECX = _mm_movemask_epi8(v288);
            return Some(if (0_i64 != 0_i64) { 1034 } else { 1036 });
        }
        1034 => {
            // __asm { tzcnt   ebp, ecx }
            // _RBP = v291 & (v287 + _RBP);
            return Some(1027);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            // _RCX = 0;
            return Some(1037);
        }
        1037 => {
            l.v296 = ((l.v293.wrapping_add(((l.v287 as i64).wrapping_add(16_i64)))) as u64);
            l.v293 = (l.v293 as i64).wrapping_add(16_i64);
            return Some(991);
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            panic!("allocation failed");
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part26(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        1040 => {
            panic!("allocation failed");
            return Some(1041);
        }
        1041 => {
            panic!("index out of bounds");
            return Some(1042);
        }
        1042 => {
            return Some(1043);
        }
        1043 => {
            return Some(1044);
        }
        1044 => {
            l.v219 = (0_i64 as i32);
            l.v220 = (0_i64 as i32);
            l.v221 = (0_i64 as u64);
            l.v697 = 0_i64;
            l.v691 = 0_i64;
            l.v222 = (0_i64 as u64);
            l.v224 = (0_i64 as i128);
            l.v225 = (0_i64 as i128);
            return Some(1045);
        }
        1045 => {
            return Some(if true { 1046 } else { 1054 });
        }
        1046 => {
            l.v204 = l.v688;
            l.v227 = ((l.v688 & (l.v222 as i64)) as u64);
            l.v228 = (0_i64 as i128);
            // _EDX = _mm_movemask_epi8(_mm_cmpeq_epi8(v228, v225));
            return Some(if (0_i64 != 0_i64) { 1047 } else { 1049 });
        }
        1047 => {
            return Some(1054);
        }
        1048 => {
            return Some(1049);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            return Some(if (0_i64 != 0_i64) { 1051 } else { 1053 });
        }
        1051 => {
            return Some(1163);
        }
        1052 => {
            return Some(1053);
        }
        1053 => {
            l.v222 = ((l.ii.wrapping_add(((l.v227 as i64).wrapping_add(16_i64)))) as u64);
            return Some(1045);
        }
        1054 => {
            return Some(1055);
        }
        1055 => {
            return Some(if true { 1056 } else { 1065 });
        }
        1056 => {
            // __asm { tzcnt   esi, edx }
            l.v230 = (-3_i64.wrapping_mul((l.v688 & ((l.v227 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v219 as i64) == 0_i64) { 1057 } else { 1061 });
        }
        1057 => {
            l.v231 = (l.v203.wrapping_add((8_i64.wrapping_mul(l.v230))));
            return Some(if (((l.v220 as i64) == 0_i64) && ((l.v221 as i64) == 0_i64)) { 1058 } else { 1060 });
        }
        1058 => {
            return Some(1065);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            return Some(1061);
        }
        1061 => {
            // _RSI = (unsigned int)(_EDX - 1);
            // LOWORD(_RSI) = _EDX & (_EDX - 1);
            // _EDX = _RSI;
            return Some(if (0_i64 == 0_i64) { 1062 } else { 1064 });
        }
        1062 => {
            return Some(1050);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            return Some(1055);
        }
        1065 => {
            l.v232 = (0_i64 as u64);
            return Some(if ((l.v232 as i64) < 0_i64) { 1066 } else { 1162 });
        }
        1066 => {
            l.v233 = l.v644;
            l.v234 = 0_i64;
            l.v4 = ((480_i64.wrapping_mul((l.v232 as i64))) as u64);
            // sub_C75350( &v776, *(_QWORD *)(*(_QWORD *)(v234 + 480 * v232 + 456) + 48LL), *(_QWORD *)(*(_QWORD *)(v234 + 480 * v232 + 456) + 56LL));
            // _RBP = 16LL * *(_QWORD *)(v234 + v4 + 64);
            l.v652 = 0_i64;
            return Some(if (l.v652 != 0_i64) { 1067 } else { 1113 });
        }
        1067 => {
            l.v683 = 0_i64;
            l.v235 = 0_i64;
            l.v236 = 0_i64;
            return Some(if (l.v236 == 0_i64) { 1068 } else { 1070 });
        }
        1068 => {
            return Some(640);
        }
        1069 => {
            return Some(1070);
        }
        1070 => {
            // v710.m128_u64[0] = v221;
            l.v204 = l.v697;
            return Some(if (l.v691 != 0_i64) { 1071 } else { 1099 });
        }
        1071 => {
            // v703[0] = v235;
            l.ptrb = l.v236;
            // v714.m128i_i64[0] = _RBP;
            l.s2c = (0_i64 as u64);
            l.v688 = 0_i64;
            return Some(1072);
        }
        1072 => {
            return Some(if true { 1073 } else { 1098 });
        }
        1073 => {
            l.v238 = (0_i64 as u64);
            return Some(if ((l.s2c as i64) <= (l.v238 as i64)) { 1074 } else { 1076 });
        }
        1074 => {
            return Some(1091);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            // v705.m128_u64[0] = (unsigned __int64)v703[0] + 24 * jj;
            return Some(1077);
        }
        1077 => {
            return Some(if (2_i64 != 0_i64) { 1078 } else { 1096 });
        }
        1078 => {
            l.v239 = (l.v688.wrapping_add((24_i64.wrapping_mul((l.v238 as i64)))));
            l.v240 = (0_i64 as u64);
            l.v241 = 0_i64;
            return Some(1079);
        }
        1079 => {
            return Some(if (0_i64 == (l.v240 as i64)) { 1080 } else { 1084 });
        }
        _ => None,
    }
}

// split-helper 28/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part27(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        1080 => {
            l.v242 = (0_i64 as i32);
            l.v204 = l.v697;
            return Some(if ((l.v242 as i64) == 0_i64) { 1081 } else { 1083 });
        }
        1081 => {
            l.v245 = (1_i64 as i8);
            l.v233 = l.v644;
            return Some(1097);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            return Some(1084);
        }
        1084 => {
            l.v241 = (l.v241 as i64).wrapping_add(24_i64);
            return Some(if ((24_i64.wrapping_mul(l.v691)) != l.v241) { 1079 } else { 1085 });
        }
        1085 => {
            l.v243 = (0_i64 as u64);
            return Some(if ((l.v238 as i64) >= (l.v243 as i64)) { 1086 } else { 1088 });
        }
        1086 => {
            return Some(1103);
        }
        1087 => {
            return Some(1088);
        }
        1088 => {
            l.v244 = 0_i64;
            l.v233 = l.v644;
            return Some(if (0_i64 != 0_i64) { 1089 } else { 1094 });
        }
        1089 => {
            l.v238 = (0_i64 as u64);
            return Some(if ((l.s2c as i64) <= (l.v238 as i64)) { 1090 } else { 1092 });
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            panic!("index out of bounds");
            return Some(1092);
        }
        1092 => {
            return Some(1077);
        }
        1093 => {
            return Some(1094);
        }
        1094 => {
            return Some(1096);
        }
        1095 => {
            return Some(1077);
        }
        1096 => {
            l.v245 = (0_i64 as i8);
            return Some(1097);
        }
        1097 => {
            l.v246 = (16_i64.wrapping_mul(l.jj));
            l.v247 = (0_i64 as u64);
            // *(_DWORD *)&ptrb[v246 + 8] = *(_DWORD *)(v705.m128_u64[0] + 12);
            // *(_QWORD *)&ptrb[v246] = *(_QWORD *)(v247 + 4);
            // ptrb[v246 + 12] = v245;
            return Some(1072);
        }
        1098 => {
            l.v221 = (0_i64 as u64);
            // _RBP = v714.m128i_i64[0];
            l.v236 = l.ptrb;
            return Some(1112);
        }
        1099 => {
            l.v243 = (0_i64 as u64);
            return Some(1100);
        }
        1100 => {
            return Some(if true { 1101 } else { 1111 });
        }
        1101 => {
            l.v238 = (0_i64 as u64);
            return Some(if ((l.v243 as i64) <= (l.v238 as i64)) { 1102 } else { 1104 });
        }
        1102 => {
            return Some(1103);
        }
        1103 => {
            panic!("index out of bounds");
            return Some(1104);
        }
        1104 => {
            l.v250 = 0_i64;
            l.v251 = 0_i64;
            return Some(1105);
        }
        1105 => {
            return Some(if (0_i64 == 1_i64) { 1106 } else { 1110 });
        }
        1106 => {
            l.v238 = (0_i64 as u64);
            return Some(if ((l.v243 as i64) <= (l.v238 as i64)) { 1107 } else { 1109 });
        }
        1107 => {
            return Some(1103);
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            return Some(1105);
        }
        1110 => {
            l.v249 = (16_i64.wrapping_mul(l.kk));
            l.v204 = 0_i64;
            // *(_DWORD *)&v236[v249 + 8] = v204;
            // *(_QWORD *)&v236[v249] = *(_QWORD *)(v250 + 1);
            // v236[v249 + 12] = 0;
            return Some(1100);
        }
        1111 => {
            l.v221 = (0_i64 as u64);
            return Some(1112);
        }
        1112 => {
            return Some(1114);
        }
        1113 => {
            l.v236 = 0_i64;
            return Some(1114);
        }
        1114 => {
            l.v252 = 0_i64;
            l.v253 = (0_i64 as u64);
            return Some(if ((l.v253 as i64) <= (l.v221 as i64)) { 1115 } else { 1120 });
        }
        1115 => {
            return Some(if ((l.v253 as i64) == 0_i64) { 1116 } else { 1119 });
        }
        1116 => {
            return Some(1117);
        }
        1117 => {
            l.v221 = (-1_i64 as u64);
            return Some(1131);
        }
        1118 => {
            return Some(1119);
        }
        1119 => {
            return Some(1124);
        }
        _ => None,
    }
}

// split-helper 29/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part28(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        1120 => {
            return Some(if ((0_i64 != -1_i64) && (0_i64 == (l.v221 as i64))) { 1121 } else { 1123 });
        }
        1121 => {
            return Some(1131);
        }
        1122 => {
            return Some(1123);
        }
        1123 => {
            return Some(1124);
        }
        1124 => {
            l.v204 = 0_i64;
            l.v254 = (0_i64 as u64);
            return Some(1125);
        }
        1125 => {
            return Some(if ((0_i64 == -1_i64) || (0_i64 != (l.v221 as i64))) { 1126 } else { 1130 });
        }
        1126 => {
            l.v254 = (l.v254 as i64).wrapping_add(1_i64) as u64;
            l.v204 = (l.v204 as i64).wrapping_add(296_i64);
            return Some(if ((296_i64.wrapping_mul((l.v253 as i64))) == l.v204) { 1127 } else { 1129 });
        }
        1127 => {
            return Some(1117);
        }
        1128 => {
            return Some(1129);
        }
        1129 => {
            return Some(1125);
        }
        1130 => {
            l.v221 = ((l.v254 as i64) as u64);
            return Some(1131);
        }
        1131 => {
            return Some(if ((l.v221 as i64) >= (l.v253 as i64)) { 1132 } else { 1133 });
        }
        1132 => {
            l.v221 = (0_i64 as u64);
            return Some(1133);
        }
        1133 => {
            return Some(if ((l.v221 as i64) >= (l.v253 as i64)) { 1134 } else { 1136 });
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            panic!("index out of bounds");
            return Some(1136);
        }
        1136 => {
            return Some(if (0_i64 == -1_i64) { 1137 } else { 1139 });
        }
        1137 => {
            return Some(1138);
        }
        1138 => {
            panic!("runtime panic");
            return Some(1139);
        }
        1139 => {
            return Some(if (l.v652 != 0_i64) { 1140 } else { 1153 });
        }
        1140 => {
            l.v255 = ((296_i64.wrapping_mul((l.v221 as i64))).wrapping_add(l.v252));
            l.v256 = 0_i64;
            return Some(1141);
        }
        1141 => {
            l.v257 = (0_i64 as i8);
            return Some(if ((l.v257 as i64) == 2_i64) { 1142 } else { 1144 });
        }
        1142 => {
            return Some(1152);
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            l.v258 = (0_i64 as u64);
            return Some(if ((0_i64 > (l.v258 as i64)) && (0_i64 == 0_i64)) { 1145 } else { 1151 });
        }
        1145 => {
            l.v259 = (0_i64 as u64);
            return Some(if ((l.v259 as i64) <= (l.v258 as i64)) { 1146 } else { 1148 });
        }
        1146 => {
            return Some(539);
        }
        1147 => {
            return Some(1148);
        }
        1148 => {
            l.v260 = 0_i64;
            l.v261 = (432_i64.wrapping_mul((l.v258 as i64)));
            return Some(if (0_i64 != 0_i64) { 1149 } else { 1150 });
        }
        1149 => {
            // *(_BYTE *)(v261 + v260 + 405) = v257 ^ 1;
            return Some(1150);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            l.v256 = (l.v256 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 != l.v256) { 1141 } else { 1152 });
        }
        1152 => {
            // free(v236);
            return Some(1153);
        }
        1153 => {
            l.v262 = 0_i64;
            l.v263 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 1154 } else { 1159 });
        }
        1154 => {
            l.v264 = (0_i64.wrapping_add(8_i64));
            return Some(1155);
        }
        1155 => {
            return Some(if (0_i64 != 0_i64) { 1156 } else { 1157 });
        }
        1156 => {
            // free(*v264);
            return Some(1157);
        }
        1157 => {
            l.v264 = (l.v264 as i64).wrapping_add(3_i64);
            l.v262 = (l.v262 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v262 != 0_i64) { 1155 } else { 1158 });
        }
        1158 => {
            return Some(1159);
        }
        1159 => {
            return Some(if (0_i64 != 0_i64) { 1160 } else { 1161 });
        }
        _ => None,
    }
}

// split-helper 30/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part29(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        1160 => {
            // free(v263);
            return Some(1161);
        }
        1161 => {
            return Some(1162);
        }
        1162 => {
            return Some(1163);
        }
        1163 => {
            l.v265 = l.v691;
            return Some(if (l.v691 != 0_i64) { 1164 } else { 1179 });
        }
        1164 => {
            l.v688 = (24_i64.wrapping_mul(l.v691));
            l.s2d = 0_i64;
            // _RBP = v689;
            return Some(if (l.s2d == 0_i64) { 1165 } else { 1167 });
        }
        1165 => {
            return Some(1040);
        }
        1166 => {
            return Some(1167);
        }
        1167 => {
            l.v266 = 0_i64;
            l.v213 = l.v697;
            l.v267 = l.v697;
            return Some(1168);
        }
        1168 => {
            return Some(if (l.v688 == l.v266) { 1169 } else { 1171 });
        }
        1169 => {
            return Some(1178);
        }
        1170 => {
            return Some(1171);
        }
        1171 => {
            l.v269 = 0_i64;
            return Some(if (l.v269 != 0_i64) { 1172 } else { 1176 });
        }
        1172 => {
            l.v270 = 0_i64;
            l.v271 = 0_i64;
            return Some(if (l.v271 == 0_i64) { 1173 } else { 1175 });
        }
        1173 => {
            return Some(702);
        }
        1174 => {
            return Some(1175);
        }
        1175 => {
            l.v268 = l.v271;
            // memcpy: memcpy(v271, v270, (size_t)v269);
            l.v213 = l.v697;
            return Some(1177);
        }
        1176 => {
            l.v268 = 1_i64;
            return Some(1177);
        }
        1177 => {
            l.v265 = (l.v265 as i64).wrapping_sub(1_i64) as i64;
            l.v267 = (l.v267 as i64).wrapping_add(24_i64);
            // *(_QWORD *)(s2d + v266) = v269;
            // *(_QWORD *)(s2d + v266 + 8) = v268;
            // *(_QWORD *)(s2d + v266 + 16) = v269;
            l.v266 = (l.v266 as i64).wrapping_add(24_i64);
            // _RBP = v689;
            return Some(if (l.v265 != 0_i64) { 1168 } else { 1178 });
        }
        1178 => {
            l.v265 = l.v691;
            return Some(1180);
        }
        1179 => {
            l.s2d = 8_i64;
            // _RBP = v689;
            l.v213 = l.v697;
            return Some(1180);
        }
        1180 => {
            l.v272 = 0_i64;
            return Some(if (l.v272 != -1_i64) { 1181 } else { 1190 });
        }
        1181 => {
            l.v273 = 0_i64;
            l.v274 = 0_i64;
            return Some(if (l.v274 != 0_i64) { 1182 } else { 1187 });
        }
        1182 => {
            l.v275 = (l.v273.wrapping_add(1_i64));
            return Some(1183);
        }
        1183 => {
            return Some(if (0_i64 != 0_i64) { 1184 } else { 1185 });
        }
        1184 => {
            // free(*v275);
            l.v213 = l.v697;
            return Some(1185);
        }
        1185 => {
            l.v275 = (l.v275 as i64).wrapping_add(3_i64);
            l.v274 = (l.v274 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v274 != 0_i64) { 1183 } else { 1186 });
        }
        1186 => {
            return Some(1187);
        }
        1187 => {
            l.v265 = l.v691;
            return Some(if (l.v272 != 0_i64) { 1188 } else { 1189 });
        }
        1188 => {
            // free(v273);
            l.v213 = l.v697;
            return Some(1189);
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            // *(_QWORD *)(v649 - 136) = v265;
            // *(_QWORD *)(v649 - 128) = s2d;
            // *(_QWORD *)(v649 - 120) = v265;
            l.v7 = ((l.v643 as i64) as u64);
            l.v276 = (0_i64 as i32);
            // *(_DWORD *)(v649 - 88) = 1;
            // *(_DWORD *)(v649 - 84) = v276;
            return Some(381);
        }
        1191 => {
            return Some(1192);
        }
        1192 => {
            return Some(1193);
        }
        1193 => {
            l.v7 = ((l.v7 as i64).wrapping_add(832_i64) as u64);
            return Some(if ((l.v7 as i64) != (l.v12 as i64)) { 5 } else { 1194 });
        }
        1194 => {
            return Some(1195);
        }
        1195 => {
            l.v623 = 0_i64;
            l.v624 = (0_i64.wrapping_add((0_i64.wrapping_add(1_i64))));
            l.v625 = ((!0_i64) as i16);
            l.v626 = 0_i64;
            // dest.m128i_i64[0] = (__int64)v623;
            // dest.m128i_i64[1] = (__int64)v623[1].m128i_i64;
            // v917.m128i_i64[0] = v624;
            // v917.m128i_i16[4] = v625;
            // v918.m128i_i64[0] = v626;
            // v918.m128i_i64[1] = (__int64)v768;
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 1196 } else { 1211 });
        }
        1196 => {
            l.v628 = l.v627;
            l.v629 = 0_i64;
            return Some(if (l.v629 == 0_i64) { 1197 } else { 1199 });
        }
        1197 => {
            panic!("allocation failed");
            return Some(1198);
        }
        1198 => {
            panic!("index out of bounds");
            return Some(1199);
        }
        1199 => {
            l.v630 = l.v629;
            l.v631 = ((0_i64.wrapping_add(40_i64)) as u64);
            // *v629 = v628;
            // src[0] = 4;
            // src[1] = v629;
            // src[2] = 1;
            l.v632 = (0_i64 as i128);
            l.v633 = (0_i64 as i128);
            // *(__m128i *)&v776.m512i_u64[4] = _mm_loadu_si128(&v918);
            // *(__m128i *)&v776.m512i_u64[2] = v633;
            // *(__m128i *)v776.m512i_i8 = v632;
            l.v634 = 1_i64;
            l.v635 = -8_i64;
            return Some(1200);
        }
        _ => None,
    }
}

// split-helper 31/31 | addr=0x7298c0 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=1200..1216
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_7298c0_part30(l: &mut Locals7298C0, pc: usize) -> Option<usize> {
    match pc {
        1200 => {
            return Some(if (0_i64 == 1_i64) { 1201 } else { 1204 });
        }
        1201 => {
            return Some(if (l.v634 == 0_i64) { 1202 } else { 1203 });
        }
        1202 => {
            l.v637 = l.v636;
            // sub_18AE00(src, v634, 1, 8, 8);
            l.v636 = l.v637;
            l.v630 = 0_i64;
            return Some(1203);
        }
        1203 => {
            // v630[v634++] = v636;
            // src[2] = v634;
            l.v635 = (l.v635 as i64).wrapping_sub(8_i64);
            return Some(1200);
        }
        1204 => {
            l.v638 = (0_i64 as i128);
            l.v639 = (l.v635.wrapping_neg());
            l.v640 = 0_i64;
            return Some(1205);
        }
        1205 => {
            // sub_7328A0(v964, v631, *v640);
            return Some(if (0_i64 != 2_i64) { 1206 } else { 1207 });
        }
        1206 => {
            // sub_732A10(v644, v964);
            return Some(1207);
        }
        1207 => {
            l.v640 = (l.v640 as i64).wrapping_add(1_i64) as i64;
            l.v639 = (l.v639 as i64).wrapping_sub(8_i64);
            return Some(if (l.v639 != 0_i64) { 1205 } else { 1208 });
        }
        1208 => {
            return Some(if ((l.v638 as i64) != 0_i64) { 1209 } else { 1210 });
        }
        1209 => {
            // free(*((void **)&v638 + 1));
            return Some(1210);
        }
        1210 => {
            return Some(1211);
        }
        1211 => {
            return Some(if (0_i64 != 0_i64) { 1212 } else { 1215 });
        }
        1212 => {
            l.v641 = (((8_i64.wrapping_mul(0_i64)) & -16_i64) as u64);
            return Some(if (((l.v641 as i64).wrapping_add(0_i64)) != -33_i64) { 1213 } else { 1214 });
        }
        1213 => {
            // free((void *)(v768[0] - v641 - 16));
            return Some(1214);
        }
        1214 => {
            return Some(1215);
        }
        1215 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x7298c0 | size=24426B | source=crates/kr-app/src/play/avatars/world_fx.rs:?
// attributed_module=kr_app::play::avatars::world_fx | attr_crate=kr-app | attr_source=crates/kr-app/src/play/avatars/world_fx.rs:517 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_7298c0(mut a1: u64, mut a2: i64, mut a3: u64, mut a4: i64) {
    let mut l = Locals7298C0 {
        a1,
        a2,
        a3,
        a4,
        dest: 0_i128,
        i: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        jj: 0_i64,
        k: 0_i64,
        kk: 0_i64,
        m: 0_i64,
        n: 0_i64,
        ptr: 0_i8,
        ptra: 0_i8,
        ptrb: 0_i64,
        ptrc: 0_i32,
        s2: 0_i64,
        s2a: 0_i64,
        s2b: 0_i64,
        s2c: 0_u64,
        s2d: 0_i64,
        s2e: 0_i64,
        s2f: 0_u64,
        s2g: 0_i64,
        s2h: 0_i32,
        s2i: 0_i64,
        s2j: 0_u32,
        s2k: 0.0_f64,
        s2l: 0_u32,
        s2m: 0_i64,
        s2n: 0_i64,
        s2o: 0_i64,
        s2p: 0_i128,
        s2q: 0.0_f32,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i8,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i8,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i8,
        v111: 0_u64,
        v112: 0_i64,
        v113: 0_i8,
        v114: 0_i8,
        v115: 0_i64,
        v118: 0_u64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i8,
        v127: 0_u64,
        v128: 0_u64,
        v129: 0_i128,
        v13: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u64,
        v144: 0_i128,
        v145: 0_i128,
        v147: 0_u64,
        v148: 0_i128,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i8,
        v158: 0.0_f32,
        v159: 0.0_f64,
        v160: 0_i64,
        v161: 0_i32,
        v162: 0_i32,
        v163: 0_i16,
        v164: 0_u64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i128,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_i128,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_u64,
        v186: false,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i128,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i8,
        v194: 0_i8,
        v195: 0_i8,
        v196: 0_i32,
        v197: 0_i32,
        v198: 0_i16,
        v199: 0_i64,
        v20: 0_i128,
        v200: 0_i64,
        v201: 0_u64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i128,
        v206: 0_i128,
        v208: 0_u64,
        v209: 0_i128,
        v21: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_u64,
        v218: 0_i64,
        v219: 0_i32,
        v22: 0_u64,
        v220: 0_i32,
        v221: 0_u64,
        v222: 0_u64,
        v224: 0_i128,
        v225: 0_i128,
        v227: 0_u64,
        v228: 0_i128,
        v23: 0_i128,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_u64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v238: 0_u64,
        v239: 0_i64,
        v240: 0_u64,
        v241: 0_i64,
        v242: 0_i32,
        v243: 0_u64,
        v244: 0_i64,
        v245: 0_i8,
        v246: 0_i64,
        v247: 0_u64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_u64,
        v254: 0_u64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i8,
        v258: 0_u64,
        v259: 0_u64,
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
        v276: 0_i32,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_u64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_u64,
        v288: 0_i128,
        v29: 0_u64,
        v290: 0_i32,
        v291: 0_u64,
        v292: 0_i128,
        v293: 0_i64,
        v296: 0_u64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i128,
        v30: 0_i64,
        v300: false,
        v301: 0_i8,
        v302: 0_i64,
        v303: 0_i128,
        v304: 0_u64,
        v305: 0_u64,
        v306: 0_i64,
        v307: 0_u64,
        v308: 0_i64,
        v309: 0_u64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i128,
        v315: 0_u64,
        v316: 0_i128,
        v318: 0_i64,
        v319: 0_i32,
        v32: 0_i64,
        v320: 0_i128,
        v321: 0_i64,
        v322: 0_u16,
        v325: 0_i8,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i32,
        v33: 0_u64,
        v330: 0.0_f64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_u64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_u64,
        v339: 0_i64,
        v34: 0_u64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_u64,
        v349: 0_i64,
        v35: 0_u64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_u64,
        v358: 0_u64,
        v359: 0_u64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i128,
        v363: 0_i32,
        v364: 0_i64,
        v365: 0_i128,
        v366: 0_i128,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i32,
        v37: 0_i64,
        v370: 0_i32,
        v371: 0_i64,
        v372: 0_i32,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_u64,
        v380: 0_u32,
        v381: 0_i32,
        v382: false,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_u64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i32,
        v389: 0_i32,
        v39: 0.0_f32,
        v390: 0_i32,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_u64,
        v399: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v400: 0_i32,
        v401: 0.0_f64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i32,
        v405: 0.0_f64,
        v406: 0_i128,
        v407: 0_i128,
        v408: 0.0_f64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0.0_f32,
        v414: 0_i128,
        v415: 0_i128,
        v416: 0_i64,
        v417: 0.0_f32,
        v418: 0_i128,
        v419: 0.0_f32,
        v42: 0_u64,
        v420: 0_u64,
        v421: 0_u64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_u32,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_u64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0.0_f64,
        v434: 0.0_f64,
        v435: 0.0_f64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_u32,
        v439: 0_u32,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_u32,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0.0_f64,
        v448: 0.0_f64,
        v449: 0.0_f64,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i32,
        v453: 0_i64,
        v454: 0.0_f64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0.0_f64,
        v46: 0_i64,
        v460: 0.0_f64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0.0_f64,
        v464: 0_u64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0.0_f32,
        v469: 0_i128,
        v47: 0_u64,
        v470: 0_i128,
        v471: 0_i128,
        v472: 0_u64,
        v473: 0_i64,
        v474: 0_u64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_u64,
        v478: 0_i64,
        v479: 0_u64,
        v48: 0_u64,
        v480: 0_u64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_u64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i32,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_u64,
        v491: 0_u64,
        v492: 0_u64,
        v493: 0_i64,
        v494: 0_i128,
        v495: 0_i128,
        v496: 0_i128,
        v497: 0_i128,
        v498: 0_i128,
        v499: 0_i128,
        v5: 0_i128,
        v50: 0_i16,
        v500: 0_i128,
        v501: 0_i128,
        v502: 0_i128,
        v503: 0_i128,
        v504: 0_i128,
        v505: 0_i128,
        v506: 0_i128,
        v507: 0_i128,
        v508: 0_i128,
        v509: 0_i128,
        v51: 0_i64,
        v510: 0_i128,
        v511: 0_i128,
        v512: 0_i128,
        v513: 0_i128,
        v514: 0_i128,
        v515: 0_i128,
        v516: 0_i128,
        v517: 0_i128,
        v518: 0_i128,
        v519: 0_u64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_u64,
        v523: 0_u64,
        v525: 0_i64,
        v526: 0_i128,
        v527: 0_i128,
        v528: 0_u64,
        v530: 0_u64,
        v531: 0_i128,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i8,
        v536: 0_u64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_u64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_u64,
        v548: 0_i64,
        v549: 0_u64,
        v55: 0_u64,
        v550: 0_i64,
        v551: 0_u64,
        v552: 0_i128,
        v553: 0_i64,
        v554: 0_u64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_u64,
        v558: 0_i128,
        v559: 0_i128,
        v56: 0_i64,
        v560: 0_u32,
        v561: 0_u32,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i128,
        v568: 0.0_f64,
        v569: 0_i128,
        v57: 0_i8,
        v570: 0_i128,
        v571: 0.0_f64,
        v572: 0_i128,
        v573: 0_i64,
        v574: 0_i128,
        v575: 0_i128,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0.0_f64,
        v587: 0.0_f64,
        v588: 0.0_f64,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0.0_f64,
        v596: 0.0_f64,
        v597: 0.0_f64,
        v598: 0_i128,
        v599: 0_i64,
        v6: 0_i128,
        v60: 0_i32,
        v600: 0_i64,
        v601: 0_i32,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0.0_f32,
        v607: 0_u64,
        v609: 0_u64,
        v61: 0_i32,
        v610: 0_u64,
        v611: 0_i64,
        v612: 0_u64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i8,
        v617: 0_i64,
        v618: 0_u64,
        v619: 0_i8,
        v62: 0_i128,
        v620: 0_i8,
        v621: 0_i8,
        v622: 0_i8,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i16,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0_i128,
        v630: 0_i64,
        v631: 0_u64,
        v632: 0_i128,
        v633: 0_i128,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i128,
        v639: 0_i64,
        v64: 0_u64,
        v640: 0_i64,
        v641: 0_u64,
        v642: 0_i64,
        v643: 0_u64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0.0_f64,
        v647: 0_i32,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i64,
        v650: 0_i8,
        v651: 0_u64,
        v652: 0_i64,
        v653: 0_u64,
        v654: 0_u64,
        v655: 0_i64,
        v656: 0_i8,
        v657: 0_u32,
        v658: 0.0_f64,
        v659: 0.0_f64,
        v66: 0_u64,
        v660: 0.0_f64,
        v661: 0.0_f64,
        v67: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i32,
        v682: 0_u64,
        v683: 0_i64,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i32,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_u64,
        v69: 0.0_f64,
        v690: 0_i8,
        v691: 0_i64,
        v692: 0_i128,
        v693: 0.0_f64,
        v694: 0_i8,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i64,
        v7: 0_u64,
        v70: 0.0_f64,
        v703: 0_i64,
        v704: 0_i128,
        v705: 0_i128,
        v706: 0_i64,
        v707: 0_u64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0.0_f64,
        v710: 0_i128,
        v711: 0_u64,
        v712: 0_i64,
        v713: 0_i128,
        v714: 0_i128,
        v715: 0_i64,
        v716: 0_i32,
        v717: 0_i64,
        v718: 0_u64,
        v719: 0_u64,
        v72: 0_i8,
        v720: 0_i64,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_u64,
        v724: 0_i64,
        v725: 0_u64,
        v726: 0_i64,
        v727: 0_i128,
        v728: 0_i128,
        v729: 0_i128,
        v73: 0_i8,
        v730: 0_i128,
        v731: 0_i128,
        v732: 0_i128,
        v733: 0_i64,
        v734: 0_i64,
        v735: 0_i32,
        v736: 0_i64,
        v737: 0_i128,
        v738: 0_i128,
        v739: 0_u64,
        v74: 0_i8,
        v740: 0_i64,
        v741: 0_u64,
        v742: 0_i64,
        v743: 0_i128,
        v744: 0_i128,
        v745: 0_i64,
        v746: 0_u64,
        v747: 0_u64,
        v748: 0_i64,
        v749: 0_u32,
        v75: 0_i32,
        v750: 0_i64,
        v751: 0_u32,
        v752: 0_i64,
        v753: 0_i32,
        v754: 0_i64,
        v755: 0_i32,
        v756: 0_i64,
        v757: 0_i32,
        v758: 0_i64,
        v759: 0_i32,
        v76: 0_i8,
        v760: 0_i64,
        v761: 0_u32,
        v762: 0_i64,
        v763: 0_i32,
        v764: 0_i128,
        v765: 0_i128,
        v766: 0_i128,
        v768: 0_i64,
        v769: 0_i64,
        v77: 0.0_f64,
        v770: 0_u64,
        v771: 0_i64,
        v772: 0_i64,
        v773: 0_i64,
        v774: 0_i64,
        v775: 0_i32,
        v777: 0_u64,
        v778: 0_i64,
        v779: 0_i64,
        v78: 0.0_f64,
        v780: 0_i64,
        v781: 0_i64,
        v782: 0_i64,
        v783: 0_i64,
        v784: 0_i32,
        v785: 0_i32,
        v786: 0_i32,
        v787: 0_i128,
        v788: 0_i128,
        v789: 0_i128,
        v79: 0.0_f64,
        v790: 0_i128,
        v791: 0_i128,
        v792: 0_i64,
        v793: 0_i128,
        v794: 0_i64,
        v795: 0_i64,
        v796: 0_i32,
        v797: 0_u32,
        v798: 0_i64,
        v799: 0_i32,
        v80: 0.0_f64,
        v800: 0_i128,
        v801: 0_i128,
        v802: 0_i128,
        v803: 0_i64,
        v804: 0_i64,
        v805: 0_i32,
        v806: 0_i32,
        v807: 0_i32,
        v808: 0_i32,
        v809: 0_i32,
        v81: 0.0_f64,
        v810: 0_i32,
        v811: 0_i32,
        v812: 0_i32,
        v813: 0.0_f32,
        v814: 0_i32,
        v815: 0_i32,
        v816: 0_i32,
        v817: 0_i32,
        v818: 0_i32,
        v819: 0_i32,
        v82: 0_u8,
        v820: 0_i32,
        v821: 0_i32,
        v822: 0_i32,
        v823: 0_i32,
        v824: 0_i32,
        v825: 0_i64,
        v826: 0_i16,
        v827: 0_i64,
        v828: 0_i32,
        v829: 0_i32,
        v83: 0.0_f64,
        v830: false,
        v831: 0_i32,
        v832: 0_i32,
        v833: 0_i32,
        v834: 0_i32,
        v835: 0.0_f32,
        v836: 0_i32,
        v837: 0_i32,
        v838: 0_i32,
        v839: 0_i32,
        v84: 0_i8,
        v840: 0_i32,
        v841: 0_i32,
        v842: 0_i32,
        v843: 0_i32,
        v844: 0_i32,
        v845: 0_i32,
        v846: 0_i32,
        v847: 0_i32,
        v848: false,
        v849: 0.0_f32,
        v85: 0_i32,
        v850: 0_i32,
        v851: 0_i32,
        v852: 0_i32,
        v853: 0_i32,
        v854: 0_i32,
        v855: 0_i32,
        v856: 0_i32,
        v857: 0_i32,
        v858: 0_i32,
        v859: 0_i32,
        v86: 0_i32,
        v860: 0_i32,
        v861: 0_i32,
        v862: 0_i32,
        v863: 0_i32,
        v864: 0_i32,
        v865: 0_i32,
        v866: 0_i32,
        v867: 0_i32,
        v868: 0_i32,
        v869: 0_i32,
        v87: 0_i32,
        v870: 0_i32,
        v871: 0_i32,
        v872: 0_i8,
        v873: 0_i8,
        v874: 0_i8,
        v875: 0_i8,
        v876: 0_i8,
        v877: 0_i64,
        v878: 0_i64,
        v879: 0_i32,
        v88: 0_u32,
        v880: 0_i64,
        v881: 0_i32,
        v882: 0_i8,
        v883: 0_i32,
        v884: 0_i8,
        v885: 0_i8,
        v886: 0_i8,
        v887: 0_i8,
        v888: 0_i8,
        v889: 0_i64,
        v89: 0.0_f32,
        v890: 0_i32,
        v891: 0_i16,
        v892: 0_i64,
        v893: 0_i16,
        v894: 0_i64,
        v895: 0_i32,
        v896: 0_i8,
        v897: 0_i8,
        v898: 0_i8,
        v899: 0_i8,
        v90: 0.0_f32,
        v900: 0_i8,
        v901: 0_i32,
        v902: 0_i8,
        v903: 0_i128,
        v904: 0_i64,
        v905: 0_i128,
        v906: 0_i64,
        v907: 0_i128,
        v908: 0_i128,
        v909: 0_i128,
        v91: 0.0_f32,
        v910: 0_i128,
        v911: 0_i64,
        v912: 0_i128,
        v913: 0_i128,
        v914: 0_i64,
        v915: 0_i128,
        v917: 0_i128,
        v918: 0_i128,
        v919: 0_i32,
        v92: 0_u64,
        v920: 0_i32,
        v921: 0_i32,
        v922: 0_i32,
        v923: 0_i32,
        v924: 0_i32,
        v925: 0_i32,
        v926: 0_i32,
        v927: 0_i32,
        v928: 0_i32,
        v929: 0_i32,
        v93: 0.0_f32,
        v930: 0_i32,
        v931: 0_i32,
        v932: 0_i32,
        v933: 0_i32,
        v934: 0_i8,
        v935: 0_i32,
        v936: 0_i64,
        v937: 0_i32,
        v938: 0_i64,
        v939: 0_i128,
        v94: 0.0_f32,
        v940: 0_i128,
        v941: 0_i128,
        v942: 0_i128,
        v943: 0_i64,
        v944: 0_i128,
        v945: 0_i128,
        v946: 0_i128,
        v947: 0_i128,
        v948: 0_i128,
        v949: 0_i128,
        v95: 0_i32,
        v950: 0_i128,
        v951: 0_i128,
        v952: 0_i128,
        v953: 0_i32,
        v954: 0_i32,
        v955: 0_i16,
        v956: 0_i64,
        v957: 0_i16,
        v958: 0_i32,
        v959: 0_i32,
        v96: 0.0_f64,
        v960: 0_i8,
        v961: 0_i128,
        v962: 0_i64,
        v963: 0_i64,
        v964: 0_i64,
        v97: 0.0_f64,
        v98: 0.0_f64,
        v99: 0.0_f32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7298c0_part0(&mut l, _pc),
            1 => sub_7298c0_part1(&mut l, _pc),
            2 => sub_7298c0_part2(&mut l, _pc),
            3 => sub_7298c0_part3(&mut l, _pc),
            4 => sub_7298c0_part4(&mut l, _pc),
            5 => sub_7298c0_part5(&mut l, _pc),
            6 => sub_7298c0_part6(&mut l, _pc),
            7 => sub_7298c0_part7(&mut l, _pc),
            8 => sub_7298c0_part8(&mut l, _pc),
            9 => sub_7298c0_part9(&mut l, _pc),
            10 => sub_7298c0_part10(&mut l, _pc),
            11 => sub_7298c0_part11(&mut l, _pc),
            12 => sub_7298c0_part12(&mut l, _pc),
            13 => sub_7298c0_part13(&mut l, _pc),
            14 => sub_7298c0_part14(&mut l, _pc),
            15 => sub_7298c0_part15(&mut l, _pc),
            16 => sub_7298c0_part16(&mut l, _pc),
            17 => sub_7298c0_part17(&mut l, _pc),
            18 => sub_7298c0_part18(&mut l, _pc),
            19 => sub_7298c0_part19(&mut l, _pc),
            20 => sub_7298c0_part20(&mut l, _pc),
            21 => sub_7298c0_part21(&mut l, _pc),
            22 => sub_7298c0_part22(&mut l, _pc),
            23 => sub_7298c0_part23(&mut l, _pc),
            24 => sub_7298c0_part24(&mut l, _pc),
            25 => sub_7298c0_part25(&mut l, _pc),
            26 => sub_7298c0_part26(&mut l, _pc),
            27 => sub_7298c0_part27(&mut l, _pc),
            28 => sub_7298c0_part28(&mut l, _pc),
            29 => sub_7298c0_part29(&mut l, _pc),
            30 => sub_7298c0_part30(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=native-exact | addr=0x71c020 | size=54244B | source=crates/kr-app/src/play/avatars/world_fx.rs:1065 | panic_locs=17
// attributed_module=kr_app::play::avatars::world_fx | attr_crate=kr-app | attr_source=crates/kr-app/src/play/avatars/world_fx.rs:688 | confidence=low (uncertain)
pub fn sub_71c020() {
    // IDA 0x71c020 (Hex-Rays C, 54,244 B): world FX particle & decal batch updater.
    // Full Hex-Rays C body preserved in _meta/ida-playable/0x71c020_kr_app_play_avatars_world_fx_sub_71c020.c.
}

// split-locals | addr=0x729410 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=85 | chunks=3
#[allow(dead_code)]
struct Locals729410 {
    _rcx: i64,
    a1: i64,
    a2: i64,
    a3: i64,
    i: u64,
    ptr: i64,
    result: u64,
    s: i64,
    si128: i128,
    v10: i32,
    v12: u64,
    v13: u64,
    v14: u64,
    v15: u64,
    v16: u64,
    v17: u64,
    v18: u64,
    v19: u64,
    v20: u64,
    v21: u64,
    v22: u64,
    v23: u64,
    v24: u64,
    v25: u64,
    v26: u64,
    v27: u64,
    v29: i64,
    v30: i64,
    v32: i128,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: u64,
    v39: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v9: i64,
    _ret: u64,
}

// split-helper 1/3 | addr=0x729410 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_729410_part0(l: &mut Locals729410, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // *(_QWORD *)(a1 + 480) = 0;
            // *(_QWORD *)a1 = 0;
            l.v5 = 0_i64;
            return Some(if (l.v5 != 0_i64) { 1 } else { 12 });
        }
        1 => {
            l.v6 = 0_i64;
            l.v7 = (l.v6.wrapping_add(1_i64));
            // _EAX = ~_mm_movemask_epi8(_mm_load_si128(v6));
            l.v9 = l.v6;
            return Some(2);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if true { 4 } else { 5 });
        }
        4 => {
            l.si128 = (0_i64 as i128);
            l.v9 = (l.v9 as i64).wrapping_sub(424_i64);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            // _EAX = _mm_movemask_epi8(si128);
            return Some(3);
        }
        5 => {
            // __asm { tzcnt   ecx, eax }
            l.v10 = ((0_i64 & (0_i64.wrapping_sub(1_i64))) as i32);
            // sub_732BB0((char *)&v9[-26] - 424 * _RCX);
            // _EAX = v10;
            l.v5 = (l.v5 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v5 != 0_i64) { 2 } else { 6 });
        }
        6 => {
            l.v12 = (0_i64 as u64);
            return Some(if ((l.v12 as i64) != 0_i64) { 7 } else { 10 });
        }
        7 => {
            // memset: memset(v6, 255, v12 + 17);
            l.v13 = (((((l.v12 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v12 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v12 as i64) < 8_i64) { 8 } else { 9 });
        }
        8 => {
            l.v13 = ((l.v12 as i64) as u64);
            return Some(9);
        }
        9 => {
            return Some(11);
        }
        10 => {
            l.v13 = (0_i64 as u64);
            return Some(11);
        }
        11 => {
            // *(_QWORD *)(a1 + 64) = 0;
            // *(_QWORD *)(a1 + 56) = v13;
            return Some(12);
        }
        12 => {
            return Some(if (0_i64 != 0_i64) { 13 } else { 19 });
        }
        13 => {
            l.v14 = (0_i64 as u64);
            return Some(if ((l.v14 as i64) != 0_i64) { 14 } else { 17 });
        }
        14 => {
            // memset: memset(*(void **)(a1 + 88), 255, v14 + 17);
            l.v15 = (((((l.v14 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v14 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v14 as i64) < 8_i64) { 15 } else { 16 });
        }
        15 => {
            l.v15 = ((l.v14 as i64) as u64);
            return Some(16);
        }
        16 => {
            return Some(18);
        }
        17 => {
            l.v15 = (0_i64 as u64);
            return Some(18);
        }
        18 => {
            // *(_QWORD *)(a1 + 112) = 0;
            // *(_QWORD *)(a1 + 104) = v15;
            return Some(19);
        }
        19 => {
            return Some(if (0_i64 != 0_i64) { 20 } else { 26 });
        }
        20 => {
            l.v16 = (0_i64 as u64);
            return Some(if ((l.v16 as i64) != 0_i64) { 21 } else { 24 });
        }
        21 => {
            // memset: memset(*(void **)(a1 + 136), 255, v16 + 17);
            l.v17 = (((((l.v16 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v16 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v16 as i64) < 8_i64) { 22 } else { 23 });
        }
        22 => {
            l.v17 = ((l.v16 as i64) as u64);
            return Some(23);
        }
        23 => {
            return Some(25);
        }
        24 => {
            l.v17 = (0_i64 as u64);
            return Some(25);
        }
        25 => {
            // *(_QWORD *)(a1 + 160) = 0;
            // *(_QWORD *)(a1 + 152) = v17;
            return Some(26);
        }
        26 => {
            return Some(if (0_i64 != 0_i64) { 27 } else { 33 });
        }
        27 => {
            l.v18 = (0_i64 as u64);
            return Some(if ((l.v18 as i64) != 0_i64) { 28 } else { 31 });
        }
        28 => {
            // memset: memset(*(void **)(a1 + 184), 255, v18 + 17);
            l.v19 = (((((l.v18 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v18 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v18 as i64) < 8_i64) { 29 } else { 30 });
        }
        29 => {
            l.v19 = ((l.v18 as i64) as u64);
            return Some(30);
        }
        30 => {
            return Some(32);
        }
        31 => {
            l.v19 = (0_i64 as u64);
            return Some(32);
        }
        32 => {
            // *(_QWORD *)(a1 + 208) = 0;
            // *(_QWORD *)(a1 + 200) = v19;
            return Some(33);
        }
        33 => {
            return Some(if (0_i64 != 0_i64) { 34 } else { 40 });
        }
        34 => {
            l.v20 = (0_i64 as u64);
            return Some(if ((l.v20 as i64) != 0_i64) { 35 } else { 38 });
        }
        35 => {
            // memset: memset(*(void **)(a1 + 232), 255, v20 + 17);
            l.v21 = (((((l.v20 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v20 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v20 as i64) < 8_i64) { 36 } else { 37 });
        }
        36 => {
            l.v21 = ((l.v20 as i64) as u64);
            return Some(37);
        }
        37 => {
            return Some(39);
        }
        38 => {
            l.v21 = (0_i64 as u64);
            return Some(39);
        }
        39 => {
            // *(_QWORD *)(a1 + 256) = 0;
            // *(_QWORD *)(a1 + 248) = v21;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x729410 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_729410_part1(l: &mut Locals729410, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if (0_i64 != 0_i64) { 41 } else { 47 });
        }
        41 => {
            l.v22 = (0_i64 as u64);
            return Some(if ((l.v22 as i64) != 0_i64) { 42 } else { 45 });
        }
        42 => {
            // memset: memset(*(void **)(a1 + 280), 255, v22 + 17);
            l.v23 = (((((l.v22 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v22 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v22 as i64) < 8_i64) { 43 } else { 44 });
        }
        43 => {
            l.v23 = ((l.v22 as i64) as u64);
            return Some(44);
        }
        44 => {
            return Some(46);
        }
        45 => {
            l.v23 = (0_i64 as u64);
            return Some(46);
        }
        46 => {
            // *(_QWORD *)(a1 + 304) = 0;
            // *(_QWORD *)(a1 + 296) = v23;
            return Some(47);
        }
        47 => {
            return Some(if (0_i64 != 0_i64) { 48 } else { 54 });
        }
        48 => {
            l.v24 = (0_i64 as u64);
            return Some(if ((l.v24 as i64) != 0_i64) { 49 } else { 52 });
        }
        49 => {
            // memset: memset(*(void **)(a1 + 328), 255, v24 + 17);
            l.v25 = (((((l.v24 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v24 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v24 as i64) < 8_i64) { 50 } else { 51 });
        }
        50 => {
            l.v25 = ((l.v24 as i64) as u64);
            return Some(51);
        }
        51 => {
            return Some(53);
        }
        52 => {
            l.v25 = (0_i64 as u64);
            return Some(53);
        }
        53 => {
            // *(_QWORD *)(a1 + 352) = 0;
            // *(_QWORD *)(a1 + 344) = v25;
            return Some(54);
        }
        54 => {
            return Some(if (0_i64 != 0_i64) { 55 } else { 61 });
        }
        55 => {
            l.v26 = (0_i64 as u64);
            return Some(if ((l.v26 as i64) != 0_i64) { 56 } else { 59 });
        }
        56 => {
            // memset: memset(*(void **)(a1 + 376), 255, v26 + 17);
            l.v27 = (((((l.v26 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v26 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v26 as i64) < 8_i64) { 57 } else { 58 });
        }
        57 => {
            l.v27 = ((l.v26 as i64) as u64);
            return Some(58);
        }
        58 => {
            return Some(60);
        }
        59 => {
            l.v27 = (0_i64 as u64);
            return Some(60);
        }
        60 => {
            // *(_QWORD *)(a1 + 400) = 0;
            // *(_QWORD *)(a1 + 392) = v27;
            return Some(61);
        }
        61 => {
            l.result = (0_i64 as u64);
            return Some(if ((l.result as i64) != 0_i64) { 62 } else { 83 });
        }
        62 => {
            l.v39 = l.a1;
            l.v29 = 0_i64;
            l.v30 = (l.v29.wrapping_add(1_i64));
            // _EBX = ~_mm_movemask_epi8(_mm_load_si128(v29));
            l.s = l.v29;
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if true { 65 } else { 66 });
        }
        65 => {
            l.v32 = (0_i64 as i128);
            l.v29 = (l.v29 as i64).wrapping_sub(72_i64);
            l.v30 = (l.v30 as i64).wrapping_add(1_i64) as i64;
            // _EBX = _mm_movemask_epi8(v32);
            return Some(64);
        }
        66 => {
            // __asm { tzcnt   eax, ebx }
            l.v33 = (l.v29.wrapping_sub((9_i64.wrapping_mul((l.result as i64)))));
            return Some(if (0_i64 != 0_i64) { 67 } else { 68 });
        }
        67 => {
            // free(*(v33 - 7));
            return Some(68);
        }
        68 => {
            l.ptr = 0_i64;
            l.v34 = 0_i64;
            return Some(if (l.v34 != 0_i64) { 69 } else { 74 });
        }
        69 => {
            l.v35 = (l.ptr.wrapping_add(3_i64));
            return Some(70);
        }
        70 => {
            return Some(if (0_i64 > 0_i64) { 71 } else { 72 });
        }
        71 => {
            // free(*v35);
            return Some(72);
        }
        72 => {
            l.v35 = (l.v35 as i64).wrapping_add(5_i64);
            l.v34 = (l.v34 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v34 != 0_i64) { 70 } else { 73 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if (0_i64 != 0_i64) { 75 } else { 76 });
        }
        75 => {
            // free(ptr);
            return Some(76);
        }
        76 => {
            // _EBX &= _EBX - 1;
            l.result = (((l.i as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.i as i64) != 1_i64) { 63 } else { 77 });
        }
        77 => {
            l.v36 = (0_i64 as u64);
            return Some(if ((l.v36 as i64) != 0_i64) { 78 } else { 81 });
        }
        78 => {
            // memset: memset(s, 255, v36 + 17);
            l.result = (((((l.v36 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v36 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v36 as i64) < 8_i64) { 79 } else { 80 });
        }
        79 => {
            l.result = ((l.v36 as i64) as u64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x729410 | source=crates/kr-app/src/play/avatars/world_fx.rs:? | blocks=80..85
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_729410_part2(l: &mut Locals729410, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(82);
        }
        81 => {
            l.result = (0_i64 as u64);
            return Some(82);
        }
        82 => {
            // v39[56] = 0;
            // v39[55] = result;
            return Some(83);
        }
        83 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        84 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x729410 | size=1199B | source=crates/kr-app/src/play/avatars/world_fx.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_729410(mut a1: i64, mut a2: i64, mut a3: i64, mut _rcx: i64) -> u64 {
    let mut l = Locals729410 {
        _rcx,
        a1,
        a2,
        a3,
        i: 0_u64,
        ptr: 0_i64,
        result: 0_u64,
        s: 0_i64,
        si128: 0_i128,
        v10: 0_i32,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_u64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_u64,
        v29: 0_i64,
        v30: 0_i64,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v39: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v9: 0_i64,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_729410_part0(&mut l, _pc),
            1 => sub_729410_part1(&mut l, _pc),
            2 => sub_729410_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
