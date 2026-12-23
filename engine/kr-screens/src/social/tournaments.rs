// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/social/tournaments.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xcee368 | size=19207B | source=crates/kr-screens/src/social/tournaments.rs:25
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cee368(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    // function_cf2e6f(&v1);
    return 8_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd6478f | size=653B | source=crates/kr-screens/src/social/tournaments.rs:44
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d6478f(a1: i64, a2: i64, a3: u64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: u64 = 0_u64;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labd649da,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = 0_i64;
                v4 = (0_i64 as i128);
                v5 = (0_i64 as i128);
                v6 = ((v4 as i64) as i128);
                if ((a3 as i64) != 0_i64) {
                    v7 = (a2.wrapping_add(8_i64));
                    v8 = 0_i64;
                    v9 = (a2.wrapping_add(16_i64));
                    v10 = 0_i64;
                    v11 = 0_i64;
                    // function_a05bb0(v8, v10);
                    v12 = 0_i64;
                    v13 = ((a3 as i64) as i128);
                    v14 = (0_i64 as i128);
                    v15 = ((v14 as i64).wrapping_add(a2));
                    // function_a05bb0(*(int64_t *)(v15 - 16), *(int64_t *)(v15 - 8));
                    v16 = (0_i64 as i128);
                    // __asm_ucomisd_96(v16, v12);
                    if ((v14 as i64) == 0_i64) {
                        // __asm_ucomisd(v1, v16);
                        v19 = v9;
                        v20 = (-1_i64 as u64);
                        while (((v20 as i64).wrapping_sub((a3 as i64))) != -1_i64) {
                            v21 = (v19 as u64);
                            v22 = 0_i64;
                            v23 = 0_i64;
                            // function_a05bb0(v22, v23);
                            v19 = ((v21 as i64).wrapping_add(24_i64));
                            // __asm_ucomisd_96(v1, v11);
                            if (0_i64 != 0_i64) {
                                if ((v20 as i64) >= (a3 as i64)) {
                                    panic!("index out of bounds");
                                }
                                v24 = 0_i64;
                                v25 = 0_i64;
                                v26 = 0_i64;
                                // function_a33cc0(v25, v26, 10);
                                v27 = 0_i64;
                                // function_a33cc0(v22, v23, 10);
                                v28 = (0_i64 as i128);
                                v29 = (0_i64 as i128);
                                v30 = (0_i64 as i128);
                                v31 = 0_i64;
                                v32 = 0_i64;
                                // function_30da80(&v17, v25, v26, v18);
                                // function_cd7a4d(&v3, &v17);
                                // function_30da80(&v17, v22, v23, v18);
                                // function_cd7a4d(&v3, &v17);
                                v5 = (0_i64 as i128);
                                v6 = (0_i64 as i128);
                                { _block = CfgBlock::Labd649da; continue; }
                            }
                            // v20++;
                        }
                        v33 = (0_i64 as i128);
                        v5 = (0_i64 as i128);
                        v6 = ((v33 as i64) as i128);
                    } else {
                        // __asm_ucomisd(v16, v1);
                        // function_a33cc0(v8, v10, 10);
                        v34 = 0_i64;
                        // function_30da80(&v17, v8, v10, v18);
                        // function_cd7a4d(&v3, &v17);
                        v5 = (0_i64 as i128);
                        v6 = (0_i64 as i128);
                    }
                }
                { _block = CfgBlock::Labd649da; continue; }
                _block = CfgBlock::Labd649da;
                continue;
            }
            CfgBlock::Labd649da => {
                v36 = 0_i64;
                // *(int64_t *)(a1 + 16) = *(int64_t *)(v36 + 56);
                // *(int64_t *)a1 = *(int64_t *)(v36 + 40);
                result = 0_i64;
                // *(int64_t *)(a1 + 8) = result;
                // *(int64_t *)(a1 + 24) = __asm_movsd(v6);
                // *(int64_t *)(a1 + 32) = __asm_movsd(v5);
                return result;
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=396 | chunks=10
#[allow(dead_code)]
struct LocalsD61CF3 {
    a1: i64,
    a2: i64,
    v1: u32,
    v10: i64,
    v100: i128,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: u64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i32,
    v116: u32,
    v117: i64,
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
    v127: i128,
    v128: i128,
    v129: i64,
    v13: i128,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i128,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i128,
    v141: i128,
    v142: i64,
    v143: i128,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i128,
    v150: u64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i32,
    v157: i128,
    v158: i64,
    v159: i128,
    v16: u64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i128,
    v169: i128,
    v17: u64,
    v170: i128,
    v171: bool,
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
    v187: i128,
    v188: i128,
    v189: i128,
    v19: i64,
    v190: i128,
    v191: i128,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i128,
    v199: i128,
    v2: i64,
    v20: i64,
    v200: i128,
    v201: i64,
    v202: i128,
    v203: i128,
    v204: i128,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i128,
    v211: i128,
    v212: i128,
    v213: i128,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i128,
    v218: i128,
    v219: i128,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: i64,
    v223: i64,
    v224: i128,
    v225: i64,
    v226: i64,
    v227: i128,
    v228: i128,
    v229: i128,
    v23: i64,
    v230: i128,
    v231: i64,
    v232: i128,
    v233: i128,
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
    v245: i128,
    v246: i128,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i128,
    v255: i128,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i128,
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
    v274: i32,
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
    v29: i64,
    v290: i64,
    v291: i128,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i128,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i128,
    v303: i128,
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
    v319: i128,
    v32: i64,
    v320: i128,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i128,
    v331: i64,
    v332: i64,
    v333: u64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: u64,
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
    v357: i128,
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
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: u64,
    v374: u64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: u64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i128,
    v39: bool,
    v390: i128,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: u64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i32,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i128,
    v426: u64,
    v427: i64,
    v428: i64,
    v429: u64,
    v43: i64,
    v430: u64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i128,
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
    v454: u64,
    v455: u64,
    v456: i64,
    v457: i128,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i128,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: u64,
    v493: i128,
    v494: i128,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i128,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i128,
    v509: i64,
    v51: i64,
    v510: i128,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: u64,
    v516: i128,
    v517: i64,
    v518: bool,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i128,
    v524: u64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i128,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i128,
    v535: i64,
    v536: i64,
    v537: i128,
    v538: i64,
    v539: i128,
    v54: i128,
    v540: i128,
    v541: i128,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i128,
    v549: i128,
    v55: i64,
    v550: i128,
    v551: i64,
    v552: i128,
    v553: i128,
    v554: i64,
    v555: i128,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i128,
    v565: i128,
    v566: i128,
    v567: i128,
    v568: i128,
    v569: i128,
    v57: i64,
    v570: i128,
    v571: i128,
    v572: i128,
    v573: i128,
    v574: i128,
    v575: i128,
    v576: i128,
    v577: i64,
    v579: i64,
    v58: i64,
    v580: i64,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: i64,
    v587: i64,
    v588: i64,
    v589: i64,
    v59: i128,
    v590: i64,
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
    v600: i64,
    v601: i64,
    v602: i64,
    v603: i64,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: i64,
    v608: i64,
    v609: i64,
    v61: i128,
    v610: i64,
    v611: i64,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: u32,
    v617: i64,
    v618: i64,
    v619: i64,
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
    v634: u32,
    v635: i64,
    v636: u64,
    v637: u64,
    v638: i64,
    v639: i64,
    v64: i64,
    v640: i64,
    v641: i128,
    v642: i128,
    v643: u32,
    v644: i128,
    v645: i64,
    v646: i64,
    v647: i128,
    v648: i128,
    v649: i128,
    v65: i64,
    v650: i128,
    v651: i128,
    v652: i128,
    v653: i128,
    v654: i64,
    v655: i64,
    v656: i64,
    v657: i64,
    v658: i64,
    v659: i64,
    v66: i64,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i64,
    v664: i64,
    v665: i64,
    v666: i64,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i64,
    v670: i64,
    v671: i64,
    v672: i64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: u64,
    v677: i64,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i64,
    v684: i64,
    v685: i64,
    v686: i64,
    v687: i64,
    v688: i64,
    v689: i64,
    v69: i64,
    v690: i64,
    v691: i64,
    v692: i64,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: i64,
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
    v709: i64,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: i64,
    v714: i64,
    v715: i64,
    v716: i64,
    v717: i64,
    v718: i64,
    v719: i64,
    v72: i128,
    v720: i64,
    v721: i64,
    v722: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i128,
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
    v89: i128,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i128,
    v96: i128,
    v97: i128,
    v98: i32,
    v99: i128,
    _ret: i64,
}

// split-helper 1/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part0(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // function_13120b0((int128_t *)a1, a2);
            // *(char *)(a1 + 60) = 1;
            l.v1 = (0_i64 as u32);
            // function_130e130(*(int64_t *)(a1 + 32), v1);
            l.v2 = 0_i64;
            // __asm_movaps(__asm_movsd_92(*(int64_t *)v2));
            // __asm_movsd(__asm_movsd_92(*(int64_t *)(v2 + 8)));
            l.v3 = 0_i64;
            // function_ef213f(&v4, v3);
            l.v6 = 0_i64;
            l.v7 = 0_i64;
            l.v8 = 0_i64;
            return Some(if (l.v8 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v9 = (l.v6.wrapping_add(96_i64));
            l.v10 = 0_i64;
            return Some(37);
        }
        2 => {
            return Some(17);
        }
        3 => {
            // __asm_movups_97(v13, __asm_movaps_98(g456));
            // __asm_movups_97(0, __asm_movaps_98(*(int128_t *)&g455));
            l.v14 = 0_i64;
            // function_f018b4((int64_t *)&v15, v8 + 200);
            l.v12 = (0_i64 as u64);
            return Some(if (l.v14 >= (l.v12 as i64)) { 4 } else { 6 });
        }
        4 => {
            return Some(39);
        }
        5 => {
            return Some(16);
        }
        6 => {
            l.v16 = (0_i64 as u64);
            l.v17 = (0_i64 as u64);
            return Some(if ((l.v17 as i64) > (l.v12 as i64)) { 7 } else { 13 });
        }
        7 => {
            return Some(if (0_i64 == -1_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(39);
        }
        9 => {
            return Some(12);
        }
        10 => {
            // function_4db388(&v14, 0, v12, 56);
            return Some(39);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(15);
        }
        13 => {
            // function_4db388(&v14, 0, v12, 56);
            return Some(39);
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
            l.v19 = 0_i64;
            // *v20 = 4;
            // function_13144b0(v21, v22, (char *)&g42, 4);
            // *(int64_t *)v24 = v23;
            // *(int64_t *)(v6 + 1248) = 0x15ebab2;
            // function_cd549c(v25, &g45, (int128_t *)v24, 4);
            // function_cf5b55(v26, v27);
            // function_13130d0(v22, v28, v24, 4);
            // function_cf3407(v29);
            // function_3f795d(*(int64_t *)v30, v31, v24, 4);
            // function_3f795d(*v32, *v33, v24, 4);
            // function_3f795d(*(int64_t *)v34, *(int64_t *)(v6 + 440), v24, 4);
            l.v35 = 0_i64;
            // function_3f795d(*(int64_t *)v36, v35, v24, 4);
            l.v38 = (0_i64 as u64);
            l.v39 = (0_i64 != 0_i64);
            l.v40 = l.v19;
            l.v42 = ((l.v41 as i64).wrapping_add(1_i64));
            l.v43 = 4_i64;
            l.v44 = l.v24;
            l.v45 = l.v35;
            return Some(if (l.v19 == (l.v38 as i64)) { 19 } else { 21 });
        }
        19 => {
            return Some(385);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(321);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v169 = ((l.v168 as i64) as i128);
            // __asm_ucomisd(v170, v169);
            return Some(if (0_i64 == 0_i64) { 24 } else { 25 });
        }
        24 => {
            // function_a53c60(v47, v169);
            l.v176 = 0_i64;
            l.v177 = 0_i64;
            l.v178 = 0_i64;
            l.v179 = 0_i64;
            // function_3f795d(*v26, v176, v177, v178);
            // *v20 = 1;
            // *v174 = (char)v179 == 0 ? 1 : *v174 % 256;
            // *v55 = v179 & 0xffffffff ^ 1;
            return Some(25);
        }
        25 => {
            l.v181 = (l.v180.wrapping_add(24_i64));
            l.v183 = l.v182;
            l.v185 = l.v184;
            l.v186 = l.v181;
            l.v188 = ((l.v187 as i64) as i128);
            l.v189 = ((l.v169 as i64) as i128);
            l.v190 = ((l.v187 as i64) as i128);
            return Some(if (l.v181 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(307);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(280);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v218 = ((l.v202 as i64) as i128);
            l.v219 = ((l.v203 as i64) as i128);
            l.v220 = ((l.v204 as i64) as i128);
            l.v221 = (0_i64 as i128);
            l.v222 = 0_i64;
            l.v223 = l.v205;
            return Some(32);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v232 = ((l.v221 as i64) as i128);
            l.v233 = ((l.v220 as i64) as i128);
            return Some(if (l.v192 != 0_i64) { 33 } else { 34 });
        }
        33 => {
            l.v234 = 0_i64;
            l.v239 = ((l.v218 as i64) as i128);
            l.v240 = ((l.v219 as i64) as i128);
            l.v241 = ((l.v233 as i64) as i128);
            l.v242 = ((l.v232 as i64) as i128);
            return Some(35);
        }
        34 => {
            // *v215 = __asm_movsd(v233);
            // *v238 = __asm_movsd(v232);
            // function_163b573();
            l.v243 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            l.v246 = (0_i64 as i128);
            l.v247 = 0_i64;
            // *v237 = v247;
            l.v234 = l.v247;
            l.v239 = ((l.v245 as i64) as i128);
            l.v240 = ((l.v246 as i64) as i128);
            l.v241 = ((l.v244 as i64) as i128);
            l.v242 = ((l.v243 as i64) as i128);
            return Some(35);
        }
        35 => {
            l.v248 = 0_i64;
            // *(int64_t *)v248 = v222;
            // *(int64_t *)(v248 + 8) = __asm_movsd(v242);
            // *(int64_t *)(v248 + 16) = __asm_movsd(v239);
            // *(int64_t *)(v248 + 24) = __asm_movsd(v241);
            l.v249 = (l.v192.wrapping_add(1_i64));
            // *v250 = v249;
            // *v215 = v223;
            l.v171 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { l.v192.wrapping_rem(_d) } }) != 0_i64);
            l.v168 = ((l.v239 as i64) as i128);
            l.v170 = ((l.v240 as i64) as i128);
            l.v187 = ((l.v242 as i64) as i128);
            l.v184 = l.v249;
            l.v182 = l.v223;
            return Some(23);
        }
        36 => {
            return Some(37);
        }
        37 => {
            // *(int64_t *)(v6 + 512) = function_ceaa1f();
            // *(int64_t *)(v6 + 504) = v10;
            // *(int64_t *)v9 = (int64_t)&g33;
            l.v251 = (l.v6.wrapping_sub(8_i64));
            // *(int64_t *)v251 = 8;
            // *(int64_t *)(v6 + 488) = 0;
            // *(int64_t *)(v6 + 136) = 0;
            l.v252 = (l.v6.wrapping_add(56_i64));
            l.v253 = l.v251;
            l.v255 = ((l.v254 as i64) as i128);
            l.v256 = 0_i64;
            l.v258 = l.v257;
            l.v259 = 8_i64;
            return Some(47);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v718 = 0_i64;
            return Some(if ((l.v12 as i64) == 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part1(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            // *(int64_t *)(v6 + (int64_t)&g497) = 0;
            // function_f278dc(*v718, 0);
            return Some(41);
        }
        41 => {
            l.v719 = (l.v6.wrapping_add(136_i64));
            // *v719 = v12;
            // *(int64_t *)(v6 + 96) = v8;
            // *(int64_t *)(v6 + 128) = 0;
            l.v720 = 0_i64;
            // *(int64_t *)(v6 + 320) = 0;
            // *(int64_t *)(v6 + 64) = v720;
            l.v721 = 0_i64;
            l.v722 = (l.v6.wrapping_add(56_i64));
            // *v722 = 0;
            l.v308 = l.v721;
            l.v305 = 0_i64;
            l.v301 = l.v720;
            l.v306 = l.v721;
            return Some(if (l.v721 > 0_i64) { 42 } else { 44 });
        }
        42 => {
            l.v353 = (l.v6.wrapping_sub(8_i64));
            l.v356 = l.v722;
            l.v355 = l.v721;
            l.v354 = 0_i64;
            l.v358 = l.v721;
            return Some(114);
        }
        43 => {
            return Some(46);
        }
        44 => {
            return Some(84);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v260 = l.v258;
            l.v261 = ((l.v255 as i64) as i128);
            l.v20 = l.v253;
            // *v20 = 8;
            l.v262 = (l.v6.wrapping_add(360_i64));
            l.v29 = l.v262;
            // *v29 = 0;
            l.v263 = (l.v6.wrapping_add(368_i64));
            // *v263 = 8;
            l.v264 = (l.v6.wrapping_add(376_i64));
            // *v264 = 0;
            l.v28 = (l.v6.wrapping_add(1320_i64));
            l.v25 = l.v28;
            // *v25 = 0;
            l.v265 = (l.v6.wrapping_add(32_i64));
            l.v18 = l.v265;
            // *v18 = 8;
            l.v266 = (l.v6.wrapping_add(1328_i64));
            // *v266 = 8;
            l.v267 = (l.v6.wrapping_add(1336_i64));
            // *v267 = 0;
            l.v67 = l.v252;
            // *v67 = v256;
            l.v268 = 0_i64;
            l.v269 = (l.v259.wrapping_add(l.v268));
            l.v270 = (l.v6.wrapping_add(16_i64));
            l.v196 = l.v270;
            // *v196 = 0;
            l.v137 = (l.v6.wrapping_add(64_i64));
            // *v137 = v259;
            l.v271 = l.v259;
            l.v272 = 8_i64;
            return Some(if (l.v268 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v273 = 0_i64;
            return Some(68);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if true { 52 } else { 67 });
        }
        52 => {
            l.v274 = (l.v272 as i32);
            l.v275 = l.v271;
            l.v276 = (l.v275.wrapping_add(56_i64));
            l.v277 = (l.v275.wrapping_add(24_i64));
            l.v278 = 0_i64;
            return Some(53);
        }
        53 => {
            return Some(if (0_i64 != 0_i64) { 54 } else { 60 });
        }
        54 => {
            l.v279 = 0_i64;
            return Some(if (l.v279 == 0_i64) { 55 } else { 56 });
        }
        55 => {
            // function_ee57b5(v262);
            return Some(56);
        }
        56 => {
            l.v280 = 0_i64;
            // *(int64_t *)v280 = v275;
            // *(int32_t *)(v280 + 8) = v274;
            // *(int64_t *)(v280 + 16) = v277;
            l.v281 = (l.v279.wrapping_add(1_i64));
            // *v264 = v281;
            l.v282 = l.v276;
            l.v273 = l.v281;
            return Some(if (l.v276 == l.v269) { 57 } else { 59 });
        }
        57 => {
            return Some(69);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v275 = l.v282;
            l.v276 = (l.v275.wrapping_add(56_i64));
            l.v277 = (l.v275.wrapping_add(24_i64));
            l.v278 = 0_i64;
            return Some(53);
        }
        60 => {
            l.v283 = 0_i64;
            return Some(if (l.v283 != 0_i64) { 61 } else { 62 });
        }
        61 => {
            l.v284 = 0_i64;
            l.v285 = l.v283;
            return Some(63);
        }
        62 => {
            // function_d8a10a(v28);
            l.v286 = 0_i64;
            // *v18 = v286;
            l.v284 = l.v286;
            l.v285 = 0_i64;
            return Some(63);
        }
        63 => {
            l.v287 = 0_i64;
            // *(int64_t *)v287 = v275;
            // *(int64_t *)(v287 + 8) = v277;
            l.v288 = (l.v285.wrapping_add(1_i64));
            // *v196 = v288;
            // *v267 = v288;
            l.v271 = l.v276;
            l.v272 = l.v284;
            return Some(if (l.v276 == l.v269) { 64 } else { 66 });
        }
        64 => {
            return Some(49);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(51);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v289 = l.v273;
            l.v290 = 0_i64;
            l.v291 = ((l.v261 as i64) as i128);
            l.v292 = l.v289;
            l.v293 = l.v290;
            return Some(if (l.v289 >= 2_i64) { 70 } else { 81 });
        }
        70 => {
            l.v296 = ((l.v261 as i64) as i128);
            l.v295 = l.v289;
            l.v294 = l.v290;
            return Some(if (l.v289 >= 21_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(116);
        }
        72 => {
            return Some(80);
        }
        73 => {
            l.v297 = 0_i64;
            // *v20 = 24;
            l.v291 = ((l.v261 as i64) as i128);
            l.v292 = l.v289;
            l.v293 = l.v290;
            l.v298 = 24_i64;
            return Some(if (l.v297 != 24_i64) { 74 } else { 78 });
        }
        74 => {
            // function_d65a4e(v290, v298 + v290);
            l.v299 = (l.v298.wrapping_add(24_i64));
            l.v291 = ((l.v261 as i64) as i128);
            l.v292 = l.v289;
            l.v293 = l.v290;
            l.v298 = l.v299;
            return Some(75);
        }
        75 => {
            return Some(if (l.v297 != l.v299) { 76 } else { 77 });
        }
        76 => {
            // function_d65a4e(v290, v298 + v290);
            l.v299 = (l.v298.wrapping_add(24_i64));
            l.v291 = ((l.v261 as i64) as i128);
            l.v292 = l.v289;
            l.v293 = l.v290;
            l.v298 = l.v299;
            return Some(75);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(95);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part2(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(83);
        }
        81 => {
            return Some(95);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v300 = l.v301;
            l.v303 = ((l.v302 as i64) as i128);
            l.v304 = (l.v305.wrapping_sub(l.v306));
            l.v307 = l.v308;
            l.v309 = l.v300;
            return Some(if (l.v304 != 0_i64) { 85 } else { 89 });
        }
        85 => {
            l.v310 = (l.v6.wrapping_add(56_i64));
            l.v311 = (l.v6.wrapping_add(64_i64));
            // *v311 = v300;
            l.v312 = 0_i64;
            l.v313 = (l.v6.wrapping_add(784_i64));
            l.v314 = 0_i64;
            l.v315 = 0_i64;
            l.v316 = 0_i64;
            // function_30da80((int64_t *)v313, *(int64_t *)(v315 + 8), *(int64_t *)(v315 + 16), v312);
            l.v317 = 0_i64;
            // function_ee791e(v6 + 808, *(int64_t *)(v315 + 32), v317);
            // *(int64_t *)(v6 + 832) = v316;
            l.v318 = 0_i64;
            // *(int64_t *)(v318 + 48) = v316;
            l.v319 = (0_i64 as i128);
            l.v320 = (0_i64 as i128);
            // __asm_movupd(*(int128_t *)(v318 + 32), __asm_movupd_94(*(int128_t *)(v6 + 816)));
            // __asm_movupd(*(int128_t *)(v318 + 16), v320);
            // __asm_movups_97(*(int128_t *)v318, v319);
            l.v321 = -1_i64;
            l.v322 = l.v321;
            // v314 += 56;
            return Some(86);
        }
        86 => {
            return Some(if (l.v304 != l.v321) { 87 } else { 88 });
        }
        87 => {
            l.v315 = 0_i64;
            l.v316 = 0_i64;
            // function_30da80((int64_t *)v313, *(int64_t *)(v315 + 8), *(int64_t *)(v315 + 16), v312);
            l.v317 = 0_i64;
            // function_ee791e(v6 + 808, *(int64_t *)(v315 + 32), v317);
            // *(int64_t *)(v6 + 832) = v316;
            l.v318 = 0_i64;
            // *(int64_t *)(v318 + 48) = v316;
            l.v319 = (0_i64 as i128);
            l.v320 = (0_i64 as i128);
            // __asm_movupd(*(int128_t *)(v318 + 32), __asm_movupd_94(*(int128_t *)(v6 + 816)));
            // __asm_movupd(*(int128_t *)(v318 + 16), v320);
            // __asm_movups_97(*(int128_t *)v318, v319);
            l.v321 = (l.v322.wrapping_sub(1_i64));
            l.v322 = l.v321;
            // v314 += 56;
            return Some(86);
        }
        88 => {
            // *v310 = *v310 - v321;
            l.v307 = l.v317;
            l.v309 = 0_i64;
            return Some(89);
        }
        89 => {
            l.v323 = (l.v6.wrapping_add(96_i64));
            l.v324 = l.v323;
            l.v325 = 0_i64;
            l.v326 = 0_i64;
            l.v9 = l.v323;
            l.v254 = ((l.v303 as i64) as i128);
            l.v10 = l.v307;
            l.v257 = l.v304;
            return Some(if (l.v326 == -1_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(37);
        }
        91 => {
            return Some(94);
        }
        92 => {
            // *(int64_t *)(v6 + 488) = v326;
            // *v324 = *(int64_t *)(v6 + (int64_t)&g498);
            // *(int64_t *)(v6 + 136) = *(int64_t *)(v6 + (int64_t)&g499);
            // *(int64_t *)(v6 + 512) = *(int64_t *)(v325 + 232);
            // *(int64_t *)(v6 + 504) = *(int64_t *)(v325 + 240);
            l.v327 = (l.v6.wrapping_add(56_i64));
            l.v252 = l.v327;
            l.v253 = (l.v6.wrapping_sub(8_i64));
            l.v255 = ((l.v303 as i64) as i128);
            l.v256 = 0_i64;
            l.v258 = l.v304;
            l.v259 = l.v309;
            return Some(47);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v328 = l.v293;
            l.v329 = l.v292;
            l.v330 = ((l.v291 as i64) as i128);
            l.v331 = (l.v328.wrapping_add(8_i64));
            l.v332 = (l.v328.wrapping_add(16_i64));
            l.v333 = (0_i64 as u64);
            l.v334 = l.v332;
            l.v335 = l.v331;
            l.v336 = l.v331;
            l.v337 = l.v332;
            return Some(if (l.v329 != 0_i64) { 96 } else { 100 });
        }
        96 => {
            l.v338 = 1_i64;
            // *(int64_t *)(v335 - 8) = *(int64_t *)(v334 - 16);
            // *(int64_t *)v335 = *(int64_t *)v334;
            l.v339 = (l.v335.wrapping_add(16_i64));
            l.v340 = (l.v334.wrapping_add(24_i64));
            l.v341 = l.v338;
            l.v334 = l.v340;
            l.v335 = l.v339;
            l.v336 = l.v339;
            l.v337 = l.v340;
            return Some(97);
        }
        97 => {
            return Some(if (l.v329 != l.v338) { 98 } else { 99 });
        }
        98 => {
            l.v338 = (l.v341.wrapping_add(1_i64));
            // *(int64_t *)(v335 - 8) = *(int64_t *)(v334 - 16);
            // *(int64_t *)v335 = *(int64_t *)v334;
            l.v339 = (l.v335.wrapping_add(16_i64));
            l.v340 = (l.v334.wrapping_add(24_i64));
            l.v341 = l.v338;
            l.v334 = l.v340;
            l.v335 = l.v339;
            l.v336 = l.v339;
            l.v337 = l.v340;
            return Some(97);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v342 = l.v337;
            l.v343 = l.v336;
            l.v344 = (0_i64 as u64);
            // *v20 = 8;
            // function_4e0e74(0, 8, v342, v343);
            l.v345 = l.v343;
            l.v346 = l.v342;
            l.v347 = l.v328;
            return Some(if (0_i64 != 0_i64) { 101 } else { 111 });
        }
        101 => {
            l.v351 = 0_i64;
            l.v349 = l.v343;
            l.v350 = l.v342;
            l.v348 = 8_i64;
            return Some(if (l.v351 == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(128);
        }
        103 => {
            return Some(110);
        }
        104 => {
            // *v20 = 8;
            l.v352 = 0_i64;
            l.v345 = l.v351;
            l.v346 = 8_i64;
            l.v347 = l.v352;
            return Some(if (l.v352 != 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(118);
        }
        106 => {
            return Some(109);
        }
        107 => {
            // *v20 = 8;
            panic!("allocation failed");
            l.v349 = l.v351;
            l.v350 = 8_i64;
            l.v348 = l.v352;
            return Some(128);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(113);
        }
        111 => {
            return Some(118);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            // *v353 = 56;
            // function_16c957(v6 + (int64_t)&g495, (int32_t)v354, v355, 8, 56);
            // *v356 = *(int64_t *)(v6 + (int64_t)&g495 + 16);
            l.v302 = ((l.v357 as i64) as i128);
            l.v308 = l.v355;
            l.v305 = 0_i64;
            l.v301 = 0_i64;
            l.v306 = l.v358;
            return Some(84);
        }
        115 => {
            return Some(116);
        }
        116 => {
            // function_d65997(v294, v295);
            l.v291 = ((l.v296 as i64) as i128);
            l.v292 = l.v295;
            l.v293 = l.v294;
            return Some(95);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v359 = l.v347;
            l.v360 = l.v345;
            l.v361 = 0_i64;
            l.v47 = (l.v6.wrapping_add(784_i64));
            l.v26 = l.v47;
            // *v26 = v361;
            l.v57 = (l.v6.wrapping_add(792_i64));
            // *v57 = v359;
            l.v362 = (l.v6.wrapping_add(800_i64));
            l.v48 = l.v362;
            // *v48 = v329;
            // *v20 = 8;
            // function_4e0e74(0, 8, v346, v360);
            l.v363 = 0_i64;
            return Some(if ((l.v333 as i64) > (l.v361.wrapping_sub(l.v329))) { 119 } else { 121 });
        }
        119 => {
            // *v20 = 16;
            // function_16c957(v47, (int32_t)v329, v333, 8, 16);
            l.v370 = 8_i64;
            l.v368 = 0_i64;
            l.v364 = 0_i64;
            l.v366 = 0_i64;
            return Some(130);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part3(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(127);
        }
        121 => {
            l.v370 = l.v360;
            l.v368 = l.v329;
            l.v364 = l.v359;
            l.v366 = l.v361;
            l.v371 = l.v360;
            l.v369 = l.v329;
            l.v365 = l.v359;
            l.v367 = l.v361;
            return Some(if ((l.v333 as i64) == 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(132);
        }
        123 => {
            return Some(126);
        }
        124 => {
            return Some(130);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            // free((int64_t *)v328);
            l.v345 = l.v349;
            l.v346 = l.v350;
            l.v347 = l.v348;
            return Some(118);
        }
        129 => {
            return Some(130);
        }
        130 => {
            // memcpy: memcpy((int64_t *)(16 * v368 + v364), (int64_t *)v363, 16 * (int32_t)v333);
            l.v371 = l.v370;
            l.v369 = l.v368;
            l.v365 = l.v364;
            l.v367 = l.v366;
            return Some(132);
        }
        131 => {
            return Some(132);
        }
        132 => {
            // *v18 = v365;
            l.v372 = (l.v6.wrapping_add(8_i64));
            l.v55 = l.v372;
            // *v55 = v367;
            l.v373 = ((l.v369.wrapping_add((l.v333 as i64))) as u64);
            // function_d6598c(*v25, v363);
            // *v20 = 48;
            l.v374 = (0_i64 as u64);
            // *v25 = v374;
            // *v266 = 48;
            // *v267 = 0;
            l.v375 = l.v371;
            l.v376 = 48_i64;
            l.v377 = 0_i64;
            return Some(if ((l.v373 as i64) > (l.v374 as i64)) { 133 } else { 134 });
        }
        133 => {
            // *v20 = 48;
            // function_16c957(v28, 0, v373, 8, 48);
            l.v375 = 8_i64;
            l.v376 = 0_i64;
            l.v377 = 0_i64;
            return Some(134);
        }
        134 => {
            l.v378 = l.v377;
            l.v379 = l.v376;
            l.v380 = l.v375;
            l.v381 = (l.v6.wrapping_add(224_i64));
            // *v381 = v379;
            l.v382 = 0_i64;
            l.v383 = l.v378;
            return Some(if (l.v382 != 0_i64) { 135 } else { 139 });
        }
        135 => {
            l.v384 = 0_i64;
            l.v385 = 0_i64;
            l.v386 = l.v382;
            l.v387 = 0_i64;
            l.v388 = 0_i64;
            // function_30da80(v26, *(int64_t *)(v387 + 8), *(int64_t *)(v387 + 16), v380);
            // function_ee791e(v6 + 808, *(int64_t *)(v388 + 8), *(int64_t *)(v388 + 16));
            l.v389 = (0_i64 as i128);
            l.v390 = (0_i64 as i128);
            // __asm_movupd(*(int128_t *)(v384 + 32), __asm_movupd_94(*(int128_t *)(v6 + 816)));
            // __asm_movupd(*(int128_t *)(v384 + 16), v390);
            // __asm_movups_97(*(int128_t *)v384, v389);
            // v386 -= 16;
            // v384 += 48;
            // v385 += 16;
            return Some(136);
        }
        136 => {
            return Some(if (l.v386 != 0_i64) { 137 } else { 138 });
        }
        137 => {
            l.v387 = 0_i64;
            l.v388 = 0_i64;
            // function_30da80(v26, *(int64_t *)(v387 + 8), *(int64_t *)(v387 + 16), v380);
            // function_ee791e(v6 + 808, *(int64_t *)(v388 + 8), *(int64_t *)(v388 + 16));
            l.v389 = (0_i64 as i128);
            l.v390 = (0_i64 as i128);
            // __asm_movupd(*(int128_t *)(v384 + 32), __asm_movupd_94(*(int128_t *)(v6 + 816)));
            // __asm_movupd(*(int128_t *)(v384 + 16), v390);
            // __asm_movups_97(*(int128_t *)v384, v389);
            // v386 -= 16;
            // v384 += 48;
            // v385 += 16;
            return Some(136);
        }
        138 => {
            l.v383 = 0_i64;
            return Some(139);
        }
        139 => {
            l.v391 = l.v383;
            // function_d6598c(*v55, *v18);
            l.v392 = (l.v6.wrapping_add(640_i64));
            // *v392 = *v25;
            // *v20 = 24;
            // *v196 = 8;
            // *v25 = function_cd54bf(v391, 8, 24, v380);
            // *v266 = 24;
            // *v267 = 0;
            // function_184b37e(v28, v391);
            l.v393 = 0_i64;
            l.v394 = l.v393;
            return Some(if (l.v391 != 0_i64) { 140 } else { 144 });
        }
        140 => {
            // *v18 = v393;
            l.v395 = 0_i64;
            l.v396 = 0_i64;
            l.v397 = 0_i64;
            // function_30da80(v26, *(int64_t *)(v397 + 8), *(int64_t *)(v397 + 16), v380);
            l.v398 = 0_i64;
            // *(int64_t *)(v398 + 16) = *v48;
            // __asm_movups_97(*(int128_t *)v398, __asm_movups(*(int128_t *)v47));
            l.v399 = (l.v396.wrapping_sub(1_i64));
            // v395 += 24;
            return Some(141);
        }
        141 => {
            return Some(if ((l.v396.wrapping_add(l.v391)) != 1_i64) { 142 } else { 143 });
        }
        142 => {
            l.v396 = l.v399;
            l.v397 = 0_i64;
            // function_30da80(v26, *(int64_t *)(v397 + 8), *(int64_t *)(v397 + 16), v380);
            l.v398 = 0_i64;
            // *(int64_t *)(v398 + 16) = *v48;
            // __asm_movups_97(*(int128_t *)v398, __asm_movups(*(int128_t *)v47));
            l.v399 = (l.v396.wrapping_sub(1_i64));
            // v395 += 24;
            return Some(141);
        }
        143 => {
            l.v394 = 0_i64;
            return Some(144);
        }
        144 => {
            l.v27 = l.v28;
            // *(int128_t *)(v6 + 1136) = (int128_t)__asm_movaps(__asm_movups(*v27));
            // *(int64_t *)(v6 + 1152) = v394;
            l.v215 = (l.v6.wrapping_add(240_i64));
            l.v400 = 0_i64;
            l.v401 = 0_i64;
            l.v402 = (l.v6.wrapping_add(208_i64));
            // *v402 = v391;
            return Some(if (l.v401 == 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(166);
        }
        146 => {
            return Some(165);
        }
        147 => {
            l.v403 = (l.v400.wrapping_add(592_i64));
            return Some(if (0_i64 == -1_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(166);
        }
        149 => {
            return Some(164);
        }
        150 => {
            // *v20 = 22;
            l.v404 = 0_i64;
            return Some(if (l.v404 == 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(166);
        }
        152 => {
            return Some(163);
        }
        153 => {
            return Some(if (0_i64 != 4_i64) { 154 } else { 156 });
        }
        154 => {
            return Some(166);
        }
        155 => {
            return Some(162);
        }
        156 => {
            l.v405 = 0_i64;
            // function_f31e85(v47, v405, 32 * *(int64_t *)(v404 + 24) + v405);
            return Some(if (0_i64 == -1_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(166);
        }
        158 => {
            return Some(161);
        }
        159 => {
            // *(int64_t *)(v6 + 272) = *v48;
            l.v406 = 0_i64;
            // *(int128_t *)(v6 + 256) = (int128_t)v406;
            return Some(168);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part4(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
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
            return Some(166);
        }
        166 => {
            // *(int64_t *)(v6 + 256) = 0;
            // *(int64_t *)(v6 + 264) = 8;
            // *(int64_t *)(v6 + 272) = 0;
            return Some(168);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v407 = (l.v6.wrapping_add(1296_i64));
            l.v408 = l.v407;
            // *v408 = 0x656d616e72756f74;
            // *(int64_t *)(v6 + 1304) = 0x72676f72702d746e;
            l.v409 = (l.v6.wrapping_add(1312_i64));
            // *v409 = -0x288d9e9dd28c8c9b;
            // function_1315470();
            l.v410 = 0_i64;
            // *v20 = 1;
            l.v411 = (l.v6.wrapping_add(120_i64));
            l.v412 = 0_i64;
            // *v20 = 0x2ec78cfdf398fe01;
            l.v413 = (l.v6.wrapping_sub(16_i64));
            // *v413 = -0x5fc05d23c42592ab;
            l.v414 = 0_i64;
            l.v415 = 0_i64;
            l.v416 = (l.v414 as i32);
            l.v417 = (l.v6.wrapping_add(356_i64));
            // *(int32_t *)v417 = v416;
            return Some(if ((l.v416 as i64) != 1_i64) { 169 } else { 175 });
        }
        169 => {
            // *v20 = 14;
            l.v426 = (0_i64 as u64);
            l.v427 = 0_i64;
            l.v428 = 0_i64;
            l.v429 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v426 as i64).wrapping_rem(_d) } }) as u64);
            l.v430 = (0_i64 as u64);
            l.v425 = ((l.v330 as i64) as i128);
            l.v420 = l.v427;
            l.v422 = (l.v430 as i64);
            l.v418 = -6899617037327635115_i64;
            l.v419 = (l.v429 as i64);
            return Some(if ((l.v430 as i64) > (l.v429 as i64)) { 170 } else { 172 });
        }
        170 => {
            l.v431 = 0_i64;
            l.v432 = 0_i64;
            l.v433 = (l.v432.wrapping_add(1864_i64));
            // function_cf304b(v433, v430);
            // *(int64_t *)(v432 + 1880) = *v409;
            // __asm_movups_97(*(int128_t *)v433, __asm_movups(*(int128_t *)v407));
            // *v20 = 48;
            l.v434 = 0_i64;
            l.v435 = (l.v6.wrapping_add(336_i64));
            // *v435 = v429;
            // *(int64_t *)v434 = 1;
            // *(int64_t *)(v434 + 8) = 1;
            // *(int64_t *)(v434 + 16) = 0;
            // *(int64_t *)(v434 + 24) = -1;
            // *v20 = 40;
            l.v423 = 0_i64;
            // *(int64_t *)v423 = 1;
            // *(int64_t *)(v423 + 8) = 1;
            // *(int64_t *)(v423 + 16) = 0;
            // *(int64_t *)(v423 + 24) = v434;
            // *(char *)(v423 + 32) = 0;
            l.v436 = 0_i64;
            // *(int64_t *)v436 = v423;
            l.v437 = (l.v432.wrapping_add(2104_i64));
            l.v438 = (l.v432.wrapping_add(2112_i64));
            // function_cea3ff(*v437, *v438);
            // *v437 = v436;
            l.v424 = 0_i64;
            // *v438 = (int64_t)&g334;
            l.v421 = l.v427;
            return Some(180);
        }
        171 => {
            return Some(174);
        }
        172 => {
            return Some(178);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(177);
        }
        175 => {
            l.v421 = l.v410;
            l.v423 = -6899617037327635115_i64;
            l.v424 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v410.wrapping_rem(_d) } });
            return Some(180);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            panic!("index out of bounds");
            l.v439 = ((l.v425 as i64) as i128);
            l.v440 = l.v420;
            l.v441 = l.v422;
            l.v442 = l.v419;
            l.v443 = l.v418;
            return Some(221);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v671 = l.v424;
            l.v672 = l.v421;
            l.v673 = 0_i64;
            // function_13147d0(v673, v672);
            l.v674 = (l.v673.wrapping_add(72_i64));
            l.v675 = 0_i64;
            l.v676 = (0_i64 as u64);
            l.v677 = 0_i64;
            l.v425 = ((l.v330 as i64) as i128);
            l.v420 = l.v672;
            l.v422 = (l.v676 as i64);
            l.v418 = l.v423;
            l.v419 = l.v671;
            return Some(if ((l.v676 as i64) > l.v671) { 181 } else { 218 });
        }
        181 => {
            l.v456 = (l.v6.wrapping_add(336_i64));
            // *v456 = v671;
            l.v678 = 0_i64;
            l.v679 = 0_i64;
            l.v680 = (l.v679.wrapping_add(2104_i64));
            l.v681 = 0_i64;
            l.v460 = (l.v6.wrapping_add(632_i64));
            // *v460 = v678;
            // *v680 = 0;
            l.v682 = 0_i64;
            l.v683 = l.v681;
            return Some(if (l.v681 == 0_i64) { 182 } else { 183 });
        }
        182 => {
            // *v20 = 1;
            l.v683 = 0_i64;
            l.v682 = 0_i64;
            return Some(183);
        }
        183 => {
            l.v684 = l.v683;
            l.v685 = l.v682;
            // function_130e130(v673, (int32_t)v672);
            l.v464 = (l.v6.wrapping_add(496_i64));
            // *v464 = v684;
            l.v686 = 0_i64;
            l.v687 = 0_i64;
            l.v453 = l.v674;
            l.v457 = ((l.v330 as i64) as i128);
            l.v449 = l.v686;
            l.v447 = l.v410;
            l.v458 = l.v672;
            l.v465 = l.v685;
            l.v451 = l.v684;
            l.v467 = l.v677;
            l.v445 = l.v687;
            l.v450 = l.v673;
            return Some(if (l.v686 != 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(223);
        }
        185 => {
            return Some(217);
        }
        186 => {
            l.v688 = 0_i64;
            l.v689 = l.v688;
            l.v690 = 0_i64;
            // *v689 = v690;
            l.v353 = l.v20;
            l.v356 = l.v67;
            l.v357 = ((l.v330 as i64) as i128);
            l.v355 = l.v410;
            l.v354 = l.v260;
            l.v358 = l.v673;
            return Some(if (l.v690 == 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(114);
        }
        188 => {
            return Some(216);
        }
        189 => {
            l.v668 = (l.v6.wrapping_add(696_i64));
            // *(int64_t *)v668 = v688;
            l.v488 = (l.v688.wrapping_add(16_i64));
            l.v691 = 0_i64;
            l.v692 = l.v410;
            // *v692 = g459 - 1;
            l.v670 = (l.v6.wrapping_add(480_i64));
            // *v670 = v685;
            l.v489 = l.v686;
            l.v486 = l.v410;
            l.v496 = l.v688;
            l.v499 = l.v687;
            return Some(if (0_i64 != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(238);
        }
        191 => {
            return Some(215);
        }
        192 => {
            l.v495 = l.v688;
            l.v497 = 0_i64;
            l.v498 = l.v687;
            l.v500 = l.v673;
            return Some(if (0_i64 != 0_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(252);
        }
        194 => {
            return Some(214);
        }
        195 => {
            // *(char *)(v688 + 32) = 1;
            l.v693 = 0_i64;
            l.v694 = l.v693;
            l.v695 = 0_i64;
            // *v694 = v695;
            l.v353 = l.v20;
            l.v356 = l.v67;
            l.v357 = ((l.v330 as i64) as i128);
            l.v355 = l.v410;
            l.v354 = l.v260;
            l.v358 = l.v673;
            return Some(if (l.v695 == 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(114);
        }
        197 => {
            return Some(213);
        }
        198 => {
            // *v692 = g459 - 1;
            // *v18 = v693;
            l.v696 = 0_i64;
            // function_d64aa6(v696);
            // *(int64_t *)v696 = 0;
            // *(int64_t *)(v696 + 8) = 8;
            // *(int64_t *)(v696 + 16) = 0;
            // *v692 = g459 + 1;
            // __writefsbyte(-1912, 1);
            l.v697 = 0_i64;
            // *(int64_t *)v697 = v687;
            // *(int64_t *)(v6 + (int64_t)&g508 + 8) = 48 * *v402 + v687;
            l.v698 = 0_i64;
            // function_d6592b(v698, v697);
            l.v699 = l.v686;
            l.v700 = l.v410;
            l.v701 = 0_i64;
            l.v702 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 199 } else { 211 });
        }
        199 => {
            // *v20 = 8;
            l.v703 = 0_i64;
            // __asm_rep_movsb_memcpy((char *)344, (char *)v28, 344);
            // *v29 = v703;
            // *v196 = 344;
            // *v263 = 344;
            // *v264 = 1;
            l.v704 = (l.v6.wrapping_add(704_i64));
            l.v705 = 0_i64;
            // *(int128_t *)v704 = (int128_t)v705;
            // *v20 = 1;
            // function_d6592b(v47, v704);
            l.v706 = l.v47;
            l.v707 = 0_i64;
            l.v699 = 0_i64;
            l.v700 = 344_i64;
            l.v701 = l.v707;
            l.v702 = 1_i64;
            return Some(if (0_i64 != 2_i64) { 200 } else { 210 });
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part5(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v708 = 1_i64;
            l.v709 = 0_i64;
            return Some(if (l.v708 != l.v707) { 201 } else { 202 });
        }
        201 => {
            l.v710 = 0_i64;
            return Some(203);
        }
        202 => {
            // *v20 = 1;
            // function_f2e760(v262, 1);
            l.v711 = 0_i64;
            // *v196 = v711;
            l.v710 = l.v711;
            return Some(203);
        }
        203 => {
            // v709 += 344;
            // __asm_rep_movsb_memcpy((char *)(v710 + v709), (char *)v47, 344);
            // v708++;
            // *v264 = v708;
            // function_d6592b(v47, v704);
            l.v712 = 0_i64;
            l.v699 = 0_i64;
            l.v700 = 344_i64;
            l.v701 = l.v712;
            l.v702 = l.v708;
            return Some(204);
        }
        204 => {
            return Some(if (0_i64 != 2_i64) { 205 } else { 209 });
        }
        205 => {
            return Some(if (l.v708 != l.v712) { 206 } else { 207 });
        }
        206 => {
            l.v710 = 0_i64;
            return Some(208);
        }
        207 => {
            // *v20 = 1;
            // function_f2e760(v262, 1);
            l.v711 = 0_i64;
            // *v196 = v711;
            l.v710 = l.v711;
            return Some(208);
        }
        208 => {
            // v709 += 344;
            // __asm_rep_movsb_memcpy((char *)(v710 + v709), (char *)v47, 344);
            // v708++;
            // *v264 = v708;
            // function_d6592b(v47, v704);
            l.v712 = 0_i64;
            l.v699 = 0_i64;
            l.v700 = 344_i64;
            l.v701 = l.v712;
            l.v702 = l.v708;
            return Some(204);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v713 = 0_i64;
            l.v714 = 0_i64;
            l.v715 = 0_i64;
            // *v20 = 40;
            l.v716 = 0_i64;
            // *(int64_t *)v716 = v701;
            // *(int64_t *)(v716 + 8) = *v196;
            // *(int64_t *)(v716 + 16) = v702;
            l.v717 = 0_i64;
            // *(int64_t *)(v716 + 24) = v717;
            // *(int64_t *)(v716 + 32) = v713;
            // function_ceab3e(v715, v716, &g328, v717);
            // *(char *)(v714 + (int64_t)&g18) = 1;
            l.v489 = l.v717;
            l.v486 = 0_i64;
            l.v496 = l.v701;
            l.v499 = l.v715;
            return Some(238);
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
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(220);
        }
        218 => {
            return Some(178);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            panic!("index out of bounds");
            l.v296 = ((l.v439 as i64) as i128);
            l.v295 = l.v440;
            l.v294 = l.v443;
            return Some(116);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v444 = l.v445;
            l.v446 = l.v447;
            l.v448 = l.v449;
            // function_13130d0(v450, v451, v446, v448);
            l.v452 = 0_i64;
            l.v454 = (0_i64 as u64);
            l.v455 = (0_i64 as u64);
            l.v439 = ((l.v457 as i64) as i128);
            l.v440 = l.v458;
            l.v441 = (l.v454 as i64);
            l.v442 = (l.v455 as i64);
            l.v443 = l.v444;
            return Some(if ((l.v454 as i64) > (l.v455 as i64)) { 224 } else { 236 });
        }
        224 => {
            l.v459 = 0_i64;
            l.v461 = 0_i64;
            l.v462 = 0_i64;
            l.v463 = 0_i64;
            // function_cea3ff(*v461, v463);
            // *v461 = *v464;
            // *v462 = v465;
            l.v466 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 225 } else { 226 });
        }
        225 => {
            // function_cf304b(v6 + (int64_t)&g493, v463);
            return Some(226);
        }
        226 => {
            // function_176ed0d(v6 + 256);
            // function_176ed0d(v6 + (int64_t)&g481);
            return Some(if (l.v467 != 0_i64) { 227 } else { 231 });
        }
        227 => {
            l.v468 = 0_i64;
            l.v469 = (l.v444.wrapping_add(24_i64));
            // v468++;
            l.v470 = 0_i64;
            // function_3f795d(*(int64_t *)(v469 - 24), v470, v446, v448);
            // function_cec77a(v469);
            // v469 += 48;
            return Some(228);
        }
        228 => {
            return Some(if (l.v467 != l.v468) { 229 } else { 230 });
        }
        229 => {
            // v468++;
            l.v470 = 0_i64;
            // function_3f795d(*(int64_t *)(v469 - 24), v470, v446, v448);
            // function_cec77a(v469);
            // v469 += 48;
            return Some(228);
        }
        230 => {
            return Some(231);
        }
        231 => {
            // *v20 = 48;
            // function_3f6ca1(*v392, v444, 8, 48);
            // function_f0059a(*(int64_t *)(v6 + 96), *(int64_t *)(v6 + 136));
            // function_f278dc(v466, *v67);
            // function_f278d1(*(int64_t *)(v6 + 488), v466);
            // function_3f795d(*(int64_t *)(v6 + 656), *(int64_t *)(v6 + 648), 8, 48);
            l.v471 = (l.v6.wrapping_add(704_i64));
            // *v20 = 47;
            l.v472 = 0_i64;
            l.v473 = l.v471;
            // function_13144b0(v473, v472, (char *)&g224, 47);
            l.v474 = 0_i64;
            l.v475 = (l.v6.wrapping_add(80_i64));
            // *v475 = *(int64_t *)(*(int64_t *)(v6 + 664) + 112);
            // function_13120b0(v473, v472);
            // *(char *)(v6 + 764) = 1;
            l.v476 = 0_i64;
            // function_130e130(v476, *(int32_t *)(v6 + 760));
            // *v20 = 46;
            l.v477 = l.v262;
            // function_13144b0(v477, v476, (char *)&g177, 46);
            // function_13120b0(v477, v476);
            // *(char *)(v6 + 420) = 1;
            l.v478 = 0_i64;
            // function_130e130(v478, *(int32_t *)(v6 + 416));
            // *v20 = 3;
            // function_13144b0((int128_t *)v47, v478, (char *)&g294, 3);
            // *v20 = 31;
            // function_1314c60(v25, v26, &g134, 31);
            // function_1310d10(v25, v47);
            // function_13130d0(v478, v47, (int64_t)&g134, 31);
            // function_cf3407(v29);
            return Some(if (0_i64 == -1_i64) { 232 } else { 233 });
        }
        232 => {
            // function_1314560(v476);
            l.v479 = 31_i64;
            l.v480 = 0_i64;
            l.v481 = l.v47;
            return Some(234);
        }
        233 => {
            // function_f02757(v47, v474);
            // *(int16_t *)(v6 + 1488) = 1;
            // *v25 = 0;
            // *v267 = 0;
            l.v482 = (0_i64 as i128);
            // __asm_movups_97(*(int128_t *)(v6 + 1352), v482);
            // *(int64_t *)(v6 + 1368) = 0x4004000000000000;
            // *v20 = 1;
            // *(int64_t *)(v6 + 1376) = 1;
            // __asm_movups_97(*(int128_t *)(v6 + 1384), __asm_xorps(v482, v482));
            // __asm_movups_97(*(int128_t *)(v6 + 1408), __asm_movaps_98(g26));
            // *(int64_t *)(v6 + 1424) = 0x4025000000000000;
            // *(int64_t *)(v6 + 1432) = 0;
            // *(int64_t *)(v6 + 1448) = 1;
            // __asm_movups_97(*(int128_t *)(v6 + 1456), __asm_movaps_98(g27));
            // __asm_movups_97(*(int128_t *)(v6 + 1472), __asm_movaps_98(g28));
            // *v20 = 14;
            l.v483 = 0_i64;
            // function_cf3e3d(v476, v483, &g178, 14, v47);
            // function_ce52ec(v26, v483);
            l.v479 = 14_i64;
            l.v480 = 0_i64;
            l.v481 = l.v483;
            return Some(234);
        }
        234 => {
            // function_13130d0(v476, v481, v480, v479);
            // function_cf3407((int64_t *)v471);
            l.v484 = 0_i64;
            // function_13130d0(*(int64_t *)(v484 + 32), v481, v480, v479);
            l._ret = 0_i64;
            return None;
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(221);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v485 = l.v486;
            l.v487 = 0_i64;
            l.v490 = 0_i64;
            l.v491 = (l.v490.wrapping_add(16_i64));
            l.v492 = (0_i64 as u64);
            return Some(if ((l.v492 as i64) >= 9223372036854775807_i64) { 239 } else { 241 });
        }
        239 => {
            // function_172700((char (**)[42])&g435);
            l.v495 = l.v496;
            l.v497 = 0_i64;
            l.v498 = l.v499;
            l.v500 = l.v490;
            return Some(252);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part6(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(251);
        }
        241 => {
            l.v501 = ((l.v492 as i64).wrapping_add(1_i64));
            // *v491 = v501;
            return Some(if (0_i64 == -1_i64) { 242 } else { 244 });
        }
        242 => {
            // *v491 = v492;
            l.v493 = (0_i64 as i128);
            return Some(255);
        }
        243 => {
            return Some(250);
        }
        244 => {
            // function_d64fb1(v47, *(int64_t *)(v490 + 32), *(int64_t *)(v490 + 40), v501);
            // *v491 = *v491 - 1;
            l.v502 = (0_i64 as i128);
            l.v493 = ((l.v502 as i64) as i128);
            return Some(if (0_i64 == -1_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(255);
        }
        246 => {
            return Some(249);
        }
        247 => {
            // *(int64_t *)(v6 + 560) = *v48;
            l.v503 = 0_i64;
            // *(int128_t *)(v6 + 544) = (int128_t)v503;
            l.v494 = ((l.v502 as i64) as i128);
            return Some(257);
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
            // function_1726d0((char (**)[42])&g401, v497);
            return Some(253);
        }
        253 => {
            l.v504 = 0_i64;
            panic!("index out of bounds");
            l.v425 = ((l.v330 as i64) as i128);
            l.v420 = l.v495;
            l.v422 = l.v504;
            l.v418 = l.v498;
            l.v419 = l.v500;
            return Some(178);
        }
        254 => {
            return Some(255);
        }
        255 => {
            // *(int64_t *)(v6 + 544) = 0;
            // *(int64_t *)(v6 + 552) = 8;
            // *(int64_t *)(v6 + 560) = 0;
            l.v494 = ((l.v493 as i64) as i128);
            return Some(257);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v505 = l.v485;
            // *v505 = *v505 - 1;
            l.v506 = 0_i64;
            l.v507 = 0_i64;
            // *v18 = 24 * v507 + v506;
            l.v508 = (0_i64 as i128);
            l.v509 = (l.v6.wrapping_add(216_i64));
            l.v510 = (0_i64 as i128);
            l.v511 = (l.v6.wrapping_add(112_i64));
            l.v512 = l.v511;
            // *v512 = 0;
            // *v20 = 10;
            l.v513 = 0_i64;
            l.v514 = l.v270;
            // *v514 = (int128_t)v513;
            l.v515 = (0_i64 as u64);
            l.v516 = ((l.v494 as i64) as i128);
            return Some(if (l.v506 != (l.v515 as i64)) { 258 } else { 270 });
        }
        258 => {
            l.v517 = (l.v6.wrapping_add(80_i64));
            l.v518 = (0_i64 != 0_i64);
            l.v519 = l.v506;
            l.v520 = 0_i64;
            l.v521 = 0_i64;
            // function_a33cc0(v520, v521, 10);
            // __asm_ucomisd(v510, __asm_movapd(*v514));
            return Some(if (l.v519 > (l.v515 as i64)) { 259 } else { 262 });
        }
        259 => {
            l.v522 = 0_i64;
            // __asm_ucomisd(__asm_movapd(*v517), v510);
            return Some(if (0_i64 != 0_i64) { 260 } else { 261 });
        }
        260 => {
            // *v512 = (int32_t)v522 & -256 | 1;
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            // v519 += 24;
            l.v523 = (0_i64 as i128);
            l.v524 = (0_i64 as u64);
            l.v518 = (0_i64 != 0_i64);
            l.v516 = ((l.v523 as i64) as i128);
            return Some(263);
        }
        263 => {
            return Some(if (l.v519 != (l.v524 as i64)) { 264 } else { 269 });
        }
        264 => {
            l.v520 = 0_i64;
            l.v521 = 0_i64;
            // function_a33cc0(v520, v521, 10);
            // __asm_ucomisd(v510, __asm_movapd(*v514));
            return Some(if (l.v519 > (l.v524 as i64)) { 265 } else { 268 });
        }
        265 => {
            l.v522 = 0_i64;
            // __asm_ucomisd(__asm_movapd(*v517), v510);
            return Some(if (0_i64 != 0_i64) { 266 } else { 267 });
        }
        266 => {
            // *v512 = (int32_t)v522 & -256 | 1;
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            // v519 += 24;
            l.v523 = (0_i64 as i128);
            l.v524 = (0_i64 as u64);
            l.v518 = (0_i64 != 0_i64);
            l.v516 = ((l.v523 as i64) as i128);
            return Some(263);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v525 = l.v511;
            return Some(if (0_i64 == 0_i64) { 271 } else { 272 });
        }
        271 => {
            // *v20 = -1;
            // __asm_movapd(v516);
            // function_d6478f(v6 + 1256, v506, v507);
            // *(int64_t *)(v6 + 1200) = -1;
            l.v530 = (l.v6.wrapping_add(80_i64));
            l.v527 = l.v530;
            l.v526 = l.v530;
            l.v529 = (0_i64 as i128);
            l.v528 = -1_i64;
            return Some(273);
        }
        272 => {
            // __asm_movaps_98(*v514);
            // function_d6478f(v6 + 1256, v506, v507);
            l.v531 = (l.v6.wrapping_add(1200_i64));
            l.v532 = (l.v6.wrapping_add(80_i64));
            l.v533 = l.v532;
            // __asm_movapd(*v533);
            // function_d6478f(v531, v506, v507);
            l.v534 = (0_i64 as i128);
            l.v527 = l.v533;
            l.v526 = l.v532;
            l.v529 = ((l.v534 as i64) as i128);
            l.v528 = 0_i64;
            return Some(273);
        }
        273 => {
            l.v535 = l.v528;
            l.v536 = l.v526;
            l.v60 = l.v527;
            l.v537 = (0_i64 as i128);
            l.v538 = 0_i64;
            l.v539 = (0_i64 as i128);
            l.v540 = (0_i64 as i128);
            l.v541 = (0_i64 as i128);
            l.v542 = 0_i64;
            l.v543 = (l.v6.wrapping_add(320_i64));
            // *(int128_t *)v543 = (int128_t)v542;
            l.v544 = 0_i64;
            l.v545 = (l.v6.wrapping_add(464_i64));
            // *v545 = (int128_t)v544;
            l.v546 = 0_i64;
            l.v547 = (l.v6.wrapping_add(592_i64));
            // *(int128_t *)v547 = (int128_t)v546;
            l.v548 = (0_i64 as i128);
            l.v549 = (0_i64 as i128);
            return Some(if (l.v535 == -1_i64) { 274 } else { 275 });
        }
        274 => {
            l.v551 = 0_i64;
            l.v552 = (0_i64 as i128);
            // *(int64_t *)(v6 + 344) = __asm_movsd(v552);
            l.v550 = (0_i64 as i128);
            return Some(276);
        }
        275 => {
            l.v553 = (0_i64 as i128);
            l.v554 = 0_i64;
            l.v555 = (0_i64 as i128);
            // *(int64_t *)(v6 + 344) = __asm_movsd(v555);
            l.v550 = (0_i64 as i128);
            return Some(276);
        }
        276 => {
            l.v556 = 0_i64;
            l.v557 = (l.v6.wrapping_add(576_i64));
            // *v557 = (int128_t)v556;
            // *v545 = (int128_t)__asm_movapd_95(__asm_divpd(__asm_movapd(*v545), v548));
            l.v235 = (l.v6.wrapping_add(520_i64));
            // *v235 = 0;
            l.v236 = (l.v6.wrapping_add(528_i64));
            // *v236 = 8;
            l.v250 = (l.v6.wrapping_add(536_i64));
            // *v250 = 0;
            l.v231 = (l.v6 | 6_i64);
            // *v231 = (char)(v535 != -1);
            l.v558 = (l.v6.wrapping_add(104_i64));
            l.v46 = l.v558;
            // *v46 = *(int64_t *)(v6 + (int64_t)&g489);
            l.v160 = (l.v6.wrapping_add(72_i64));
            // *v160 = *(int64_t *)(v6 + (int64_t)&g490);
            l.v208 = (l.v6.wrapping_add(184_i64));
            // *v208 = *(int64_t *)(v6 + (int64_t)&g485);
            l.v209 = (l.v6.wrapping_add(176_i64));
            // *v209 = *(int64_t *)(v6 + (int64_t)&g486);
            l.v51 = (l.v6.wrapping_add(264_i64));
            l.v172 = (l.v6.wrapping_add(624_i64));
            // *v172 = *v51;
            l.v53 = (l.v6.wrapping_add(272_i64));
            l.v173 = (l.v6.wrapping_add(616_i64));
            // *v173 = *v53;
            // *v20 = 8;
            l.v237 = (l.v6.wrapping_add(192_i64));
            // *v237 = 8;
            l.v559 = (l.v6.wrapping_add(116_i64));
            l.v174 = l.v559;
            // *v174 = 0;
            // *v55 = 0;
            // *v215 = v535;
            l.v206 = (l.v6.wrapping_add(232_i64));
            // *v206 = v535;
            l.v560 = 0_i64;
            l.v136 = (l.v6.wrapping_add(128_i64));
            // *v136 = v560;
            l.v37 = l.v543;
            l.v190 = ((l.v330 as i64) as i128);
            return Some(if (l.v506 != 0_i64) { 277 } else { 306 });
        }
        277 => {
            l.v201 = l.v547;
            l.v225 = (l.v6.wrapping_add(344_i64));
            l.v238 = (l.v6.wrapping_add(688_i64));
            l.v175 = l.v372;
            l.v183 = l.v535;
            l.v185 = 0_i64;
            l.v186 = l.v506;
            l.v188 = ((l.v330 as i64) as i128);
            l.v189 = ((l.v548 as i64) as i128);
            return Some(278);
        }
        278 => {
            return Some(if true { 279 } else { 305 });
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part7(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v191 = ((l.v188 as i64) as i128);
            l.v180 = l.v186;
            l.v192 = l.v185;
            l.v193 = l.v183;
            l.v194 = 0_i64;
            l.v195 = 0_i64;
            // *v20 = 10;
            // function_a33cc0(v194, v195, 10);
            // *v196 = __asm_movsd(v189);
            l.v197 = 0_i64;
            return Some(if (l.v193 == -1_i64) { 281 } else { 287 });
        }
        281 => {
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            return Some(if (l.v197 == 0_i64) { 282 } else { 284 });
        }
        282 => {
            // *v20 = -1;
            l.v171 = (0_i64 != 0_i64);
            l.v168 = ((l.v198 as i64) as i128);
            l.v170 = ((l.v199 as i64) as i128);
            l.v187 = ((l.v191 as i64) as i128);
            l.v184 = l.v192;
            l.v182 = -1_i64;
            return Some(23);
        }
        283 => {
            return Some(286);
        }
        284 => {
            l.v200 = (0_i64 as i128);
            l.v202 = ((l.v198 as i64) as i128);
            l.v203 = ((l.v199 as i64) as i128);
            l.v204 = ((l.v200 as i64) as i128);
            l.v205 = 0_i64;
            return Some(30);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(304);
        }
        287 => {
            l.v207 = 0_i64;
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i128);
            return Some(if (l.v197 == 0_i64) { 288 } else { 297 });
        }
        288 => {
            l.v212 = (0_i64 as i128);
            l.v213 = (0_i64 as i128);
            l.v171 = (0_i64 != 0_i64);
            l.v168 = ((l.v210 as i64) as i128);
            l.v170 = ((l.v212 as i64) as i128);
            l.v187 = ((l.v191 as i64) as i128);
            l.v184 = l.v192;
            l.v182 = l.v193;
            return Some(if (l.v207 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(23);
        }
        290 => {
            return Some(296);
        }
        291 => {
            l.v214 = 0_i64;
            return Some(if (l.v214 == -1_i64) { 292 } else { 293 });
        }
        292 => {
            l.v216 = 0_i64;
            l.v217 = (0_i64 as i128);
            // *v20 = -1;
            l.v218 = ((l.v210 as i64) as i128);
            l.v219 = ((l.v212 as i64) as i128);
            l.v220 = ((l.v217 as i64) as i128);
            l.v221 = ((l.v191 as i64) as i128);
            l.v222 = 0_i64;
            l.v223 = -1_i64;
            return Some(294);
        }
        293 => {
            l.v224 = (0_i64 as i128);
            l.v218 = ((l.v210 as i64) as i128);
            l.v219 = ((l.v212 as i64) as i128);
            l.v220 = (0_i64 as i128);
            l.v221 = ((l.v224 as i64) as i128);
            l.v222 = 1_i64;
            l.v223 = l.v214;
            return Some(294);
        }
        294 => {
            return Some(32);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(303);
        }
        297 => {
            l.v226 = 0_i64;
            l.v227 = (0_i64 as i128);
            l.v228 = (0_i64 as i128);
            l.v229 = (0_i64 as i128);
            l.v202 = ((l.v210 as i64) as i128);
            l.v203 = ((l.v228 as i64) as i128);
            l.v204 = ((l.v227 as i64) as i128);
            l.v205 = l.v226;
            return Some(if (0_i64 == 0_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(30);
        }
        299 => {
            return Some(302);
        }
        300 => {
            l.v230 = (0_i64 as i128);
            l.v218 = ((l.v210 as i64) as i128);
            l.v219 = ((l.v228 as i64) as i128);
            l.v220 = ((l.v227 as i64) as i128);
            l.v221 = (0_i64 as i128);
            l.v222 = 1_i64;
            l.v223 = l.v226;
            return Some(32);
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
            return Some(278);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            // *v20 = 40;
            l.v561 = 0_i64;
            l.v562 = 0_i64;
            // function_13144b0(v562, v561, (char *)&g263, 40);
            // function_13120b0(v562, v561);
            // *(char *)(v6 + (int64_t)&g509 + 60) = 1;
            l.v563 = 0_i64;
            // *v209 = v563;
            // function_130e130(v563, *(int32_t *)(v6 + (int64_t)&g509 + 56));
            // *v20 = 32;
            l.v21 = l.v47;
            // function_13144b0(v21, v563, ".frvr-tournament-end-screen__bar.lean-end-screen__reward-premium.shareable-end-screen__popupable.frvr-bp-rew...
            l.v564 = (0_i64 as i128);
            l.v565 = (0_i64 as i128);
            l.v566 = (0_i64 as i128);
            l.v567 = (0_i64 as i128);
            l.v568 = (0_i64 as i128);
            // function_a53c60(v262, __asm_orpd(__asm_andnpd(v567, v566), v568));
            // *v20 = 6;
            // function_cf7162(v28, v47, &g296, 6, v262);
            l.v569 = (0_i64 as i128);
            l.v570 = (0_i64 as i128);
            l.v571 = (0_i64 as i128);
            l.v572 = (0_i64 as i128);
            // function_a53c60(v262, __asm_orpd(__asm_andnpd(v571, v570), v572));
            // function_cf7162(v47, v28, &g297, 6, v262);
            l.v573 = (0_i64 as i128);
            l.v574 = (0_i64 as i128);
            l.v575 = (0_i64 as i128);
            l.v576 = (0_i64 as i128);
            // function_a53c60(v262, __asm_orpd(__asm_andnpd(v575, v574), v576));
            // function_cf7162(v28, v47, &g225, 6, v262);
            // *v20 = 1;
            // function_d4a3c8(v47, v28, &g38, 8, 1);
            // *v20 = 10;
            // function_d4a3c8(v262, v47, &g298, 10, 0);
            l.v162 = l.v262;
            // function_13120b0(v162, v47);
            l.v163 = (l.v6.wrapping_add(420_i64));
            // *v163 = 1;
            l.v165 = (l.v6.wrapping_add(416_i64));
            l.v164 = (l.v6.wrapping_add(392_i64));
            l.v577 = 0_i64;
            // *v18 = v577;
            // function_130e130(v577, *v165);
            // *v20 = 38;
            // function_13144b0(v21, v577, (char *)&g179, 38);
            // unsigned char v578 = *v525;
            l.v161 = l.v270;
            // *v161 = (int32_t)v578;
            l.v579 = (l.v6.wrapping_add(1664_i64));
            // *v20 = 37;
            // function_d64ea5(v579, v578, &g180, 37);
            l.v580 = (l.v6.wrapping_add(1672_i64));
            l.v581 = 0_i64;
            l.v582 = (l.v6.wrapping_add(1680_i64));
            // function_1314cd0(v25, v26, (int64_t *)v581, *v582);
            l.v583 = (l.v6.wrapping_add(704_i64));
            // function_d64ef5(__asm_movsd_92(*v509));
            l.v584 = (l.v6.wrapping_add(712_i64));
            l.v585 = 0_i64;
            l.v586 = (l.v6.wrapping_add(720_i64));
            l.v587 = 0_i64;
            // function_1314cd0(v26, v25, (int64_t *)v585, v587);
            // function_1310d10(v26, v28);
            l.v588 = l.v583;
            // function_3f795d(*v588, v585, v585, v587);
            l.v589 = l.v579;
            // function_3f795d(*v589, v581, v585, v587);
            // *v20 = 44;
            // function_13144b0(v21, *v18, (char *)&g181, 44);
            // *v20 = 43;
            // function_d64ea5(v579, (char)*v161, &g182, 43);
            l.v590 = 0_i64;
            // function_1314cd0(v25, v26, (int64_t *)v590, *v582);
            l.v591 = (0_i64 as i128);
            // *v20 = 43;
            // function_d64ef5(v591);
            l.v592 = 0_i64;
            l.v593 = 0_i64;
            // function_1314cd0(v26, v25, (int64_t *)v592, v593);
            // function_1310d10(v26, v28);
            // function_3f795d(*v588, v592, v592, v593);
            // function_3f795d(*v589, v590, v592, v593);
            // function_13130d0(*v18, v590, v592, v593);
            // function_cf3407(v29);
            // *v20 = 45;
            l.v594 = 0_i64;
            l.v595 = l.v579;
            // function_13144b0(v595, v594, (char *)&g226, 45);
            // function_13120b0(v595, v594);
            // *(char *)(v6 + 1724) = 1;
            l.v596 = 0_i64;
            // function_130e130(v596, *(int32_t *)(v6 + 1720));
            // *v20 = 49;
            // *v208 = v596;
            // function_13144b0(v162, v596, (char *)&g189, 49);
            l.v597 = 0_i64;
            l.v598 = 0_i64;
            // function_13120b0(v162, v596);
            // *v163 = 1;
            l.v599 = 0_i64;
            // function_130e130(v599, *v165);
            // *v55 = v598;
            l.v600 = 0_i64;
            // *v37 = v600 + v597;
            // *v18 = v597;
            l.v601 = 49_i64;
            l.v602 = 0_i64;
            l.v603 = l.v597;
            return Some(if (l.v600 != 0_i64) { 308 } else { 312 });
        }
        308 => {
            l.v604 = (l.v6.wrapping_add(144_i64));
            l.v605 = (l.v6.wrapping_add(288_i64));
            l.v606 = l.v600;
            l.v607 = (l.v597.wrapping_add(32_i64));
            // function_d64f4b(v47, v597);
            // *(int64_t *)(v6 + 160) = *v48;
            // *(int128_t *)v604 = (int128_t)__asm_movaps(__asm_movups(*v21));
            // *(int64_t *)(v6 + 304) = *(int64_t *)(v6 + 824);
            l.v608 = 0_i64;
            // *(int128_t *)v605 = (int128_t)v608;
            // *v20 = 42;
            // function_13144b0(v21, v599, (char *)&g135, 42);
            // *v20 = 15;
            // function_cf6e4e(v28, v47, &g136, 15, v604);
            // *v20 = 16;
            // function_cf6e4e(v47, v28, &g31, 16, v605);
            // *v20 = 41;
            // function_d64ea5(v583, (char)*v161, &g137, 41);
            l.v609 = 0_i64;
            l.v610 = 0_i64;
            // function_1314cd0(v25, v26, (int64_t *)v609, v610);
            // function_1310d10(v25, v47);
            // function_3f795d(*v588, v609, v609, v610);
            // function_3f795d(*(int64_t *)v605, *(int64_t *)(v6 + 296), v609, v610);
            // function_3f795d(*(int64_t *)v604, *(int64_t *)(v6 + 152), v609, v610);
            // v606 -= 32;
            l.v601 = l.v610;
            l.v602 = l.v609;
            l.v603 = l.v607;
            return Some(309);
        }
        309 => {
            return Some(if (l.v606 != 0_i64) { 310 } else { 311 });
        }
        310 => {
            l.v611 = l.v607;
            l.v607 = (l.v611.wrapping_add(32_i64));
            // function_d64f4b(v47, v611);
            // *(int64_t *)(v6 + 160) = *v48;
            // *(int128_t *)v604 = (int128_t)__asm_movaps(__asm_movups(*v21));
            // *(int64_t *)(v6 + 304) = *(int64_t *)(v6 + 824);
            l.v608 = 0_i64;
            // *(int128_t *)v605 = (int128_t)v608;
            // *v20 = 42;
            // function_13144b0(v21, v599, (char *)&g135, 42);
            // *v20 = 15;
            // function_cf6e4e(v28, v47, &g136, 15, v604);
            // *v20 = 16;
            // function_cf6e4e(v47, v28, &g31, 16, v605);
            // *v20 = 41;
            // function_d64ea5(v583, (char)*v161, &g137, 41);
            l.v609 = 0_i64;
            l.v610 = 0_i64;
            // function_1314cd0(v25, v26, (int64_t *)v609, v610);
            // function_1310d10(v25, v47);
            // function_3f795d(*v588, v609, v609, v610);
            // function_3f795d(*(int64_t *)v605, *(int64_t *)(v6 + 296), v609, v610);
            // function_3f795d(*(int64_t *)v604, *(int64_t *)(v6 + 152), v609, v610);
            // v606 -= 32;
            l.v601 = l.v610;
            l.v602 = l.v609;
            l.v603 = l.v607;
            return Some(309);
        }
        311 => {
            return Some(312);
        }
        312 => {
            // function_13130d0(v599, v603, v602, v601);
            // function_cf3407(v29);
            // *v20 = 54;
            l.v612 = 0_i64;
            l.v613 = l.v583;
            // function_13144b0(v613, v612, (char *)&g190, 54);
            // function_13120b0(v613, v612);
            l.v614 = (l.v6.wrapping_add(764_i64));
            // *v614 = 1;
            l.v615 = (l.v6.wrapping_add(760_i64));
            l.v616 = (0_i64 as u32);
            l.v617 = (l.v6.wrapping_add(736_i64));
            l.v618 = 0_i64;
            // *v237 = v618;
            // function_130e130(v618, v616);
            l.v619 = 0_i64;
            l.v620 = 54_i64;
            l.v621 = 0_i64;
            l.v622 = (l.v616 as i64);
            return Some(if (l.v619 != 0_i64) { 313 } else { 317 });
        }
        313 => {
            l.v623 = (l.v6.wrapping_add(432_i64));
            l.v624 = (l.v6.wrapping_add(144_i64));
            l.v625 = (l.v6.wrapping_add(288_i64));
            l.v626 = 0_i64;
            // *v46 = v626 + 32;
            // *v55 = v619;
            // function_d64f4b(v47, v626);
            // *(int64_t *)(v6 + 448) = *v48;
            // *(int128_t *)v623 = (int128_t)__asm_movaps(__asm_movups(*v21));
            // *(int64_t *)(v6 + 160) = *(int64_t *)(v6 + 824);
            l.v627 = 0_i64;
            // *(int128_t *)v624 = (int128_t)v627;
            // *v20 = 47;
            // function_13144b0(v21, *v237, (char *)&g142, 47);
            // *v20 = 15;
            // function_cf6e4e(v28, v47, &g136, 15, v623);
            // *v20 = 16;
            // function_cf6e4e(v47, v28, &g31, 16, v624);
            // *v20 = 46;
            // function_d64ea5(v625, (char)*v161, &g143, 46);
            l.v628 = 0_i64;
            // function_1314cd0(v29, v26, (int64_t *)v628, *(int64_t *)(v6 + 304));
            // *v160 = __asm_movsd(__asm_movsd_92(*(int64_t *)(v626 + 16)));
            // function_13120b0(v162, v47);
            // *v163 = 1;
            l.v629 = 0_i64;
            // function_130e130(v629, *v165);
            // *v20 = 4;
            // function_13144b0(v21, v629, (char *)&g42, 4);
            // function_a53c60(v28, __asm_movsd_92(*v160));
            // function_cf5b55(v26, v27);
            // *v20 = 3;
            // function_13144b0(v21, v629, (char *)&g294, 3);
            // function_1314c60(v25, v26, &g30, 16);
            // function_1310d10(v25, v47);
            // function_13130d0(v629, v47, (int64_t)&g30, 16);
            // function_cf3407(v29);
            // function_3f795d(*(int64_t *)v625, v628, (int64_t)&g30, 16);
            l.v630 = 0_i64;
            // function_3f795d(*(int64_t *)v624, v630, (int64_t)&g30, 16);
            l.v631 = 0_i64;
            // function_3f795d(*(int64_t *)v623, v631, (int64_t)&g30, 16);
            l.v632 = 0_i64;
            l.v620 = 16_i64;
            l.v621 = 0_i64;
            l.v622 = l.v631;
            return Some(314);
        }
        314 => {
            return Some(if (l.v632 != 0_i64) { 315 } else { 316 });
        }
        315 => {
            l.v626 = 0_i64;
            // *v46 = v626 + 32;
            // *v55 = v632;
            // function_d64f4b(v47, v626);
            // *(int64_t *)(v6 + 448) = *v48;
            // *(int128_t *)v623 = (int128_t)__asm_movaps(__asm_movups(*v21));
            // *(int64_t *)(v6 + 160) = *(int64_t *)(v6 + 824);
            l.v627 = 0_i64;
            // *(int128_t *)v624 = (int128_t)v627;
            // *v20 = 47;
            // function_13144b0(v21, *v237, (char *)&g142, 47);
            // *v20 = 15;
            // function_cf6e4e(v28, v47, &g136, 15, v623);
            // *v20 = 16;
            // function_cf6e4e(v47, v28, &g31, 16, v624);
            // *v20 = 46;
            // function_d64ea5(v625, (char)*v161, &g143, 46);
            l.v628 = 0_i64;
            // function_1314cd0(v29, v26, (int64_t *)v628, *(int64_t *)(v6 + 304));
            // *v160 = __asm_movsd(__asm_movsd_92(*(int64_t *)(v626 + 16)));
            // function_13120b0(v162, v47);
            // *v163 = 1;
            l.v629 = 0_i64;
            // function_130e130(v629, *v165);
            // *v20 = 4;
            // function_13144b0(v21, v629, (char *)&g42, 4);
            // function_a53c60(v28, __asm_movsd_92(*v160));
            // function_cf5b55(v26, v27);
            // *v20 = 3;
            // function_13144b0(v21, v629, (char *)&g294, 3);
            // function_1314c60(v25, v26, &g30, 16);
            // function_1310d10(v25, v47);
            // function_13130d0(v629, v47, (int64_t)&g30, 16);
            // function_cf3407(v29);
            // function_3f795d(*(int64_t *)v625, v628, (int64_t)&g30, 16);
            l.v630 = 0_i64;
            // function_3f795d(*(int64_t *)v624, v630, (int64_t)&g30, 16);
            l.v631 = 0_i64;
            // function_3f795d(*(int64_t *)v623, v631, (int64_t)&g30, 16);
            l.v632 = 0_i64;
            l.v620 = 16_i64;
            l.v621 = 0_i64;
            l.v622 = l.v631;
            return Some(314);
        }
        316 => {
            return Some(317);
        }
        317 => {
            // function_13130d0(*v237, v622, v621, v620);
            // function_cf3407(v588);
            // *v20 = 52;
            l.v633 = 0_i64;
            // function_13144b0(v613, v633, (char *)&g191, 52);
            // function_13120b0(v613, v633);
            // *v614 = 1;
            l.v634 = (0_i64 as u32);
            l.v635 = 0_i64;
            // *v160 = v635;
            // function_130e130(v635, v634);
            l.v636 = (0_i64 as u64);
            l.v637 = (0_i64 as u64);
            l.v43 = 52_i64;
            l.v44 = 0_i64;
            l.v45 = (l.v634 as i64);
            return Some(if ((l.v636 as i64) != (l.v637 as i64)) { 318 } else { 384 });
        }
        318 => {
            l.v36 = (l.v6.wrapping_add(1168_i64));
            l.v34 = (l.v6.wrapping_add(432_i64));
            l.v23 = (l.v6.wrapping_add(144_i64));
            l.v32 = l.v23;
            l.v33 = (l.v6.wrapping_add(152_i64));
            l.v30 = (l.v6.wrapping_add(288_i64));
            l.v24 = (l.v6.wrapping_add(1240_i64));
            l.v39 = (0_i64 != 0_i64);
            l.v40 = (l.v636 as i64);
            l.v42 = 0_i64;
            return Some(319);
        }
        319 => {
            return Some(if true { 320 } else { 383 });
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part8(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            // *v46 = v42;
            // function_d64f4b(v47, v40);
            // *(int64_t *)(v6 + 1184) = *v48;
            // *(int128_t *)v36 = (int128_t)__asm_movaps(__asm_movups(*v21));
            // *(int64_t *)(v6 + 448) = *(int64_t *)(v6 + 824);
            l.v49 = 0_i64;
            // *(int128_t *)v34 = (int128_t)v49;
            l.v50 = 0_i64;
            l.v52 = 0_i64;
            // *v18 = v40;
            l.v54 = (0_i64 as i128);
            // *v55 = __asm_movsd(v54);
            // function_a53c60(v47, v54);
            l.v56 = 0_i64;
            l.v58 = 0_i64;
            // function_3f795d(*v26, v56, v50, v52);
            l.v59 = (0_i64 as i128);
            l.v61 = (0_i64 as i128);
            // __asm_ucomisd(v59, v61);
            l.v62 = 0_i64;
            l.v63 = 0_i64;
            // *v20 = 53;
            l.v64 = 0_i64;
            // function_a53c60(v47, __asm_movapd(v61));
            l.v65 = 0_i64;
            l.v66 = 0_i64;
            l.v68 = l.v52;
            l.v69 = l.v50;
            return Some(if (l.v66 != 0_i64) { 322 } else { 373 });
        }
        322 => {
            return Some(if (l.v66 != 1_i64) { 323 } else { 361 });
        }
        323 => {
            l.v74 = 0_i64;
            l.v76 = 0_i64;
            // *v55 = v77;
            l.v78 = 0_i64;
            l.v79 = (0_i64 as i128);
            l.v80 = (0_i64 as i128);
            l.v81 = l.v65;
            l.v82 = l.v78;
            l.v83 = l.v66;
            l.v84 = 0_i64;
            l.v85 = l.v84;
            l.v86 = l.v83;
            l.v87 = l.v82;
            l.v88 = l.v81;
            l.v89 = ((l.v80 as i64) as i128);
            l.v91 = 0_i64;
            l.v92 = 0_i64;
            l.v94 = 0_i64;
            l.v95 = (0_i64 as i128);
            l.v96 = (0_i64 as i128);
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i32);
            l.v99 = ((l.v89 as i64) as i128);
            l.v100 = ((l.v96 as i64) as i128);
            l.v101 = l.v85;
            l.v102 = l.v88;
            l.v103 = l.v86;
            return Some(if ((l.v98 as i64) != 0_i64) { 324 } else { 340 });
        }
        324 => {
            l.v104 = l.v86;
            l.v108 = l.v85;
            l.v106 = (l.v98 as i64);
            l.v134 = ((l.v96 as i64) as i128);
            l.v132 = ((l.v89 as i64) as i128);
            l.v133 = ((l.v132 as i64) as i128);
            l.v135 = ((l.v134 as i64) as i128);
            l.v107 = l.v106;
            l.v109 = l.v108;
            l.v105 = (l.v104 as u64);
            l.v112 = 0_i64;
            l.v113 = 0_i64;
            // *v110 = (int128_t)v113;
            // *v136 = v109;
            l.v114 = 0_i64;
            // *v111 = (int128_t)v114;
            l.v115 = (l.v107 as i32);
            l.v116 = (0_i64 as u32);
            l.v117 = 0_i64;
            l.v118 = 0_i64;
            l.v119 = 0_i64;
            return Some(if (l.v119 >= (l.v105 as i64)) { 325 } else { 327 });
        }
        325 => {
            return Some(253);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            l.v72 = ((l.v133 as i64) as i128);
            l.v71 = l.v122;
            l.v70 = l.v119;
            return Some(if (l.v124 != 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(363);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v125 = 0_i64;
            l.v126 = 0_i64;
            l.v127 = (0_i64 as i128);
            l.v128 = (0_i64 as i128);
            l.v129 = 0_i64;
            l.v130 = (0_i64 as i128);
            l.v131 = (0_i64 as i128);
            l.v104 = l.v126;
            l.v108 = l.v129;
            l.v106 = l.v125;
            l.v134 = ((l.v131 as i64) as i128);
            l.v132 = ((l.v128 as i64) as i128);
            l.v99 = ((l.v128 as i64) as i128);
            l.v100 = ((l.v131 as i64) as i128);
            l.v101 = l.v129;
            l.v102 = l.v122;
            l.v103 = l.v126;
            return Some(331);
        }
        331 => {
            return Some(if (l.v125 != 0_i64) { 332 } else { 339 });
        }
        332 => {
            l.v133 = ((l.v132 as i64) as i128);
            l.v135 = ((l.v134 as i64) as i128);
            l.v107 = l.v106;
            l.v109 = l.v108;
            l.v105 = (l.v104 as u64);
            l.v112 = 0_i64;
            l.v113 = 0_i64;
            // *v110 = (int128_t)v113;
            // *v136 = v109;
            l.v114 = 0_i64;
            // *v111 = (int128_t)v114;
            l.v115 = (l.v107 as i32);
            l.v116 = (0_i64 as u32);
            l.v117 = 0_i64;
            l.v118 = 0_i64;
            l.v119 = 0_i64;
            return Some(if (l.v119 >= (l.v105 as i64)) { 333 } else { 335 });
        }
        333 => {
            return Some(253);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            l.v72 = ((l.v133 as i64) as i128);
            l.v71 = l.v122;
            l.v70 = l.v119;
            return Some(if (l.v124 != 0_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(363);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v125 = 0_i64;
            l.v126 = 0_i64;
            l.v127 = (0_i64 as i128);
            l.v128 = (0_i64 as i128);
            l.v129 = 0_i64;
            l.v130 = (0_i64 as i128);
            l.v131 = (0_i64 as i128);
            l.v104 = l.v126;
            l.v108 = l.v129;
            l.v106 = l.v125;
            l.v134 = ((l.v131 as i64) as i128);
            l.v132 = ((l.v128 as i64) as i128);
            l.v99 = ((l.v128 as i64) as i128);
            l.v100 = ((l.v131 as i64) as i128);
            l.v101 = l.v129;
            l.v102 = l.v122;
            l.v103 = l.v126;
            return Some(331);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v138 = l.v102;
            l.v139 = l.v101;
            l.v140 = ((l.v100 as i64) as i128);
            l.v141 = (0_i64 as i128);
            l.v68 = l.v139;
            l.v69 = l.v138;
            return Some(341);
        }
        341 => {
            return Some(if (0_i64 == 0_i64) { 342 } else { 360 });
        }
        342 => {
            l.v142 = l.v103;
            l.v143 = ((l.v99 as i64) as i128);
            l.v144 = (l.v139.wrapping_add(16_i64));
            l.v80 = ((l.v143 as i64) as i128);
            l.v81 = l.v138;
            l.v82 = (l.v144.wrapping_add(l.v92));
            l.v83 = l.v142;
            l.v84 = l.v144;
            l.v85 = l.v84;
            l.v86 = l.v83;
            l.v87 = l.v82;
            l.v88 = l.v81;
            l.v89 = ((l.v80 as i64) as i128);
            l.v91 = 0_i64;
            l.v92 = 0_i64;
            l.v94 = 0_i64;
            l.v95 = (0_i64 as i128);
            l.v96 = (0_i64 as i128);
            l.v97 = (0_i64 as i128);
            l.v98 = (0_i64 as i32);
            l.v99 = ((l.v89 as i64) as i128);
            l.v100 = ((l.v96 as i64) as i128);
            l.v101 = l.v85;
            l.v102 = l.v88;
            l.v103 = l.v86;
            return Some(if ((l.v98 as i64) != 0_i64) { 343 } else { 359 });
        }
        343 => {
            l.v104 = l.v86;
            l.v108 = l.v85;
            l.v106 = (l.v98 as i64);
            l.v134 = ((l.v96 as i64) as i128);
            l.v132 = ((l.v89 as i64) as i128);
            l.v133 = ((l.v132 as i64) as i128);
            l.v135 = ((l.v134 as i64) as i128);
            l.v107 = l.v106;
            l.v109 = l.v108;
            l.v105 = (l.v104 as u64);
            l.v112 = 0_i64;
            l.v113 = 0_i64;
            // *v110 = (int128_t)v113;
            // *v136 = v109;
            l.v114 = 0_i64;
            // *v111 = (int128_t)v114;
            l.v115 = (l.v107 as i32);
            l.v116 = (0_i64 as u32);
            l.v117 = 0_i64;
            l.v118 = 0_i64;
            l.v119 = 0_i64;
            return Some(if (l.v119 >= (l.v105 as i64)) { 344 } else { 346 });
        }
        344 => {
            return Some(253);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            l.v72 = ((l.v133 as i64) as i128);
            l.v71 = l.v122;
            l.v70 = l.v119;
            return Some(if (l.v124 != 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(363);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v125 = 0_i64;
            l.v126 = 0_i64;
            l.v127 = (0_i64 as i128);
            l.v128 = (0_i64 as i128);
            l.v129 = 0_i64;
            l.v130 = (0_i64 as i128);
            l.v131 = (0_i64 as i128);
            l.v104 = l.v126;
            l.v108 = l.v129;
            l.v106 = l.v125;
            l.v134 = ((l.v131 as i64) as i128);
            l.v132 = ((l.v128 as i64) as i128);
            l.v99 = ((l.v128 as i64) as i128);
            l.v100 = ((l.v131 as i64) as i128);
            l.v101 = l.v129;
            l.v102 = l.v122;
            l.v103 = l.v126;
            return Some(350);
        }
        350 => {
            return Some(if (l.v125 != 0_i64) { 351 } else { 358 });
        }
        351 => {
            l.v133 = ((l.v132 as i64) as i128);
            l.v135 = ((l.v134 as i64) as i128);
            l.v107 = l.v106;
            l.v109 = l.v108;
            l.v105 = (l.v104 as u64);
            l.v112 = 0_i64;
            l.v113 = 0_i64;
            // *v110 = (int128_t)v113;
            // *v136 = v109;
            l.v114 = 0_i64;
            // *v111 = (int128_t)v114;
            l.v115 = (l.v107 as i32);
            l.v116 = (0_i64 as u32);
            l.v117 = 0_i64;
            l.v118 = 0_i64;
            l.v119 = 0_i64;
            return Some(if (l.v119 >= (l.v105 as i64)) { 352 } else { 354 });
        }
        352 => {
            return Some(253);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            l.v72 = ((l.v133 as i64) as i128);
            l.v71 = l.v122;
            l.v70 = l.v119;
            return Some(if (l.v124 != 0_i64) { 355 } else { 357 });
        }
        355 => {
            return Some(363);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v125 = 0_i64;
            l.v126 = 0_i64;
            l.v127 = (0_i64 as i128);
            l.v128 = (0_i64 as i128);
            l.v129 = 0_i64;
            l.v130 = (0_i64 as i128);
            l.v131 = (0_i64 as i128);
            l.v104 = l.v126;
            l.v108 = l.v129;
            l.v106 = l.v125;
            l.v134 = ((l.v131 as i64) as i128);
            l.v132 = ((l.v128 as i64) as i128);
            l.v99 = ((l.v128 as i64) as i128);
            l.v100 = ((l.v131 as i64) as i128);
            l.v101 = l.v129;
            l.v102 = l.v122;
            l.v103 = l.v126;
            return Some(350);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v138 = l.v102;
            l.v139 = l.v101;
            l.v140 = ((l.v100 as i64) as i128);
            l.v141 = (0_i64 as i128);
            l.v68 = l.v139;
            l.v69 = l.v138;
            return Some(341);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0xd61cf3 | source=crates/kr-screens/src/social/tournaments.rs:95 | blocks=360..396
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d61cf3_part9(l: &mut LocalsD61CF3, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(372);
        }
        361 => {
            l.v145 = 0_i64;
            l.v146 = 0_i64;
            l.v147 = 0_i64;
            l.v148 = 0_i64;
            l.v68 = l.v147;
            l.v69 = l.v146;
            return Some(if (l.v148 != 0_i64) { 362 } else { 371 });
        }
        362 => {
            return Some(363);
        }
        363 => {
            l.v149 = l.v70;
            l.v150 = (0_i64 as u64);
            return Some(if (l.v149 >= (l.v150 as i64)) { 364 } else { 366 });
        }
        364 => {
            return Some(253);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v151 = l.v71;
            l.v152 = 0_i64;
            l.v153 = 0_i64;
            l.v154 = 0_i64;
            l.v68 = l.v152;
            l.v69 = l.v151;
            return Some(if (l.v154 != 0_i64) { 367 } else { 370 });
        }
        367 => {
            l.v155 = 0_i64;
            l.v156 = (0_i64 as i32);
            l.v68 = l.v152;
            l.v69 = l.v151;
            return Some(if ((l.v156 as i64) == 3_i64) { 368 } else { 369 });
        }
        368 => {
            l.v157 = ((l.v72 as i64) as i128);
            l.v158 = 0_i64;
            l.v159 = (0_i64 as i128);
            // __asm_ucomisd(v159, __asm_pxor(v157, v157));
            l.v68 = l.v152;
            l.v69 = l.v151;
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
            return Some(373);
        }
        373 => {
            // *v32 = 0;
            // *v33 = 1;
            // *(int64_t *)(v6 + 160) = 0;
            // function_3f795d(*v26, v65, v69, v68);
            // *v20 = 45;
            // function_13144b0(v21, *v160, (char *)&g140, 45);
            // *v20 = 15;
            // function_cf6e4e(v28, v47, &g136, 15, v36);
            // *v20 = 16;
            // function_cf6e4e(v47, v28, &g31, 16, v34);
            // *v20 = 44;
            // function_d64ea5(v30, (char)*v161, &g141, 44);
            l.v31 = 0_i64;
            // function_1314cd0(v25, v26, (int64_t *)v31, *(int64_t *)(v6 + 304));
            // function_1314cd0(v29, v25, (int64_t *)v63, v64);
            // function_13120b0(v162, v28);
            // *v163 = 1;
            l.v22 = 0_i64;
            // function_130e130(v22, *v165);
            l.v41 = (0_i64 as u64);
            return Some(if ((l.v41 as i64) >= 0_i64) { 374 } else { 376 });
        }
        374 => {
            // function_1314560(v22);
            return Some(18);
        }
        375 => {
            return Some(382);
        }
        376 => {
            l.v166 = 0_i64;
            return Some(if (0_i64 != -2_i64) { 377 } else { 379 });
        }
        377 => {
            l.v167 = 0_i64;
            // *v20 = 1;
            // function_cf8421(v22, (int64_t *)1, 0, v167, v63);
            return Some(18);
        }
        378 => {
            return Some(381);
        }
        379 => {
            // function_1314560(v22);
            return Some(18);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(319);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(385);
        }
        385 => {
            // function_13130d0(*v160, v45, v44, v43);
            // function_cf3407(v588);
            // function_13130d0(*v208, v45, v44, v43);
            // function_cf3407(v589);
            // *v20 = 45;
            l.v638 = 0_i64;
            // function_13144b0(v162, v638, (char *)&g227, 45);
            // function_13120b0(v162, v638);
            // *v163 = 1;
            l.v639 = 0_i64;
            // function_130e130(v639, *v165);
            // *v20 = 38;
            l.v640 = l.v536;
            // *v640 = v639;
            // function_13144b0(v21, v639, (char *)&g183, 38);
            l.v641 = (0_i64 as i128);
            l.v642 = (0_i64 as i128);
            l.v643 = (0_i64 as u32);
            l.v644 = (0_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 386 } else { 387 });
        }
        386 => {
            l.v644 = (0_i64 as i128);
            return Some(387);
        }
        387 => {
            l.v645 = 0_i64;
            l.v646 = l.v265;
            // *v646 = (int128_t)v645;
            // function_a53c60(v583, v644);
            // *v20 = 13;
            // function_cf7162(v28, v47, &g184, 13, v583);
            l.v647 = (0_i64 as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v643 as i64).wrapping_rem(_d) } }) == 0_i64) { 388 } else { 389 });
        }
        388 => {
            l.v647 = (0_i64 as i128);
            return Some(389);
        }
        389 => {
            // function_a53c60(v583, v647);
            // function_cf7162(v47, v28, &g185, 13, v583);
            l.v648 = (0_i64 as i128);
            l.v649 = (0_i64 as i128);
            l.v650 = (0_i64 as i128);
            l.v651 = (0_i64 as i128);
            l.v652 = (0_i64 as i128);
            l.v653 = (0_i64 as i128);
            // function_a53c60(v583, __asm_orpd(__asm_andpd(v652, __asm_movsd_92(0x7ff8000000000000)), v653));
            // function_cf7162(v28, v47, &g186, 13, v583);
            // *v20 = 37;
            // function_d64ea5(v579, (char)*v161, &g187, 37);
            l.v654 = 0_i64;
            // function_1314cd0(v26, v25, (int64_t *)v654, *v582);
            // function_d64ef5(__asm_movsd_92(*v509));
            l.v655 = 0_i64;
            l.v656 = 0_i64;
            // function_1314cd0(v25, v26, (int64_t *)v655, v656);
            // function_1310d10(v25, v47);
            // function_3f795d(*v588, v655, v655, v656);
            // function_3f795d(*v589, v654, v655, v656);
            // function_13130d0(*v640, v654, v655, v656);
            // function_cf3407(v29);
            // *v20 = 41;
            l.v657 = 0_i64;
            // function_13144b0(v162, v657, (char *)&g228, 41);
            // function_13120b0(v162, v657);
            // *v163 = 1;
            l.v658 = 0_i64;
            // function_130e130(v658, *v165);
            // *v20 = 3;
            // function_13144b0(v21, v658, (char *)&g294, 3);
            // *v20 = 16;
            // function_1314c60(v25, v26, &g30, 16);
            // function_1310d10(v25, v47);
            // function_13130d0(v658, v47, (int64_t)&g30, 16);
            // function_cf3407(v29);
            return Some(if (0_i64 == 0_i64) { 390 } else { 391 });
        }
        390 => {
            // function_1314560(v657);
            l.v659 = 16_i64;
            l.v660 = 0_i64;
            l.v661 = l.v47;
            return Some(392);
        }
        391 => {
            // *v20 = 41;
            // function_13144b0(v27, v657, (char *)&g229, 41);
            // function_13120b0(v27, v657);
            // *(char *)(v6 + 1380) = 1;
            l.v662 = 0_i64;
            // function_130e130(v662, *(int32_t *)(v6 + 1376));
            // *v20 = 8;
            l.v663 = 0_i64;
            // *(int64_t *)v663 = 1;
            // *(int64_t *)(v663 + 8) = 1;
            // *(int64_t *)(v6 + 1008) = (int64_t)&g101;
            // *(int64_t *)(v6 + 1016) = 20;
            // *v26 = 0;
            // *(char *)(v6 + 1080) = *(char *)(v6 | 7) ^ 1;
            // *v48 = 0;
            // *(int64_t *)(v6 + 816) = 0;
            // *(int64_t *)(v6 + 832) = 0;
            // *(int64_t *)(v6 + 848) = 0;
            // *(int64_t *)(v6 + 864) = 0;
            // *(int16_t *)(v6 + 1081) = 0;
            // *(char *)(v6 + 1083) = 0;
            // *(int64_t *)(v6 + 880) = 0;
            // *(int64_t *)(v6 + 896) = 0;
            // *(int64_t *)(v6 + 912) = 0;
            // *(int64_t *)(v6 + 1024) = 8;
            // *(int64_t *)(v6 + 1032) = 0;
            // *(int64_t *)(v6 + 928) = v663;
            // *(int64_t *)(v6 + 936) = (int64_t)&g354;
            // *(int64_t *)(v6 + 944) = 0;
            // *(int64_t *)(v6 + 960) = 0;
            // *(int64_t *)(v6 + 976) = 0;
            // *(int64_t *)(v6 + 992) = 0;
            // *(int64_t *)(v6 + 1040) = 8;
            // *(int64_t *)(v6 + 1048) = 0;
            // *(char *)(v6 + 1079) = -2;
            // *v20 = 23;
            // function_dd3c6f(v162, &g188, 23, (int64_t)&g101);
            l.v664 = 0_i64;
            l.v665 = 0_i64;
            // function_1319e80(v662, v26, v664, v665);
            // function_3f795d(*v29, v664, v664, v665);
            // function_13130d0(v662, v664, v664, v665);
            // function_cf3407(v25);
            l.v659 = l.v665;
            l.v660 = l.v664;
            l.v661 = l.v664;
            return Some(392);
        }
        392 => {
            l.v666 = (l.v6.wrapping_add(1744_i64));
            // function_13130d0(*(int64_t *)(v6 + 1776), v661, v660, v659);
            // function_cf3407((int64_t *)v666);
            l.v667 = 0_i64;
            // *v20 = 32;
            // function_3f6ca1(*v235, v667, 8, 32);
            return Some(if (0_i64 != -1_i64) { 393 } else { 394 });
        }
        393 => {
            // function_176ed0d(v6 + 1200);
            return Some(394);
        }
        394 => {
            // function_176ed0d(v6 + 1256);
            // function_d64a1c(v6 + 544);
            // function_d64a45(v668);
            l.v669 = 0_i64;
            l.v453 = (l.v669.wrapping_add(72_i64));
            l.v457 = ((l.v190 as i64) as i128);
            l.v449 = 32_i64;
            l.v447 = 8_i64;
            l.v458 = l.v666;
            l.v465 = 0_i64;
            l.v451 = l.v667;
            l.v467 = 0_i64;
            l.v445 = 0_i64;
            l.v450 = l.v669;
            return Some(223);
        }
        395 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xd61cf3 | size=10908B | source=crates/kr-screens/src/social/tournaments.rs:95
// attributed_module=kr_screens::social::tournaments | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/tournaments.rs:95 | confidence=medium (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d61cf3(a1: i64, a2: i64) -> i64 {
    let mut l = LocalsD61CF3 {
        a1,
        a2,
        v1: 0_u32,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i32,
        v116: 0_u32,
        v117: 0_i64,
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
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i64,
        v13: 0_i128,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i64,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i128,
        v150: 0_u64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i32,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i128,
        v16: 0_u64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i128,
        v169: 0_i128,
        v17: 0_u64,
        v170: 0_i128,
        v171: false,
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
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i128,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i128,
        v199: 0_i128,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i128,
        v201: 0_i64,
        v202: 0_i128,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i128,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i128,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_i128,
        v231: 0_i64,
        v232: 0_i128,
        v233: 0_i128,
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
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i128,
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
        v274: 0_i32,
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
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i128,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i128,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i128,
        v303: 0_i128,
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
        v319: 0_i128,
        v32: 0_i64,
        v320: 0_i128,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i128,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_u64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_u64,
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
        v357: 0_i128,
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
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_u64,
        v374: 0_u64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_u64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i128,
        v39: false,
        v390: 0_i128,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_u64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i32,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i128,
        v426: 0_u64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_u64,
        v43: 0_i64,
        v430: 0_u64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i128,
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
        v454: 0_u64,
        v455: 0_u64,
        v456: 0_i64,
        v457: 0_i128,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i128,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_u64,
        v493: 0_i128,
        v494: 0_i128,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i128,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i128,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i128,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_u64,
        v516: 0_i128,
        v517: 0_i64,
        v518: false,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i128,
        v524: 0_u64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i128,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i128,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i128,
        v538: 0_i64,
        v539: 0_i128,
        v54: 0_i128,
        v540: 0_i128,
        v541: 0_i128,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i128,
        v549: 0_i128,
        v55: 0_i64,
        v550: 0_i128,
        v551: 0_i64,
        v552: 0_i128,
        v553: 0_i128,
        v554: 0_i64,
        v555: 0_i128,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i128,
        v565: 0_i128,
        v566: 0_i128,
        v567: 0_i128,
        v568: 0_i128,
        v569: 0_i128,
        v57: 0_i64,
        v570: 0_i128,
        v571: 0_i128,
        v572: 0_i128,
        v573: 0_i128,
        v574: 0_i128,
        v575: 0_i128,
        v576: 0_i128,
        v577: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_i128,
        v590: 0_i64,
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
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i64,
        v609: 0_i64,
        v61: 0_i128,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_u32,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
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
        v634: 0_u32,
        v635: 0_i64,
        v636: 0_u64,
        v637: 0_u64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i128,
        v642: 0_i128,
        v643: 0_u32,
        v644: 0_i128,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i128,
        v648: 0_i128,
        v649: 0_i128,
        v65: 0_i64,
        v650: 0_i128,
        v651: 0_i128,
        v652: 0_i128,
        v653: 0_i128,
        v654: 0_i64,
        v655: 0_i64,
        v656: 0_i64,
        v657: 0_i64,
        v658: 0_i64,
        v659: 0_i64,
        v66: 0_i64,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i64,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_u64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i64,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0_i64,
        v690: 0_i64,
        v691: 0_i64,
        v692: 0_i64,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_i64,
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
        v709: 0_i64,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_i64,
        v714: 0_i64,
        v715: 0_i64,
        v716: 0_i64,
        v717: 0_i64,
        v718: 0_i64,
        v719: 0_i64,
        v72: 0_i128,
        v720: 0_i64,
        v721: 0_i64,
        v722: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i128,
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
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i32,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d61cf3_part0(&mut l, _pc),
            1 => sub_d61cf3_part1(&mut l, _pc),
            2 => sub_d61cf3_part2(&mut l, _pc),
            3 => sub_d61cf3_part3(&mut l, _pc),
            4 => sub_d61cf3_part4(&mut l, _pc),
            5 => sub_d61cf3_part5(&mut l, _pc),
            6 => sub_d61cf3_part6(&mut l, _pc),
            7 => sub_d61cf3_part7(&mut l, _pc),
            8 => sub_d61cf3_part8(&mut l, _pc),
            9 => sub_d61cf3_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xcea43f | size=525B | source=crates/kr-screens/src/social/tournaments.rs:262
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cea43f(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i32 = 0_i32;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v1 = (0_i64 as i32);
    if ((v1 as i64) != 0_i64) {
        // function_cfd355(a3, a4);
        return 0_i64;
    }
    v2 = (a3.wrapping_add(8_i64));
    if (a3 == -1_i64) {
        v9 = 0_i64;
        // __asm_movups(0, __asm_movups_97(*(int128_t *)v2));
        v6 = v9;
        v3 = v9;
        v4 = -1_i64;
    } else {
        v5 = (a3 as i128);
        // __asm_movups(v10, __asm_movups_97(*(int128_t *)v2));
        v11 = 0_i64;
        v12 = 0_i64;
        // function_cd54fd((int64_t *)&v7, v12, v11);
        // function_cd545e((int64_t *)&v5);
        v3 = 0_i64;
        v4 = v11;
    }
    // __asm_movdqa(__asm_movdqu(*(int128_t *)&v13));
    if (a3 == -1_i64) {
        // function_f0481c(a2, function_eebc18(), &g351);
        // function_efcb4f(a2, v8, v6, &g148, 16);
        v5 = (19_i64 as i128);
        // function_cea64c((int64_t *)&v5, v8, v6);
        v14 = v6;
    } else {
        v15 = (v7 as i64);
        v16 = v15;
        v17 = v3;
        v18 = v4;
        v19 = v15;
        if (0_i64 != 0_i64) {
            v20 = 0_i64;
            v5 = (0_i64 as i128);
            // function_176e864(&g166, &v20, 1, (int64_t *)&v5);
            v19 = v16;
            v17 = 0_i64;
            v18 = 1_i64;
        }
        // function_3f795d(v19, v8, v18, v17);
        v14 = v18;
    }
    v22 = 0_i64;
    // function_cea6c5(v22 + 80, v8, v14);
    // function_d1f313(*(int64_t *)(v22 + 16));
    // free((int64_t *)a3);
    return 0_i64;
    0_i64
}

// split-locals | addr=0xd5df54 | source=crates/kr-screens/src/social/tournaments.rs:320 | blocks=187 | chunks=5
#[allow(dead_code)]
struct LocalsD5DF54 {
    a1: i64,
    a2: i64,
    result: i64,
    v1: i64,
    v10: i128,
    v100: i64,
    v101: i128,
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
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i128,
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
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i128,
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
    v142: i32,
    v143: i64,
    v144: i64,
    v145: u32,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i32,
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
    v166: i128,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i128,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i32,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i32,
    v186: i32,
    v187: i64,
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
    v198: i128,
    v199: i64,
    v2: i64,
    v20: i64,
    v200: i64,
    v201: i32,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i128,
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
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: u64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: u64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i128,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i128,
    v250: i64,
    v251: i64,
    v252: u64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i128,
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
    v289: u64,
    v29: i64,
    v290: u64,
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
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i32,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: u32,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i32,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: u64,
    v333: i64,
    v334: i64,
    v335: u64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i128,
    v342: i128,
    v343: i128,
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
    v358: u64,
    v359: i64,
    v36: i64,
    v360: i64,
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
    v378: i8,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: u64,
    v406: u64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: bool,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: u32,
    v434: i64,
    v435: u64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i32,
    v445: i64,
    v446: i64,
    v447: i128,
    v448: i128,
    v449: i128,
    v45: i64,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: u32,
    v457: i64,
    v458: u64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i128,
    v463: i128,
    v464: i128,
    v465: i64,
    v466: i32,
    v467: i64,
    v468: i64,
    v469: i32,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: u64,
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
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: u64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i32,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i32,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i8,
    v527: i64,
    v528: i64,
    v529: i64,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i32,
    v533: i64,
    v534: i32,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: u32,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i8,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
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
    v7: i32,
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
    v9: i32,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i8,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/5 | addr=0xd5df54 | source=crates/kr-screens/src/social/tournaments.rs:320 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d5df54_part0(l: &mut LocalsD5DF54, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a2;
            l.v2 = l.a1;
            // function_13120b0((int128_t *)a1, v1);
            // *(char *)(v2 + 60) = 1;
            l.v3 = 0_i64;
            // function_130e130(v3, *(int32_t *)(v2 + 56));
            // function_13144b0((int128_t *)&v4, v3, (char *)&g129, 49);
            l.v5 = 0_i64;
            l.v6 = l.v5;
            // function_13120b0((int128_t *)&v4, v3);
            // function_130e130(v8, v7);
            // function_13144b0((int128_t *)&v9, v8, (char *)&g111, 42);
            // function_13120b0((int128_t *)&v9, v8);
            // function_130e130(v8, v7);
            // function_13144b0(&v10, v8, (char *)&g102, 35);
            l.v11 = 0_i64;
            // function_cf36ee(v11, *(int64_t *)(v3 + 8), *(int64_t *)(v3 + 16));
            // function_13144b0(&v10, v8, (char *)&g103, 35);
            l.v13 = 0_i64;
            l.v12 = l.v5;
            // function_cd549c(&v14, &g56, (int128_t *)&v12, 35);
            l.v15 = 0_i64;
            // function_cf5b55((int64_t *)&v10, (int128_t *)&v14);
            // function_13130d0(v8, v15, v13, 35);
            // function_cf3407((int64_t *)&v9);
            // function_13130d0(v8, v15, v13, 35);
            // function_cf3407(&v4);
            // function_13144b0((int128_t *)&v16, v3, (char *)&g130, 26);
            // function_13120b0((int128_t *)&v16, v3);
            // function_130e130(v8, v7);
            l.v17 = (0_i64 as i128);
            // __asm_movaps(v17);
            l.v18 = 0_i64;
            // function_ef213f((int64_t *)&v10, v18);
            l.v19 = 0_i64;
            l.v21 = 0_i64;
            l.v22 = 0_i64;
            l.v23 = 0_i64;
            // function_ef2188((int64_t *)&v9, v23);
            return Some(if ((l.v9 as i64) == -1_i64) { 1 } else { 3 });
        }
        1 => {
            // function_cd54fd((int64_t *)&v25, (int64_t)&g300, 9, v17);
            return Some(34);
        }
        2 => {
            return Some(9);
        }
        3 => {
            l.v26 = (0_i64 as i128);
            // function_a53c60(v11, v26);
            return Some(if ((l.v10 as i64) == -1_i64) { 4 } else { 6 });
        }
        4 => {
            // function_cd54fd((int64_t *)&v25, (int64_t)&g300, 9, v26);
            return Some(34);
        }
        5 => {
            return Some(8);
        }
        6 => {
            l.v25 = (0_i64 as i128);
            l.v24 = l.v20;
            return Some(34);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v28 = l.v27;
            l.v30 = l.v29;
            l.v32 = l.v31;
            l.v34 = l.v33;
            l.v36 = l.v35;
            l.v38 = l.v37;
            l.v39 = (l.v32.wrapping_add(32_i64));
            l.v40 = (l.v28.wrapping_sub(32_i64));
            l.v41 = (l.v34.wrapping_add(1_i64));
            l.v42 = l.v41;
            l.v43 = l.v40;
            l.v44 = l.v30;
            l.v45 = l.v39;
            l.v46 = l.v36;
            l.v47 = l.v38;
            l.v48 = l.v38;
            l.v49 = l.v36;
            l.v50 = l.v30;
            return Some(if (l.v40 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(184);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(161);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v128 = 0_i64;
            return Some(if (l.v124 == 0_i64) { 16 } else { 20 });
        }
        16 => {
            l.v131 = 0_i64;
            l.v132 = (0_i64 as i128);
            return Some(if (l.v131 == -1_i64) { 17 } else { 18 });
        }
        17 => {
            l.v133 = 0_i64;
            // function_a68010(v129, v133, v86, v132);
            return Some(19);
        }
        18 => {
            // function_a6eee0(v129, v132);
            return Some(19);
        }
        19 => {
            return Some(21);
        }
        20 => {
            l.v134 = 0_i64;
            // function_30da80(v130, v134, v124, v112);
            return Some(21);
        }
        21 => {
            l.v135 = 0_i64;
            // *v62 = 38;
            // function_13144b0(v136, v135, (char *)&g169, 38);
            // *v62 = 11;
            l.v137 = 0_i64;
            // function_cfc1ed(v138, v64, &g64, 11, (int32_t)v137);
            // function_13120b0(v139, v64);
            // *v140 = 1;
            l.v142 = (0_i64 as i32);
            l.v144 = 0_i64;
            // function_130e130(v144, v142);
            l.v6 = l.v144;
            // *v62 = 40;
            // function_13144b0(v136, v144, (char *)&g122, 40);
            l.v145 = (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v92.wrapping_rem(_d) } }) as u32);
            // *v62 = 47;
            // function_1315340(v146, v66, v145, &g123, 47);
            // function_13120b0(v147, v64);
            // *v148 = 1;
            l.v150 = (0_i64 as i32);
            l.v152 = 0_i64;
            // function_130e130(v152, v150);
            // *v62 = 4;
            // function_13144b0(v136, v152, (char *)&g42, 4);
            l.v153 = 0_i64;
            // function_cf6dcd(v154, v153);
            l.v156 = 0_i64;
            // *v157 = v52;
            // *v158 = v145;
            return Some(if (l.v156 == -1_i64) { 22 } else { 23 });
        }
        22 => {
            // *v160 = 0;
            // *v164 = 1;
            // *v162 = 0;
            return Some(24);
        }
        23 => {
            l.v165 = 0_i64;
            // *v162 = v165;
            l.v166 = (0_i64 as i128);
            l.v167 = 0_i64;
            // *v163 = (int128_t)v167;
            return Some(24);
        }
        24 => {
            // function_cf5b55(v66, v163);
            // function_13130d0(v152, v168, v52, 4);
            // function_cf3407(v146);
            l.v169 = l.v6;
            // *v62 = 37;
            // function_13144b0(v161, v169, (char *)&g124, 37);
            l.v171 = 0_i64;
            l.v173 = 0_i64;
            // function_13120b0(v161, v169);
            // *v174 = 1;
            l.v176 = (0_i64 as i32);
            l.v178 = 0_i64;
            // function_130e130(v178, v176);
            // *v62 = 3;
            // function_13144b0(v136, v178, (char *)&g294, 3);
            // *v179 = v171;
            // function_a677f0(v168, v171, v173);
            l.v180 = 0_i64;
            l.v181 = 0_i64;
            // function_1314c60(v146, v66, (int64_t *)v180, v181);
            l.v182 = 0_i64;
            // *v62 = 15;
            // function_cf3077(v66, v146, "image-renderingsurfaceScalemix-blend-modemask-border-repeatstrokeline-heightkerningshape-subtractstroke-miter...
            // function_1310d10(v66, v183);
            l.v184 = 0_i64;
            // function_3f795d(v184, v180, (int64_t)"image-renderingsurfaceScalemix-blend-modemask-border-repeatstrokeline-heightkerningshape-subtractst...
            // function_13130d0(v178, v180, (int64_t)"image-renderingsurfaceScalemix-blend-modemask-border-repeatstrokeline-heightkerningshape-subtracts...
            // function_cf3407(v155);
            // *v62 = 38;
            // function_13144b0(v136, v169, (char *)&g125, 38);
            l.v185 = (0_i64 as i32);
            // *v62 = 45;
            // function_1315340(v146, v66, v185, &g126, 45);
            // function_13120b0(v147, v64);
            // *v148 = 1;
            l.v186 = (0_i64 as i32);
            l.v187 = 0_i64;
            // function_130e130(v187, v186);
            // *v62 = 4;
            l.v188 = 0_i64;
            l.v189 = 0_i64;
            l.v190 = 0_i64;
            l.v191 = l.v173;
            return Some(if (l.v189 != 0_i64) { 25 } else { 26 });
        }
        25 => {
            l.v190 = 0_i64;
            l.v191 = l.v188;
            return Some(26);
        }
        26 => {
            l.v192 = l.v191;
            l.v193 = l.v190;
            // *v62 = 4;
            // function_13144b0(v136, v187, (char *)&g42, 4);
            l.v195 = 0_i64;
            // function_a6eb80(v154, v193, v192, v195, (int64_t)&g42);
            l.v196 = 0_i64;
            return Some(if (l.v196 == -1_i64) { 27 } else { 28 });
        }
        27 => {
            // *v160 = 0;
            // *v164 = 1;
            // *v162 = 0;
            return Some(29);
        }
        28 => {
            l.v197 = 0_i64;
            // *v162 = v197;
            l.v198 = (0_i64 as i128);
            l.v199 = 0_i64;
            // *v163 = (int128_t)v199;
            return Some(29);
        }
        29 => {
            // *v62 = 1;
            // function_cf5b55(v66, v163);
            // function_13130d0(v187, v168, v192, v195);
            // function_cf3407(v146);
            l.v200 = l.v6;
            // *v62 = 42;
            // function_13144b0(v136, v200, (char *)&g127, 42);
            // *v62 = 49;
            // function_1315340(v155, v66, v185, &g128, 49);
            // function_13120b0(v161, v64);
            // *v174 = 1;
            l.v201 = (0_i64 as i32);
            l.v202 = 0_i64;
            // function_130e130(v202, v201);
            // *v62 = 4;
            // function_13144b0(v136, v202, (char *)&g42, 4);
            // *v62 = 5;
            // function_cf6dcd(v183, function_177ccd0((int64_t *)"scorelvlpghnhcfbxglbghost_0fTransnoFogidl", 5, v188, 4));
            l.v203 = 0_i64;
            return Some(if (l.v203 == -1_i64) { 30 } else { 31 });
        }
        30 => {
            // *v160 = 0;
            // *v164 = 1;
            // *v162 = 0;
            return Some(32);
        }
        31 => {
            l.v205 = 0_i64;
            // *v162 = v205;
            l.v206 = (0_i64 as i128);
            l.v207 = 0_i64;
            // *v163 = (int128_t)v207;
            return Some(32);
        }
        32 => {
            l.v208 = 0_i64;
            // function_cf5b55(v66, v163);
            // *v62 = 3;
            // function_13144b0(v136, v202, (char *)&g294, 3);
            // *v62 = 16;
            // function_1314c60(v146, v66, &g30, 16);
            // function_1310d10(v146, v64);
            // function_13130d0(v202, v64, (int64_t)&g30, 16);
            // function_cf3407(v155);
            l.v209 = l.v6;
            // function_13130d0(v209, v64, (int64_t)&g30, 16);
            // function_cf3407(v210);
            l.v211 = 0_i64;
            l.v212 = 0_i64;
            // function_3f795d(v211, v212, (int64_t)&g30, 16);
            l.v213 = 0_i64;
            l.v215 = 0_i64;
            // function_cf5237(v213, v215);
            l.v216 = 0_i64;
            l.v217 = 0_i64;
            // function_cf5237(v216, v217);
            l.v218 = 0_i64;
            l.v220 = 0_i64;
            // function_cf5237(v218, v220);
            l.v221 = 0_i64;
            l.v222 = 0_i64;
            // function_3f795d(v221, v222, (int64_t)&g30, 16);
            l.v223 = 0_i64;
            l.v224 = 0_i64;
            // function_3f795d(v223, v224, (int64_t)&g30, 16);
            // *v62 = 5;
            l.v225 = 0_i64;
            l.v37 = 16_i64;
            l.v35 = 0_i64;
            l.v33 = l.v225;
            l.v31 = l.v188;
            l.v29 = l.v224;
            l.v27 = l.v208;
            return Some(10);
        }
        33 => {
            return Some(34);
        }
        34 => {
            // function_13144b0((int128_t *)&v226, v8, ".frvr-tournament-end-screen__progress-holder.tournament-rewards-popup<svg width=\"525\" height=\...
            // function_13120b0((int128_t *)&v226, v8);
            // function_130e130(v8, v7);
            // function_13144b0((int128_t *)&v227, v8, (char *)&g261, 42);
            l.v6 = l.v24;
            // function_13120b0((int128_t *)&v227, v8);
            // function_130e130(v8, v7);
            // function_13144b0((int128_t *)&v14, v8, (char *)&g222, 44);
            // function_13120b0((int128_t *)&v14, v8);
            // function_130e130(v8, v7);
            // function_13144b0(&v10, v8, (char *)&g294, 3);
            // function_1314c60(&v4, (int64_t *)&v10, &g170, 25);
            // function_1310d10(&v4, v11);
            // function_13130d0(v8, v11, (int64_t)&g170, 25);
            // function_cf3407(&v14);
            // function_13144b0((int128_t *)&v12, v8, (char *)&g223, 35);
            // function_13120b0((int128_t *)&v12, v8);
            // function_130e130(v8, v7);
            // function_13144b0(&v10, v8, (char *)&g171, 40);
            // function_a59070(&v4, &g172, 22, &v14, 1);
            // function_cf5b55((int64_t *)&v10, (int128_t *)&v4);
            // function_13144b0(&v10, v8, (char *)&g173, 40);
            // function_13120b0(&v10, v8);
            // function_130e130(v8, v7);
            // function_1327f80(v8, 1, (int32_t)&g173 ^ (int32_t)&g173, 0);
            // function_13130d0(v8, 1, (int64_t)((int32_t)&g173 ^ (int32_t)&g173), 0);
            // function_cf3407((int64_t *)&v10);
            l.v228 = 0_i64;
            l.v6 = 0_i64;
            l.v229 = 0_i64;
            // function_3f78c7((int64_t *)&v10, 29, (int32_t)&g173 ^ (int32_t)&g173 ^ (int32_t)&g173 ^ (int32_t)&g173, 1, 1);
            return Some(if ((l.v10 as i64) == 1_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(48);
        }
        36 => {
            return Some(47);
        }
        37 => {
            // __asm_movups_97(*(int128_t *)((int64_t)v20 + 13), __asm_movups(g176));
            // __asm_movups_97(*v20, __asm_movups(g175));
            l.v4 = 0_i64;
            // function_30d440((int64_t *)&v20, &g59, &v4);
            l.v10 = (0_i64 as i128);
            // __asm_movsd(__asm_movsd_92(v6));
            // function_1315470();
            l.v236 = 0_i64;
            return Some(if (0_i64 != 1_i64) { 38 } else { 44 });
        }
        38 => {
            l.v237 = (0_i64 as u64);
            l.v238 = (l.v8.wrapping_add(72_i64));
            l.v239 = 0_i64;
            l.v240 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v237 as i64).wrapping_rem(_d) } });
            l.v241 = (0_i64 as u64);
            l.v234 = l.v240;
            l.v232 = l.v236;
            l.v235 = (l.v241 as i64);
            return Some(if ((l.v241 as i64) > l.v240) { 39 } else { 41 });
        }
        39 => {
            l.v242 = 0_i64;
            l.v243 = 0_i64;
            l.v244 = (l.v243.wrapping_add(1864_i64));
            // function_cf304b(v244, v241);
            // __asm_movups_97(*(int128_t *)v244, __asm_movups(v245));
            l.v246 = 0_i64;
            // *(int64_t *)v246 = 0;
            // *(int16_t *)(v246 + 16) = 0;
            l.v247 = (l.v243.wrapping_add(2104_i64));
            l.v248 = (l.v243.wrapping_add(2112_i64));
            // function_cea3ff(*v247, *v248);
            // *v247 = v246;
            // *v248 = (int64_t)&g341;
            l.v230 = l.v238;
            l.v233 = l.v240;
            l.v231 = 0_i64;
            return Some(54);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xd5df54 | source=crates/kr-screens/src/social/tournaments.rs:320 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d5df54_part1(l: &mut LocalsD5DF54, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(43);
        }
        41 => {
            return Some(52);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(46);
        }
        44 => {
            l.v230 = (l.v8.wrapping_add(72_i64));
            l.v233 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v236.wrapping_rem(_d) } });
            l.v231 = l.v236;
            return Some(54);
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
            panic!("allocation failed");
            return Some(50);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v250 = 0_i64;
            panic!("allocation failed");
            return Some(105);
        }
        51 => {
            return Some(52);
        }
        52 => {
            panic!("index out of bounds");
            panic!("index out of bounds");
        }
        53 => {
            return Some(54);
        }
        54 => {
            // function_13147d0(v8, v231);
            l.v252 = (0_i64 as u64);
            l.v234 = l.v233;
            l.v235 = (l.v252 as i64);
            return Some(if ((l.v252 as i64) > l.v233) { 55 } else { 102 });
        }
        55 => {
            l.v277 = l.v276;
            l.v279 = 0_i64;
            l.v281 = 0_i64;
            l.v282 = 0_i64;
            // *(int64_t *)(v281 + 2104) = 0;
            l.v283 = l.v282;
            return Some(if (l.v282 == 0_i64) { 56 } else { 57 });
        }
        56 => {
            l.v283 = 0_i64;
            return Some(57);
        }
        57 => {
            l.v284 = l.v283;
            // function_130e130(v286, (int32_t)v285);
            l.v6 = l.v284;
            // function_13130d0(v286, v284, v279, v277);
            l.v288 = 0_i64;
            l.v289 = (0_i64 as u64);
            l.v179 = (l.v229.wrapping_add(176_i64));
            l.v290 = (0_i64 as u64);
            return Some(if ((l.v289 as i64) > (l.v290 as i64)) { 58 } else { 99 });
        }
        58 => {
            l.v291 = 0_i64;
            l.v59 = (l.v229.wrapping_add(32_i64));
            l.v292 = 0_i64;
            l.v293 = (l.v292.wrapping_add(l.v291));
            l.v294 = 0_i64;
            l.v295 = 0_i64;
            l.v296 = 0_i64;
            l.v297 = 0_i64;
            // function_cea3ff(v295, v297);
            l.v298 = l.v6;
            // *v294 = v298;
            l.v259 = (l.v229.wrapping_add(168_i64));
            l.v299 = 0_i64;
            // *v296 = v299;
            l.v62 = (l.v229.wrapping_sub(8_i64));
            // *v62 = -1;
            // function_cf5237(-1, v297);
            l.v85 = (l.v229.wrapping_add(592_i64));
            l.v300 = 0_i64;
            l.v301 = 0_i64;
            // function_3f795d(v300, v301, v279, v277);
            l.v77 = (l.v229.wrapping_add(72_i64));
            l.v302 = 0_i64;
            l.v114 = (l.v229.wrapping_add(16_i64));
            l.v303 = 0_i64;
            // function_3f795d(v302, v303, v279, v277);
            l.v260 = (l.v229.wrapping_add(184_i64));
            // unsigned char v304 = *(char *)v260;
            l.v261 = (l.v229.wrapping_add(8_i64));
            l.v305 = 0_i64;
            l.v89 = (l.v229.wrapping_add(48_i64));
            l.v306 = 0_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            // function_cf304b(v229 + 384, v303);
            return Some(60);
        }
        60 => {
            // function_13130d0(v286, v303, v279, v277);
            // function_cf3407((int64_t *)(v229 + (int64_t)&g477));
            l.v71 = (l.v229.wrapping_add(192_i64));
            l.v307 = 0_i64;
            // function_13130d0(v307, v303, v279, v277);
            l.v262 = 0_i64;
            // function_cf3407((int64_t *)v262);
            l.v64 = (l.v229.wrapping_add(576_i64));
            // *v62 = 37;
            l.v61 = (l.v229.wrapping_add(80_i64));
            l.v308 = 0_i64;
            l.v136 = l.v64;
            // function_13144b0(v136, v308, (char *)&g262, 37);
            l.v154 = (l.v229.wrapping_add(96_i64));
            l.v73 = (l.v229.wrapping_add(40_i64));
            l.v309 = 0_i64;
            l.v155 = l.v154;
            // *v155 = v309;
            l.v263 = (l.v229.wrapping_add(944_i64));
            l.v264 = (l.v229.wrapping_add(104_i64));
            // *v264 = v263;
            l.v265 = (l.v229.wrapping_add(352_i64));
            l.v159 = (l.v229.wrapping_add(112_i64));
            // *v159 = v265;
            l.v183 = (l.v229.wrapping_add(272_i64));
            // *(int64_t *)(v229 + 120) = v183;
            // function_d61cf3(v64, v154);
            // function_13130d0(v308, v154, (int64_t)&g262, 37);
            l.v168 = (l.v229.wrapping_add(448_i64));
            l.v160 = l.v168;
            // function_cf3407(v160);
            l.v266 = (l.v229.wrapping_add(240_i64));
            l.v194 = l.v266;
            l.v310 = 0_i64;
            l.v157 = (l.v229.wrapping_add(200_i64));
            l.v311 = 0_i64;
            // function_3f795d(v310, v311, (int64_t)&g262, 37);
            l.v267 = l.v183;
            l.v312 = (0_i64 as i32);
            return Some(if ((l.v312 as i64) != -1_i64) { 61 } else { 62 });
        }
        61 => {
            l.v313 = 0_i64;
            l.v314 = 0_i64;
            // function_3f795d(v313, v314, (int64_t)&g262, 37);
            // function_cec82e(v183);
            return Some(62);
        }
        62 => {
            l.v123 = (l.v229.wrapping_add(88_i64));
            l.v315 = 0_i64;
            // function_3f795d(v306, v315, (int64_t)&g262, 37);
            l.v316 = (l.v229.wrapping_add(1000_i64));
            l.v317 = l.v316;
            // *v317 = 0x656d616e72756f74;
            // *(int64_t *)(v229 + 1008) = 0x7473696c2d746e;
            l.v318 = (l.v229.wrapping_add(1016_i64));
            // *v318 = -0x3100000000000000;
            // function_1315470();
            l.v319 = (0_i64 as u32);
            l.v320 = (l.v319 as i64);
            // *v62 = 0x4ede887fc31f5b38;
            l.v321 = (l.v229.wrapping_sub(16_i64));
            // *v321 = 0x7b546c0be23105b7;
            l.v322 = 0_i64;
            l.v323 = 0_i64;
            l.v324 = (l.v322 as i32);
            l.v268 = (l.v229.wrapping_add(236_i64));
            // *(int32_t *)v268 = v324;
            return Some(if ((l.v324 as i64) != 1_i64) { 63 } else { 67 });
        }
        63 => {
            // *v62 = 14;
            l.v332 = (0_i64 as u64);
            l.v333 = 0_i64;
            l.v334 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v332 as i64).wrapping_rem(_d) } });
            l.v335 = (0_i64 as u64);
            l.v326 = l.v334;
            l.v330 = (l.v335 as i64);
            return Some(if ((l.v335 as i64) <= l.v334) { 64 } else { 66 });
        }
        64 => {
            l.v331 = l.v330;
            l.v327 = l.v326;
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v336 = 0_i64;
            l.v337 = 0_i64;
            l.v338 = (l.v336.wrapping_add(l.v337));
            l.v339 = (l.v338.wrapping_add(1864_i64));
            // function_cf304b(v339, v335);
            l.v340 = 0_i64;
            // *(int64_t *)(v338 + 1880) = v340;
            l.v341 = (0_i64 as i128);
            l.v342 = (0_i64 as i128);
            l.v343 = (0_i64 as i128);
            // __asm_movups_97(v343, v342);
            // *v62 = 48;
            l.v344 = 0_i64;
            // *v62 = 1;
            // *(int64_t *)v344 = 1;
            // *(int64_t *)(v344 + 8) = 1;
            // *(int64_t *)(v344 + 16) = 0;
            // *(int64_t *)(v344 + 24) = -1;
            l.v345 = 0_i64;
            // *v62 = 48;
            l.v346 = 0_i64;
            // *(int64_t *)v346 = 1;
            // *(int64_t *)(v346 + 8) = 1;
            // *(int64_t *)(v346 + 16) = 0;
            // *(int64_t *)(v346 + 24) = v344;
            // *(int64_t *)(v346 + 32) = v345;
            // *(char *)(v346 + 40) = 0;
            // *v62 = 8;
            l.v347 = 0_i64;
            // *(int64_t *)v347 = v346;
            // *v62 = 1;
            l.v348 = (l.v338.wrapping_add(2104_i64));
            l.v349 = 0_i64;
            l.v350 = (l.v338.wrapping_add(2112_i64));
            l.v351 = 0_i64;
            // function_cea3ff(v349, v351);
            // *v348 = v347;
            // *v350 = (int64_t)&g335;
            l.v352 = 0_i64;
            l.v329 = 0_i64;
            l.v328 = l.v334;
            l.v325 = l.v352;
            return Some(68);
        }
        67 => {
            l.v329 = l.v320;
            l.v328 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { l.v320.wrapping_rem(_d) } });
            l.v325 = l.v305;
            return Some(68);
        }
        68 => {
            l.v353 = l.v325;
            l.v354 = l.v328;
            l.v355 = l.v329;
            // function_13147d0(v353, v355);
            l.v356 = (l.v353.wrapping_add(72_i64));
            l.v357 = 0_i64;
            l.v358 = (0_i64 as u64);
            l.v326 = l.v354;
            l.v330 = (l.v358 as i64);
            return Some(if ((l.v358 as i64) <= l.v354) { 69 } else { 71 });
        }
        69 => {
            l.v331 = l.v330;
            l.v327 = l.v326;
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v359 = 0_i64;
            l.v269 = (l.v229.wrapping_add(560_i64));
            // *v269 = v354;
            l.v360 = 0_i64;
            l.v361 = (l.v359.wrapping_add(l.v360));
            l.v362 = (l.v361.wrapping_add(2104_i64));
            l.v363 = 0_i64;
            l.v364 = 0_i64;
            l.v270 = (l.v229.wrapping_add(552_i64));
            // *v270 = v360;
            // *v362 = 0;
            l.v365 = l.v364;
            l.v366 = l.v363;
            return Some(if (l.v363 == 0_i64) { 72 } else { 73 });
        }
        72 => {
            // *v62 = 1;
            l.v367 = 0_i64;
            l.v365 = 0_i64;
            l.v366 = l.v367;
            return Some(73);
        }
        73 => {
            l.v368 = l.v366;
            l.v369 = l.v365;
            // function_130e130(v353, (int32_t)v355);
            l.v271 = (l.v229.wrapping_add(56_i64));
            // *v271 = v368;
            l.v272 = (l.v229.wrapping_add(544_i64));
            // *v272 = v369;
            l.v68 = (l.v229.wrapping_add(584_i64));
            l.v370 = 0_i64;
            l.v66 = l.v64;
            l.v371 = 0_i64;
            l.v273 = ((l.v371 ^ 8886846763004134839_i64) | (l.v370 ^ 5683129862103980856_i64));
            l.v253 = l.v356;
            l.v255 = l.v273;
            l.v257 = l.v359;
            l.v258 = l.v368;
            l.v254 = l.v353;
            return Some(if (l.v273 != 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(111);
        }
        75 => {
            return Some(98);
        }
        76 => {
            l.v372 = 0_i64;
            l.v373 = 0_i64;
            l.v374 = l.v373;
            l.v375 = 0_i64;
            l.v376 = (l.v375.wrapping_add(1_i64));
            // *v374 = v376;
            l.v249 = l.v64;
            l.v251 = l.v354;
            return Some(if (l.v376 == 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(48);
        }
        78 => {
            return Some(97);
        }
        79 => {
            l.v274 = (l.v229.wrapping_add(568_i64));
            // *(int64_t *)v274 = v373;
            l.v275 = (l.v373.wrapping_add(16_i64));
            l.v377 = 0_i64;
            l.v378 = (0_i64 as i8);
            l.v379 = l.v359;
            l.v380 = 0_i64;
            // *v379 = v380 - 1;
            l.v256 = l.v359;
            return Some(if ((l.v378 as i64) != 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xd5df54 | source=crates/kr-screens/src/social/tournaments.rs:320 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d5df54_part2(l: &mut LocalsD5DF54, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(134);
        }
        81 => {
            return Some(96);
        }
        82 => {
            l.v381 = 0_i64;
            return Some(if (l.v381 != 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(107);
        }
        84 => {
            return Some(95);
        }
        85 => {
            // *(char *)(v373 + 40) = 1;
            l.v382 = 0_i64;
            l.v383 = 0_i64;
            l.v384 = l.v383;
            l.v385 = 0_i64;
            l.v386 = (l.v385.wrapping_add(1_i64));
            // *v384 = v386;
            l.v249 = l.v275;
            l.v251 = l.v354;
            return Some(if (l.v386 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(48);
        }
        87 => {
            return Some(94);
        }
        88 => {
            l.v387 = 0_i64;
            // *v379 = v387 - 1;
            l.v388 = 0_i64;
            l.v389 = 0_i64;
            l.v390 = l.v389;
            l.v391 = 0_i64;
            l.v392 = (l.v391.wrapping_add(1_i64));
            // *v390 = v392;
            l.v249 = l.v275;
            l.v251 = l.v389;
            return Some(if (l.v392 == 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(48);
        }
        90 => {
            return Some(93);
        }
        91 => {
            l.v393 = 0_i64;
            // *v379 = v393 - 1;
            l.v394 = 0_i64;
            l.v395 = 0_i64;
            l.v396 = 0_i64;
            l.v397 = 0_i64;
            // *v62 = 24;
            l.v398 = 0_i64;
            // *(int64_t *)v398 = v383;
            // *(int64_t *)(v398 + 8) = v389;
            // *(int64_t *)(v398 + 16) = v394;
            // function_ceab3e(v397, v398, &g327, v273);
            // *(char *)(v396 + (int64_t)&g18) = 1;
            l.v256 = 0_i64;
            return Some(134);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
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
            return Some(101);
        }
        99 => {
            return Some(109);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(104);
        }
        102 => {
            return Some(52);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            // function_172700((char (**)[42])&g435);
            return Some(107);
        }
        106 => {
            return Some(107);
        }
        107 => {
            // function_1726d0((char (**)[42])&g394, v250);
            return Some(109);
        }
        108 => {
            return Some(109);
        }
        109 => {
            panic!("index out of bounds");
            l.v234 = l.v249;
            l.v232 = l.v251;
            l.v235 = l.v250;
            return Some(52);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v399 = l.v254;
            l.v400 = l.v258;
            l.v401 = l.v257;
            l.v402 = l.v255;
            l.v403 = l.v253;
            // function_13130d0(v399, v400, v401, v402);
            l.v404 = 0_i64;
            l.v405 = (0_i64 as u64);
            l.v406 = (0_i64 as u64);
            return Some(if ((l.v405 as i64) > (l.v406 as i64)) { 112 } else { 131 });
        }
        112 => {
            l.v407 = 0_i64;
            l.v408 = 0_i64;
            l.v409 = (l.v408.wrapping_add(l.v407));
            l.v410 = 0_i64;
            l.v411 = 0_i64;
            l.v412 = 0_i64;
            l.v413 = 0_i64;
            // function_cea3ff(v411, v413);
            l.v414 = 0_i64;
            // *v410 = v414;
            l.v415 = 0_i64;
            // *v412 = v415;
            // unsigned char v416 = *(char *)v268;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) != 0_i64) { 113 } else { 114 });
        }
        113 => {
            // function_cf304b(v229 + (int64_t)&g470, v413);
            return Some(114);
        }
        114 => {
            l.v417 = 0_i64;
            // function_13130d0(v417, v413, v401, v402);
            // function_cf3407((int64_t *)(v229 + (int64_t)&g494));
            // *v62 = 8;
            l.v418 = 0_i64;
            // *(int64_t *)v418 = 1;
            // *(int64_t *)(v418 + 8) = 1;
            // *v62 = 24;
            l.v419 = 0_i64;
            l.v420 = l.v419;
            // *v420 = 1;
            // *(int64_t *)(v419 + 8) = 1;
            // *(int64_t *)(v419 + 16) = v418;
            // *(int64_t *)(v229 + 800) = (int64_t)&g133;
            // *(int64_t *)(v229 + 808) = 107;
            // *v66 = (int64_t)&g131;
            // *v68 = 25;
            // *v85 = 0;
            // *(int64_t *)(v229 + 608) = 0;
            // *(int64_t *)(v229 + 624) = 0;
            // *(int64_t *)(v229 + 640) = 0;
            // *(int64_t *)(v229 + 656) = 0;
            // *(int64_t *)(v229 + 672) = 0;
            // *(int32_t *)(v229 + 872) = 0;
            // *(int64_t *)(v229 + 688) = (int64_t)&g132;
            // *(int64_t *)(v229 + 696) = 19;
            // *(int64_t *)(v229 + 704) = 0;
            // *(int64_t *)(v229 + 816) = 8;
            // *(int64_t *)(v229 + 824) = 0;
            // *(int64_t *)(v229 + 720) = v419;
            // *(int64_t *)(v229 + 728) = (int64_t)&g347;
            // *(int64_t *)(v229 + 736) = 0;
            // *(int64_t *)(v229 + 752) = 0;
            // *(int64_t *)(v229 + 768) = 0;
            // *(int64_t *)(v229 + 784) = 0;
            // *(int64_t *)(v229 + 832) = 8;
            // *(int64_t *)(v229 + 840) = 0;
            // *(char *)(v229 + 871) = -2;
            l.v421 = (l.v229.wrapping_add(1240_i64));
            // *v62 = 12;
            l.v422 = 0_i64;
            l.v423 = l.v421;
            // function_13144b0(v423, v422, (char *)&g293, 12);
            // *v62 = 107;
            l.v424 = l.v183;
            l.v425 = l.v421;
            // function_1314cd0(v424, v425, &g133, 107);
            // *v62 = 72;
            l.v426 = l.v183;
            l.v427 = l.v421;
            // __asm_rep_movsb_memcpy(v427, v426, 72);
            // *v62 = 25;
            l.v428 = 0_i64;
            // *(int32_t *)v421 = 1;
            // *(int32_t *)(v229 + 1244) = (int32_t)v428;
            // __asm_rep_movsb_memcpy(v426, v427, 72);
            l.v430 = 0_i64;
            // function_1314360(v424, v183 + v430);
            l.v431 = 0_i64;
            l.v432 = 0_i64;
            l.v433 = (0_i64 as u32);
            l.v434 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v433 as i64).wrapping_rem(_d) } });
            l.v435 = (0_i64 as u64);
            return Some(if ((l.v435 as i64) > l.v434) { 115 } else { 128 });
        }
        115 => {
            l.v436 = 0_i64;
            l.v437 = 0_i64;
            l.v438 = (l.v437.wrapping_add((2016_i64.wrapping_add(l.v436))));
            // *v62 = 32;
            l.v439 = 0_i64;
            // *(int64_t *)v439 = 1;
            // *(int64_t *)(v439 + 8) = 1;
            // *(int64_t *)(v439 + 16) = 0;
            // *(char *)v154 = 14;
            // *v264 = v439;
            // *v159 = (int64_t)&g342;
            // function_cfb9fe(v438, v155);
            // *v62 = 72;
            // __asm_rep_movsb_memcpy(v427, v426, 72);
            l.v440 = 0_i64;
            l.v441 = (l.v440.wrapping_add(1_i64));
            // *v420 = v441;
            l.v249 = l.v419;
            l.v251 = 1_i64;
            return Some(if (l.v441 == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(48);
        }
        117 => {
            return Some(127);
        }
        118 => {
            // *v62 = 1;
            // function_3f78c7(v424, 19, 0, 1, 1);
            l.v442 = (l.v229.wrapping_add(280_i64));
            l.v443 = 0_i64;
            l.v444 = (0_i64 as i32);
            return Some(if ((l.v444 as i64) == 1_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(50);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xd5df54 | source=crates/kr-screens/src/social/tournaments.rs:320 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d5df54_part3(l: &mut LocalsD5DF54, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(126);
        }
        121 => {
            l.v445 = (l.v229.wrapping_add(288_i64));
            l.v446 = 0_i64;
            l.v447 = (0_i64 as i128);
            l.v448 = (0_i64 as i128);
            l.v449 = (0_i64 as i128);
            // __asm_movups_97(v449, v448);
            // *(int32_t *)(v446 + 15) = 0x73647261;
            l.v450 = (l.v229.wrapping_add(976_i64));
            // *(int64_t *)v450 = 0;
            // *(int64_t *)(v229 + 984) = 8;
            l.v451 = (l.v229.wrapping_add(992_i64));
            // *v451 = 0;
            // function_1314360(v425, 19);
            l.v452 = (l.v229.wrapping_add(1272_i64));
            l.v453 = 0_i64;
            l.v454 = 0_i64;
            l.v455 = (l.v229.wrapping_add(1296_i64));
            l.v456 = (0_i64 as u32);
            l.v457 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v456 as i64).wrapping_rem(_d) } });
            l.v458 = (0_i64 as u64);
            return Some(if ((l.v458 as i64) > l.v457) { 122 } else { 124 });
        }
        122 => {
            l.v459 = 0_i64;
            l.v460 = 0_i64;
            // *v62 = 112;
            l.v461 = 0_i64;
            // *(int64_t *)v461 = 1;
            // *(int64_t *)(v461 + 8) = 1;
            l.v462 = (0_i64 as i128);
            l.v463 = (0_i64 as i128);
            l.v464 = (0_i64 as i128);
            // __asm_movups_97(v464, v463);
            l.v465 = 0_i64;
            // *(int64_t *)(v461 + 32) = v465;
            // *(int64_t *)(v461 + 40) = v443;
            // *(int64_t *)(v461 + 48) = v446;
            // *(int64_t *)(v461 + 56) = 19;
            // *(int64_t *)(v461 + 64) = -1;
            // *(int64_t *)(v461 + 88) = v419;
            // *(int64_t *)(v461 + 96) = (int64_t)&g347;
            // *(char *)(v461 + 104) = 1;
            // *v426 = 0;
            // *v442 = v461;
            // *v445 = (int64_t)&g343;
            // function_cfb9fe(v460 + 2016 + v459, v424);
            // function_13120b0(v423, v183);
            // *(char *)(v229 + 1300) = 1;
            l.v466 = (0_i64 as i32);
            l.v467 = 0_i64;
            // function_130e130(v467, v466);
            // *v62 = 21;
            l.v468 = l.v154;
            // function_13144b0(v468, v467, (char *)&g295, 21);
            // function_13120b0(v468, v467);
            // *(char *)(v229 + 156) = 1;
            l.v469 = (0_i64 as i32);
            l.v470 = 0_i64;
            // function_130e130(v470, v469);
            // *v62 = 4;
            // function_13144b0((int128_t *)v183, v470, (char *)&g42, 4);
            l.v471 = (l.v229.wrapping_add(1024_i64));
            // *v62 = 43;
            l.v472 = l.v471;
            // function_dd3c6f(v472, &g112, 43, 4);
            // function_cf5b55(v424, v472);
            // function_13130d0(v470, v471, 43, 4);
            // function_cf3407(v155);
            // function_13130d0(v467, v471, 43, 4);
            // function_cf3407(v425);
            // function_cfb98b(v64);
            l.v473 = 0_i64;
            l.v474 = 0_i64;
            // function_13130d0(v474, v471, 43, 4);
            l._ret = 0_i64;
            return None;
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(109);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(130);
        }
        128 => {
            return Some(109);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(133);
        }
        131 => {
            return Some(109);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v475 = l.v256;
            l.v476 = 0_i64;
            l.v477 = 0_i64;
            l.v478 = (l.v477.wrapping_add(16_i64));
            l.v479 = (0_i64 as u64);
            return Some(if ((l.v479 as i64) >= 9223372036854775807_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(105);
        }
        136 => {
            return Some(147);
        }
        137 => {
            l.v481 = ((l.v479 as i64).wrapping_add(1_i64));
            // *v478 = v481;
            l.v482 = (l.v477.wrapping_add(24_i64));
            l.v483 = 0_i64;
            return Some(if (l.v483 == -1_i64) { 138 } else { 140 });
        }
        138 => {
            // *v478 = v479;
            return Some(148);
        }
        139 => {
            return Some(146);
        }
        140 => {
            // function_edd251(v64, v482);
            l.v484 = 0_i64;
            l.v485 = 0_i64;
            // *v478 = v485 - 1;
            return Some(if (l.v484 == -1_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(148);
        }
        142 => {
            return Some(145);
        }
        143 => {
            l.v486 = 0_i64;
            // *(int64_t *)(v229 + 368) = v486;
            l.v487 = (0_i64 as i128);
            l.v488 = 0_i64;
            // *(int128_t *)v265 = (int128_t)v488;
            l.v480 = l.v486;
            return Some(150);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            // *(int64_t *)v265 = 0;
            // *(int64_t *)(v229 + 360) = 8;
            // *(int64_t *)(v229 + 368) = 0;
            l.v480 = 0_i64;
            return Some(150);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v489 = l.v480;
            // *v62 = 1;
            l.v490 = l.v475;
            l.v491 = 0_i64;
            // *v490 = v491 - 1;
            l.v492 = 0_i64;
            l.v493 = 0_i64;
            l.v494 = (0_i64 as u64);
            l.v495 = 0_i64;
            // *v490 = v495 - 1;
            return Some(if (l.v489 == 0_i64) { 151 } else { 155 });
        }
        151 => {
            l.v500 = 0_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v494 as i64).wrapping_rem(_d) } }) != 0_i64) { 152 } else { 153 });
        }
        152 => {
            // *v62 = 40;
            l.v505 = l.v183;
            // function_13144b0(v505, v500, (char *)&g260, 40);
            // function_13120b0(v505, v500);
            // *(char *)(v229 + 332) = 1;
            l.v506 = (0_i64 as i32);
            l.v507 = 0_i64;
            // function_130e130(v507, v506);
            // *v62 = 38;
            // function_13144b0(v136, v507, (char *)&g216, 38);
            // *v62 = 20;
            l.v508 = l.v154;
            // function_dd3c6f(v508, &g217, 20, 38);
            // function_cf5b55(v66, v508);
            // *v62 = 8;
            l.v509 = 0_i64;
            // *(int64_t *)v509 = 1;
            // *(int64_t *)(v509 + 8) = 1;
            // *v62 = 24;
            l.v510 = 0_i64;
            // *(int64_t *)v510 = 1;
            // *(int64_t *)(v510 + 8) = 1;
            // *(int64_t *)(v510 + 16) = v509;
            // *(int64_t *)(v229 + 800) = (int64_t)&g219;
            // *(int64_t *)(v229 + 808) = 42;
            // *v66 = 0;
            // *v85 = 0;
            // *(int64_t *)(v229 + 608) = 0;
            // *(int64_t *)(v229 + 624) = 0;
            // *(int64_t *)(v229 + 640) = 0;
            // *(int64_t *)(v229 + 656) = 0;
            // *(char *)(v229 + 875) = 0;
            // *(int64_t *)(v229 + 672) = 0;
            // *(int64_t *)(v229 + 688) = (int64_t)&g218;
            // *(int64_t *)(v229 + 696) = 31;
            // *(int64_t *)(v229 + 704) = 0;
            // *(int64_t *)(v229 + 816) = 8;
            // *(int64_t *)(v229 + 824) = 0;
            // *(int64_t *)(v229 + 720) = v510;
            // *(int64_t *)(v229 + 728) = (int64_t)&g348;
            // *(int64_t *)(v229 + 736) = 0;
            // *(int64_t *)(v229 + 752) = 0;
            // *(int64_t *)(v229 + 768) = 0;
            // *(int64_t *)(v229 + 784) = 0;
            // *(int64_t *)(v229 + 832) = 8;
            // *(int64_t *)(v229 + 840) = 0;
            // *(int32_t *)(v229 + 871) = (int32_t)&g1;
            // *v62 = 20;
            // function_dd3c6f(v508, &g163, 20, (int64_t)&g218);
            l.v511 = 0_i64;
            l.v512 = 0_i64;
            // function_1319e80(v507, v66, v511, v512);
            l.v513 = 0_i64;
            // function_3f795d(v513, v511, v511, v512);
            l.v502 = l.v512;
            l.v503 = l.v511;
            l.v504 = l.v511;
            l.v501 = l.v507;
            return Some(154);
        }
        153 => {
            // *v62 = 43;
            l.v514 = l.v183;
            // function_13144b0(v514, v500, (char *)&g259, 43);
            // function_13120b0(v514, v500);
            // *(char *)(v229 + 332) = 1;
            l.v515 = (0_i64 as i32);
            l.v516 = 0_i64;
            // function_130e130(v516, v515);
            // *v62 = 41;
            // function_13144b0(v136, v516, (char *)&g220, 41);
            // *v62 = 18;
            l.v517 = l.v154;
            // function_dd3c6f(v517, &g221, 18, 41);
            // function_cf5b55(v66, v517);
            l.v502 = 41_i64;
            l.v503 = 18_i64;
            l.v504 = l.v154;
            l.v501 = l.v516;
            return Some(154);
        }
        154 => {
            l.v518 = l.v501;
            l.v519 = l.v504;
            l.v520 = l.v503;
            l.v521 = l.v502;
            l.v522 = 0_i64;
            // function_13130d0(v518, v519, v520, v521);
            // function_cf3407((int64_t *)v183);
            // *v62 = 1;
            l.v497 = l.v521;
            l.v498 = l.v520;
            l.v499 = l.v519;
            l.v496 = l.v522;
            return Some(185);
        }
        155 => {
            l.v523 = 0_i64;
            l.v524 = 0_i64;
            l.v525 = 0_i64;
            l.v526 = (0_i64 as i8);
            l.v527 = 0_i64;
            l.v528 = 0_i64;
            return Some(if ((l.v526 as i64) != -1_i64) { 156 } else { 157 });
        }
        156 => {
            // *v62 = 11;
            l.v528 = 0_i64;
            return Some(157);
        }
        157 => {
            l.v529 = l.v528;
            l.v530 = 0_i64;
            l.v94 = (l.v229.wrapping_add(64_i64));
            // *v94 = (char)v530;
            // *v62 = 40;
            l.v531 = l.v262;
            // function_13144b0(v531, v527, (char *)&g258, 40);
            // function_13120b0(v531, v527);
            // *(char *)(v229 + (int64_t)&g484 + 60) = 1;
            l.v532 = (0_i64 as i32);
            l.v533 = 0_i64;
            // function_130e130(v533, v532);
            l.v161 = l.v154;
            // function_13144b0(v161, v533, (char *)&g214, 40);
            // function_13120b0(v161, v533);
            l.v174 = (l.v229.wrapping_add(156_i64));
            // *v174 = 1;
            l.v175 = (l.v229.wrapping_add(152_i64));
            l.v534 = (0_i64 as i32);
            l.v177 = (l.v229.wrapping_add(128_i64));
            l.v535 = 0_i64;
            // function_130e130(v535, v534);
            // *v62 = 4;
            // function_13144b0(v136, v535, (char *)&g42, 4);
            // *v62 = 47;
            l.v146 = l.v183;
            // function_1314cd0(v146, v66, &g164, 47);
            // function_cf3450(v146, (int64_t)&g301, 1);
            // *v62 = 4;
            // function_13144b0(v136, v535, (char *)&g42, 4);
            // *v62 = 45;
            // function_1314cd0(v146, v66, &g165, 45);
            // *v62 = 12;
            // function_dd3c6f(v136, &g166, 12, 45);
            // function_cf5b55(v146, v136);
            // *v62 = 4;
            // function_13144b0(v136, v535, (char *)&g42, 4);
            // *v62 = 49;
            // function_1314cd0(v146, v66, &g167, 49);
            // *v62 = 28;
            // function_dd3c6f(v136, &g168, 28, 49);
            // function_cf5b55(v146, v136);
            // function_13130d0(v535, v64, 28, 49);
            // function_cf3407(v155);
            l.v536 = (l.v229.wrapping_add(1096_i64));
            // *v62 = 33;
            l.v537 = (l.v229.wrapping_add(528_i64));
            // *v537 = v533;
            l.v538 = l.v536;
            // function_13144b0(v538, v533, (char *)&g215, 33);
            // function_13120b0(v538, v533);
            // *(char *)(v229 + 1156) = 1;
            l.v539 = (0_i64 as u32);
            l.v540 = (l.v539 as i64);
            l.v541 = 0_i64;
            // *v59 = v541;
            // function_130e130(v541, v539);
            l.v542 = 0_i64;
            // unsigned char v543 = *v94;
            // *v94 = v543 % 2;
            l.v544 = 0_i64;
            // *v62 = 5;
            l.v48 = 33_i64;
            l.v49 = 0_i64;
            l.v50 = l.v540;
            return Some(if (l.v544 != 0_i64) { 158 } else { 183 });
        }
        158 => {
            l.v60 = (l.v229.wrapping_add(24_i64));
            l.v90 = l.v260;
            l.v108 = (l.v229.wrapping_add(384_i64));
            l.v110 = (l.v229.wrapping_add(208_i64));
            l.v97 = l.v110;
            l.v99 = (l.v229.wrapping_add(224_i64));
            l.v100 = (l.v229.wrapping_add(400_i64));
            l.v102 = l.v110;
            l.v104 = l.v108;
            l.v116 = (l.v229.wrapping_add(256_i64));
            l.v120 = l.v266;
            l.v122 = (l.v229.wrapping_add(216_i64));
            l.v126 = (l.v229.wrapping_add(424_i64));
            l.v129 = (l.v229.wrapping_add(880_i64));
            l.v130 = l.v129;
            l.v138 = (l.v229.wrapping_add(1024_i64));
            l.v139 = l.v138;
            l.v140 = (l.v229.wrapping_add(1084_i64));
            l.v141 = (l.v229.wrapping_add(1080_i64));
            l.v143 = (l.v229.wrapping_add(1056_i64));
            l.v147 = l.v183;
            l.v148 = (l.v229.wrapping_add(332_i64));
            l.v149 = (l.v229.wrapping_add(328_i64));
            l.v151 = (l.v229.wrapping_add(304_i64));
            l.v158 = l.v259;
            l.v162 = (l.v229.wrapping_add(464_i64));
            l.v163 = l.v168;
            l.v164 = (l.v229.wrapping_add(456_i64));
            l.v170 = (l.v229.wrapping_add(888_i64));
            l.v172 = (l.v229.wrapping_add(896_i64));
            l.v204 = (l.v229.wrapping_add(288_i64));
            l.v210 = l.v138;
            l.v214 = (l.v229.wrapping_add(432_i64));
            l.v219 = (l.v229.wrapping_add(248_i64));
            l.v42 = 0_i64;
            l.v43 = l.v544;
            l.v44 = l.v540;
            l.v45 = l.v542;
            l.v46 = 0_i64;
            l.v47 = 33_i64;
            return Some(159);
        }
        159 => {
            return Some(if true { 160 } else { 182 });
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xd5df54 | source=crates/kr-screens/src/social/tournaments.rs:320 | blocks=160..187
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d5df54_part4(l: &mut LocalsD5DF54, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v51 = l.v47;
            l.v52 = l.v45;
            l.v53 = l.v43;
            l.v54 = l.v42;
            l.v55 = (0_i64 as i8);
            return Some(if ((l.v55 as i64) == 0_i64) { 162 } else { 164 });
        }
        162 => {
            l.v56 = l.v46;
            l.v57 = l.v44;
            l.v58 = 0_i64;
            // function_1314560(v58);
            l.v37 = l.v51;
            l.v35 = l.v56;
            l.v33 = l.v54;
            l.v31 = l.v52;
            l.v29 = l.v57;
            l.v27 = l.v53;
            return Some(10);
        }
        163 => {
            return Some(181);
        }
        164 => {
            // *v60 = v54;
            // *v61 = v53;
            // *v62 = 2;
            l.v63 = 0_i64;
            // function_cf6dcd(v64, v63);
            l.v65 = 0_i64;
            l.v67 = 0_i64;
            l.v69 = 0_i64;
            l.v70 = 0_i64;
            // *v71 = v70;
            l.v72 = 0_i64;
            l.v74 = 0_i64;
            l.v75 = 0_i64;
            l.v76 = 0_i64;
            // *v77 = v69;
            l.v78 = 0_i64;
            l.v79 = 0_i64;
            l.v80 = 1_i64;
            l.v81 = 0_i64;
            return Some(if (l.v78 != 0_i64) { 165 } else { 168 });
        }
        165 => {
            // function_cd7810(v66, v78 + 208, 1, 0);
            l.v82 = 0_i64;
            l.v79 = 0_i64;
            l.v80 = 1_i64;
            l.v81 = 0_i64;
            return Some(if (l.v82 != -1_i64) { 166 } else { 167 });
        }
        166 => {
            l.v83 = 0_i64;
            l.v84 = 0_i64;
            l.v79 = l.v82;
            l.v80 = l.v83;
            l.v81 = l.v84;
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v86 = l.v81;
            l.v87 = l.v80;
            l.v88 = l.v79;
            // *v89 = v87;
            // *v90 = v88;
            // *v62 = 8;
            l.v91 = 0_i64;
            l.v92 = 0_i64;
            l.v93 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 169 } else { 170 });
        }
        169 => {
            // *v97 = -1;
            l.v98 = 0_i64;
            // *v100 = v98;
            l.v101 = (0_i64 as i128);
            l.v103 = 0_i64;
            // *v104 = (int128_t)v103;
            // *v62 = -1;
            l.v95 = -1_i64;
            l.v96 = l.v88;
            return Some(171);
        }
        170 => {
            l.v105 = 0_i64;
            l.v106 = (l.v105.wrapping_add(104_i64));
            l.v107 = 0_i64;
            // *v62 = 4;
            // function_cfcb82(v108, v107, "namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustcp:Ipv4Ipv6...
            l.v109 = 0_i64;
            // function_cfcb82(v110, v109, (char *)&g310, 5);
            l.v111 = 0_i64;
            l.v95 = l.v111;
            l.v96 = 5_i64;
            return Some(171);
        }
        171 => {
            l.v112 = l.v96;
            l.v113 = l.v95;
            // *v114 = v113;
            l.v115 = 0_i64;
            // *v116 = v115;
            l.v117 = (0_i64 as i128);
            l.v118 = (0_i64 as i128);
            l.v119 = 0_i64;
            // *v120 = (int128_t)v119;
            l.v121 = 0_i64;
            // *v123 = v121;
            l.v124 = 0_i64;
            l.v125 = 0_i64;
            return Some(if (l.v125 == 0_i64) { 172 } else { 174 });
        }
        172 => {
            // *v126 = -1;
            return Some(15);
        }
        173 => {
            return Some(180);
        }
        174 => {
            l.v127 = 0_i64;
            return Some(if (l.v52 == 0_i64) { 175 } else { 177 });
        }
        175 => {
            // *v126 = -1;
            return Some(15);
        }
        176 => {
            return Some(179);
        }
        177 => {
            // function_cd54fd(v126, v127, v52, v118);
            return Some(15);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(159);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v545 = l.v50;
            l.v546 = l.v49;
            l.v547 = l.v48;
            l.v548 = 0_i64;
            // function_13130d0(v548, v545, v546, v547);
            // function_cf3407((int64_t *)v536);
            l.v549 = 0_i64;
            // function_13130d0(v549, v545, v546, v547);
            // function_cf3407((int64_t *)(v229 + 1168));
            l.v550 = 0_i64;
            l.v551 = 0_i64;
            // function_3f795d(v550, v551, v546, v547);
            l.v552 = 0_i64;
            l.v497 = l.v547;
            l.v498 = l.v546;
            l.v499 = l.v551;
            l.v496 = l.v552;
            return Some(185);
        }
        185 => {
            l.v553 = l.v496;
            l.v554 = l.v499;
            l.v555 = l.v498;
            l.v556 = l.v497;
            // function_cd6a53(v265);
            // function_d6021e(v274);
            l.v253 = (l.v553.wrapping_add(72_i64));
            l.v255 = l.v556;
            l.v257 = l.v555;
            l.v258 = l.v554;
            l.v254 = l.v553;
            return Some(111);
        }
        186 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xd5df54 | size=8765B | source=crates/kr-screens/src/social/tournaments.rs:320
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d5df54(a1: i64, a2: i64) -> i64 {
    let mut l = LocalsD5DF54 {
        a1,
        a2,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i128,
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
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i128,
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
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i128,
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
        v142: 0_i32,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_u32,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i32,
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
        v166: 0_i128,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i128,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i32,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i32,
        v186: 0_i32,
        v187: 0_i64,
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
        v198: 0_i128,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i32,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i128,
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
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_u64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_u64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i128,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i128,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_u64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i128,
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
        v289: 0_u64,
        v29: 0_i64,
        v290: 0_u64,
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
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i32,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_u32,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i32,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_u64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_u64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i128,
        v342: 0_i128,
        v343: 0_i128,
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
        v358: 0_u64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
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
        v378: 0_i8,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_u64,
        v406: 0_u64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: false,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_u32,
        v434: 0_i64,
        v435: 0_u64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i32,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i128,
        v448: 0_i128,
        v449: 0_i128,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_u32,
        v457: 0_i64,
        v458: 0_u64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i128,
        v463: 0_i128,
        v464: 0_i128,
        v465: 0_i64,
        v466: 0_i32,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i32,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_u64,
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
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_u64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i32,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i32,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i8,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i32,
        v533: 0_i64,
        v534: 0_i32,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_u32,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i8,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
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
        v7: 0_i32,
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
        v9: 0_i32,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i8,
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
            0 => sub_d5df54_part0(&mut l, _pc),
            1 => sub_d5df54_part1(&mut l, _pc),
            2 => sub_d5df54_part2(&mut l, _pc),
            3 => sub_d5df54_part3(&mut l, _pc),
            4 => sub_d5df54_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xd606e7 | size=1760B | source=crates/kr-screens/src/social/tournaments.rs:336
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d606e7(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: i64 = 0_i64;
    let mut v104: i64 = 0_i64;
    let mut v105: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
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
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i128 = 0_i128;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i64 = 0_i64;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i128 = 0_i128;
    let mut v85: i128 = 0_i128;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i128 = 0_i128;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labd60d4c,
        Labd6087f,
        Labd60cba,
        Labd60cc4,
        Labd60cad,
        Labd60db0,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = (0_i64 as i128);
                if (0_i64 != 0_i64) {
                    // function_cfd355(a3, a4);
                    return 0_i64;
                }
                v4 = 0_i64;
                v6 = (0_i64 as i128);
                // __asm_movdqa_102(v6);
                v7 = (a3.wrapping_add(9_i64));
                if (a3 == -1_i64) {
                    // unsigned char v15 = *(char *)(a3 + 8);
                    if (0_i64 == -1_i64) {
                        v16 = 0_i64;
                        v11 = 0_i64;
                        v14 = ((v6 as i64) as i128);
                        v9 = -1_i64;
                        { _block = CfgBlock::Labd6087f; continue; }
                    } else {
                        v17 = 0_i64;
                        v12 = 0_i64;
                        v18 = (0_i64 as i128);
                        v19 = (0_i64 as i128);
                        // __asm_movdqu_103(v18);
                        // __asm_movups_97(v13, v19);
                        v20 = 0_i64;
                        if (v20 == 0_i64) {
                            // function_cd6a26(v17);
                            v8 = -1_i64;
                            { _block = CfgBlock::Labd60d4c; continue; }
                        } else {
                            if (0_i64 != 4_i64) {
                                // function_cd6a26(v17);
                                v8 = -1_i64;
                                { _block = CfgBlock::Labd60d4c; continue; }
                            } else {
                                // function_edd251((int64_t)&v16, v20 + 8);
                                // function_cd6a26(v17);
                                v11 = 0_i64;
                                v14 = ((v18 as i64) as i128);
                                v9 = v17;
                                { _block = CfgBlock::Labd6087f; continue; }
                            }
                        }
                    }
                } else {
                    v12 = a3;
                    v21 = (0_i64 as i128);
                    v22 = (0_i64 as i128);
                    // __asm_movdqu_103(v21);
                    // __asm_movups_97(v13, v22);
                    if (0_i64 != 0_i64) {
                        v23 = 0_i64;
                        v10 = 0_i64;
                        // function_176e864(&g52, &v23, 1, &v10);
                    }
                    // function_cdc6bd(&v12);
                    v8 = a3;
                    { _block = CfgBlock::Labd60d4c; continue; }
                }
                _block = CfgBlock::Labd60d4c;
                continue;
            }
            CfgBlock::Labd60d4c => {
                // function_d60e6c(v4 + 320);
                // free((int64_t *)v8);
                return 0_i64;
                _block = CfgBlock::Labd6087f;
                continue;
            }
            CfgBlock::Labd6087f => {
                v24 = 0_i64;
                if (v24 == 0_i64) {
                    v25 = -1_i64;
                } else {
                    // function_cd54fd(&v25, v24, v9, v14);
                }
                v26 = (v4.wrapping_add(16_i64));
                v27 = 0_i64;
                v28 = v27;
                if (v11 != 0_i64) {
                    v29 = (v4.wrapping_add(240_i64));
                    v30 = (v4.wrapping_add(224_i64));
                    v31 = v30;
                    v32 = (v4.wrapping_sub(8_i64));
                    v33 = (v4.wrapping_add(176_i64));
                    v34 = (v4.wrapping_add(192_i64));
                    v35 = (v4.wrapping_add(440_i64));
                    v36 = v33;
                    v37 = (v4.wrapping_add(368_i64));
                    v38 = (v4.wrapping_add(144_i64));
                    v39 = 0_i64;
                    v40 = (v4.wrapping_add(464_i64));
                    v41 = (v4.wrapping_add(232_i64));
                    v42 = v38;
                    v43 = 0_i64;
                    v45 = 0_i64;
                    v46 = v27;
                    v47 = (0_i64 as i128);
                    v48 = (v27.wrapping_add(16_i64));
                    // *v29 = (int128_t)__asm_movaps(__asm_movups(*v48));
                    // *v31 = (int128_t)__asm_movaps(v47);
                    // *v32 = 2;
                    v49 = 0_i64;
                    v50 = 0_i64;
                    v51 = v45;
                    v52 = v11;
                    if (0_i64 != 0_i64) {
                        // *(char *)(v4 + 15) = 1;
                        // function_cd7810(&v10, v4 + 296, v27, v45);
                        if (0_i64 == -1_i64) {
                            // *v32 = 4;
                            // function_ef6286(v38, function_177ccd0((int64_t *)"namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustcp:Ipv4Ipv6UnitBoolUtf8ZeroGuidRGBALumaYCCKCMYKBGRAARGB", 4, v30, v45));
                            // *(char *)v33 = 0;
                            // function_cebbd7(v37, v38, v39);
                            v55 = ((v47 as i64) as i128);
                            v53 = v45;
                        } else {
                            // *(int64_t *)(v4 + 456) = *(int64_t *)v34;
                            // __asm_movups_97(*(int128_t *)v35, __asm_movups(*v36));
                            // *(char *)v37 = 3;
                            v54 = (0_i64 as i128);
                            // __asm_movups_97(*(int128_t *)(v4 + 384), __asm_movups(*(int128_t *)(v4 + 448)));
                            // __asm_movups_97(*(int128_t *)(v4 + 369), v54);
                            v55 = ((v54 as i64) as i128);
                            v53 = v35;
                        }
                        if (0_i64 != 5_i64) {
                            // function_cd6a26(v37);
                            v51 = v53;
                            v52 = v11;
                        } else {
                            // *v32 = 8;
                            // function_cd54fd((int64_t *)v40, (int64_t)&g35, 8, v55);
                            // *(int16_t *)v33 = 257;
                            // function_eadb57(v38, v41, v40, &v10);
                            // function_cd7806(v42);
                            // *v32 = 4;
                            // function_cd54fd(v42, (int64_t)"namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustcp:Ipv4Ipv6UnitBoolUtf8ZeroGuidRGBALumaYCCKCMYKBGRAARGB", 4, v55);
                            // function_eadb57(v39, v41, v38, (int64_t *)v37);
                            // function_cd7806(&v10);
                            v51 = v37;
                            v52 = 0_i64;
                        }
                    }
                    v56 = v52;
                    v57 = v51;
                    v58 = (0_i64 as i128);
                    v59 = (0_i64 as i128);
                    // *(int128_t *)v34 = (int128_t)__asm_movaps(v59);
                    // *v36 = (int128_t)__asm_movdqa_102(v58);
                    // __asm_movups_97(*v48, v59);
                    // *v46 = (int128_t)__asm_movdqu_103(v58);
                    // v43 += 32;
                    v60 = 0_i64;
                    v28 = v60;
                    while (v56 != v43) {
                        v45 = v57;
                        v61 = v56;
                        v62 = v60;
                        v46 = v62;
                        v47 = (0_i64 as i128);
                        v48 = (v62.wrapping_add(16_i64));
                        // *v29 = (int128_t)__asm_movaps(__asm_movups(*v48));
                        // *v31 = (int128_t)__asm_movaps(v47);
                        // *v32 = 2;
                        v49 = 0_i64;
                        v50 = 0_i64;
                        v51 = v45;
                        v52 = v61;
                        if (0_i64 != 0_i64) {
                            // *(char *)(v4 + 15) = 1;
                            // function_cd7810(&v10, v4 + 296, v62, v45);
                            if (0_i64 == -1_i64) {
                                // *v32 = 4;
                                // function_ef6286(v38, function_177ccd0((int64_t *)"namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustcp:Ipv4Ipv6UnitBoolUtf8ZeroGuidRGBALumaYCCKCMYKBGRAARGB", 4, v30, v45));
                                // *(char *)v33 = 0;
                                // function_cebbd7(v37, v38, v39);
                                v55 = ((v47 as i64) as i128);
                                v53 = v45;
                            } else {
                                // *(int64_t *)(v4 + 456) = *(int64_t *)v34;
                                // __asm_movups_97(*(int128_t *)v35, __asm_movups(*v36));
                                // *(char *)v37 = 3;
                                v54 = (0_i64 as i128);
                                // __asm_movups_97(*(int128_t *)(v4 + 384), __asm_movups(*(int128_t *)(v4 + 448)));
                                // __asm_movups_97(*(int128_t *)(v4 + 369), v54);
                                v55 = ((v54 as i64) as i128);
                                v53 = v35;
                            }
                            if (0_i64 != 5_i64) {
                                // function_cd6a26(v37);
                                v51 = v53;
                                v52 = v61;
                            } else {
                                // *v32 = 8;
                                // function_cd54fd((int64_t *)v40, (int64_t)&g35, 8, v55);
                                // *(int16_t *)v33 = 257;
                                // function_eadb57(v38, v41, v40, &v10);
                                // function_cd7806(v42);
                                // *v32 = 4;
                                // function_cd54fd(v42, (int64_t)"namebitstypebodyAUTHDATAipv4ipv6dir=UnixIbusarg0argsDictAuthDatafromTaskFileNoneSomeDBusPingZBustcp:Ipv4Ipv6UnitBoolUtf8ZeroGuidRGBALumaYCCKCMYKBGRAARGB", 4, v55);
                                // function_eadb57(v39, v41, v38, (int64_t *)v37);
                                // function_cd7806(&v10);
                                v51 = v37;
                                v52 = 0_i64;
                            }
                        }
                        v56 = v52;
                        v57 = v51;
                        v58 = (0_i64 as i128);
                        v59 = (0_i64 as i128);
                        // *(int128_t *)v34 = (int128_t)__asm_movaps(v59);
                        // *v36 = (int128_t)__asm_movdqa_102(v58);
                        // __asm_movups_97(*v48, v59);
                        // *v46 = (int128_t)__asm_movdqu_103(v58);
                        // v43 += 32;
                        v60 = 0_i64;
                        v28 = v60;
                    }
                }
                v63 = (v4.wrapping_add(32_i64));
                // *(int64_t *)(v4 + 40) = *(int64_t *)(v4 + 264);
                // function_ee9926(v63);
                v64 = 0_i64;
                v65 = 0_i64;
                v66 = (v4.wrapping_add(120_i64));
                // *(int64_t *)v66 = *(int64_t *)(v4 + 272);
                v67 = (v4.wrapping_add(128_i64));
                // *v67 = v64;
                v68 = (v4.wrapping_add(136_i64));
                // *v68 = v65;
                // function_ee9974(v63);
                v69 = 0_i64;
                v70 = 0_i64;
                if (0_i64 != -1_i64) {
                    v70 = 0_i64;
                }
                v71 = (v4.wrapping_add(24_i64));
                v72 = (v4.wrapping_add(400_i64));
                // function_ef6286(v72, v70);
                v73 = v65;
                v74 = v70;
                if (0_i64 == -1_i64) {
                    { _block = CfgBlock::Labd60cba; continue; }
                } else {
                    if (0_i64 != 0_i64) {
                        { _block = CfgBlock::Labd60cad; continue; }
                    } else {
                        if (v28 == 0_i64) {
                            { _block = CfgBlock::Labd60cad; continue; }
                        } else {
                            v75 = (v65.wrapping_sub(1_i64));
                            // *v68 = v75;
                            v76 = 0_i64;
                            v77 = (0_i64 as i128);
                            v78 = (0_i64 as i128);
                            v79 = 0_i64;
                            v80 = v63;
                            // *v80 = (int128_t)v79;
                            v81 = 0_i64;
                            v82 = (v4.wrapping_add(48_i64));
                            // *v82 = (int128_t)v81;
                            v83 = v63;
                            // function_cd7806(v83);
                            v84 = (0_i64 as i128);
                            v85 = (0_i64 as i128);
                            v86 = 0_i64;
                            v87 = (v4.wrapping_add(144_i64));
                            v88 = v87;
                            // *v88 = (int128_t)v86;
                            v89 = 0_i64;
                            v90 = (v4.wrapping_add(160_i64));
                            // *v90 = (int128_t)v89;
                            if (0_i64 == 5_i64) {
                                v91 = (v4.wrapping_add(224_i64));
                                // *(int64_t *)(v4 - 8) = 8;
                                // function_cd54fd((int64_t *)v91, (int64_t)&g35, 8, v84);
                                // *(int16_t *)v63 = 257;
                                v92 = (v4.wrapping_add(176_i64));
                                // function_eadb57(v92, v4 + 152, v91, v83);
                                // function_cd7806((int64_t *)v92);
                            }
                            v93 = (0_i64 as i128);
                            // *v82 = (int128_t)__asm_movaps(__asm_movaps_98(*v90));
                            // *v80 = (int128_t)__asm_movdqa_102(v93);
                            // function_d4dcdb(v66);
                            // *v26 = *v67;
                            v73 = 0_i64;
                            v74 = v63;
                            { _block = CfgBlock::Labd60cba; continue; }
                        }
                    }
                }
                _block = CfgBlock::Labd60cba;
                continue;
            }
            CfgBlock::Labd60cba => {
                v94 = v74;
                v95 = 0_i64;
                if (v73 >= 2_i64) {
                    v96 = v73;
                    if (v73 >= 21_i64) {
                        { _block = CfgBlock::Labd60db0; continue; }
                    } else {
                        v97 = 0_i64;
                        // *(int64_t *)(v4 - 8) = 32;
                        v98 = 0_i64;
                        v94 = v74;
                        v95 = v98;
                        v99 = 32_i64;
                        if (v97 != 32_i64) {
                            v100 = 0_i64;
                            v101 = (v100.wrapping_add(v99));
                            // function_d60e8b(v100, v101);
                            v102 = (v99.wrapping_add(32_i64));
                            v94 = v101;
                            v95 = v98;
                            v99 = v102;
                            while (v97 != v102) {
                                v100 = 0_i64;
                                v101 = (v100.wrapping_add(v99));
                                // function_d60e8b(v100, v101);
                                v102 = (v99.wrapping_add(32_i64));
                                v94 = v101;
                                v95 = v98;
                                v99 = v102;
                            }
                        }
                        { _block = CfgBlock::Labd60cc4; continue; }
                    }
                } else {
                    { _block = CfgBlock::Labd60cc4; continue; }
                }
                _block = CfgBlock::Labd60cc4;
                continue;
            }
            CfgBlock::Labd60cc4 => {
                v103 = 0_i64;
                v104 = (v103.wrapping_add(16_i64));
                if (0_i64 != 0_i64) {
                    // function_1726d0((char (**)[42])&g437, v94);
                    v96 = v103;
                    { _block = CfgBlock::Labd60db0; continue; }
                } else {
                    // *v104 = -1;
                    v105 = (v103.wrapping_add(24_i64));
                    // function_d0faa4(v105);
                    // *(int64_t *)(v103 + 40) = *v68;
                    // *(int128_t *)v105 = (int128_t)__asm_movdqu_103(__asm_movdqu(*(int128_t *)v66));
                    // *v104 = *v104 + 1;
                    // __writefsbyte(-1912, 1);
                    // *(int64_t *)(v4 - 8) = 1;
                    // function_d00bd6(*(int64_t *)(v4 + 328), 1);
                    // __writefsbyte(-1912, 1);
                    // function_cf5237(*(int64_t *)(v4 + 296), *(int64_t *)(v4 + 304));
                    // function_cf5237(*(int64_t *)(v4 + 344), *(int64_t *)(v4 + 352));
                    v8 = v95;
                    { _block = CfgBlock::Labd60d4c; continue; }
                }
                _block = CfgBlock::Labd60cad;
                continue;
            }
            CfgBlock::Labd60cad => {
                // function_cd6a26(v72);
                v73 = v65;
                v74 = v70;
                { _block = CfgBlock::Labd60cba; continue; }
                _block = CfgBlock::Labd60db0;
                continue;
            }
            CfgBlock::Labd60db0 => {
                // function_d60dc7(*v26, v96);
                v94 = v96;
                v95 = 0_i64;
                { _block = CfgBlock::Labd60cc4; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xcfd4a8 | size=1332B | source=crates/kr-screens/src/social/tournaments.rs:656
// attributed_module=kr_screens::social::tournaments | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/tournaments.rs:656 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cfd4a8(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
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
    let mut v40: i128 = 0_i128;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v1 = a2;
    v2 = (v1.wrapping_add(16_i64));
    v3 = 0_i64;
    if (v3 == 0_i64) {
        // function_d1f313(a4);
        return 0_i64;
    }
    v4 = 0_i64;
    v5 = v4;
    v6 = 0_i64;
    // __asm_rep_movsb_memcpy((char *)&v7, (char *)(v4 + 8), 360);
    // memmove(v5, (int64_t *)(v4 + 368), 368 * (int32_t)v3 - 368);
    v8 = (v3.wrapping_sub(1_i64));
    // *v2 = v8;
    if (v6 == 2_i64) {
        panic!("slice index out of bounds");
    }
    v9 = v6;
    // __asm_rep_movsb_memcpy((char *)&v10, (char *)&v7, 360);
    if (0_i64 == 0_i64) {
        // function_cf5215(v15, v15, (int64_t *)"classSamplercomparisonAccelerationStructurevertex_returnBindingArrayVertexComputeRayGenerationAnyHitClosestHitbuckets are not empty, at least one BGL has not been unregisteredBuiltIninterpolationblend_srcper_primitiveFailed to lock surface acquire semaphoreFailed to lock surface present semaphoresMutexXlibDisplayHandledisplayscreenSwapchainAcquireSemaphoreacquireshould_wait_for_acquireSwapchainPresentSemaphorespresentpresent_indexframe_indexAllStencilOnlyDepthOnlyPlane0Plane1Plane2LayoutErrorWaylandDisplayHandleBiTriNotInitializedBadAccessBadAttributeBadContextBadConfigBadCurrentSurfaceBadDisplayBadSurfaceBadParameterBadNativePixmapBadNativeWindowContextLostDeviceEightSixteenNativeSurfaceTextureMetadataacquire_semaphorespresent_semaphoreslibEGL.so.1libEGL.sounable to open libEGLEGL_EXT_platform_x11EGL_ANGLE_platform_anglefailed to get Angle displayfailed to get X11 displayEGL_EXT_platform_xcbfailed to get XCB displayEGL_EXT_platform_waylandfailed to get Wayland displayEGL_MESA_platform_surfacelessFailed to get EGL 1.5 for surfacelessfailed to get MESA surfaceless displayEGL_KHR_debugeglDebugMessageControlKHREGL1_0EGL1_1EGL1_2EGL1_3EGL1_4EGL1_5Naga shaderincompatible window kindOutOfMemoryUnexpectedPrivateWorkGroupUniformHandleImmediateTaskPayloadRayPayloadIncomingRayPayloadconnectionLibraryGlslScalarOut of memoryDevice is lostUnexpected error variant (driver implementation is at fault)CommandEncoderrawCommandBufferlabelInvalidArrayElementTypeInvalidStructMemberTypeNonPowerOfTwoWidthFromBytesUntilNulErrorcmd_bufferPrimitiveIndexinvariantViewIndexBaseInstanceBaseVertexClipDistancesCullDistanceInstanceIndexPointSizeVertexIndexDrawIndexFragDepthPointCoordFrontFacingBarycentricperspectiveSampleIndexSampleMaskGlobalInvocationIdLocalInvocationIdLocalInvocationIndexWorkGroupIdWorkGroupSizeNumWorkGroupsNumSubgroupsSubgroupIdSubgroupSizeSubgroupInvocationIdMeshTaskSizeCullPrimitivePointIndexLineIndicesTriangleIndicesVertexCountPrimitiveCountPrimitivesRayInvocationIdNumRayInvocationsInstanceCustomDataGeometryIndexWorldRayOriginWorldRayDirectionObjectRayOriginObjectRayDirectionRayTminRayTCurrentMaxObjectToWorldWorldToObjectHitKindwgpu_types::backendinternal error: entered unreachable code: the plane must be specified for multi-planar formatsWGPU_VALIDATIONWGPU_DISCARD_HAL_LABELSWGPU_ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTERWGPU_GPU_BASED_VALIDATIONWGPU_VALIDATION_INDIRECT_CALLWGPU_STRICT_WEBGPU_COMPLIANCEOPAQUENO_DUPLICATE_ANY_HIT_INVOCATIONMAP_WRITEINDEXVERTEXUNIFORMSTORAGE_READ_ONLYSTORAGE_READ_WRITEQUERY_RESOLVEACCELERATION_STRUCTURE_SCRATCHBOTTOM_LEVEL_ACCELERATION_STRUCTURE_INPUTTOP_LEVEL_ACCELERATION_STRUCTURE_INPUTACCELERATION_STRUCTURE_QUERYINCLUSIVEEXCLUSIVESTORAGEBLAS_INPUTTLAS_INPUTCOMPUTE_SHADERSFRAGMENT_WRITABLE_STORAGEINDIRECT_EXECUTIONBASE_VERTEXREAD_ONLY_DEPTH_STENCILNON_POWER_OF_TWO_MIPMAPPED_TEXTURESCUBE_ARRAY_TEXTURESCOMPARISON_SAMPLERSINDEPENDENT_BLENDVERTEX_STORAGEANISOTROPIC_FILTERINGMULTISAMPLED_SHADINGDEPTH_TEXTURE_AND_BUFFER_COPIESWEBGPU_TEXTURE_FORMAT_SUPPORTBUFFER_BINDINGS_NOT_16_BYTE_ALIGNEDUNRESTRICTED_INDEX_BUFFERFULL_DRAW_INDEX_UINT32VIEW_FORMATSUNRESTRICTED_EXTERNAL_TEXTURE_COPIESSURFACE_VIEW_FORMATSNONBLOCKING_QUERY_RESOLVESHADER_F16_IN_F32MSL2_1TEXTURE_COMPRESSIONCOMPUTEVERTEX_FRAGMENTRAY_GENERATIONANY_HITCLOSEST_HITEXTENDED_SRGB_LINEARDISPLAY_P3BT2100_PQBT2100_HLGEXTENDED_SRGBEXTENDED_DISPLAY_P3UNINITIALIZEDPRESENTCOLOR_TARGETDEPTH_STENCIL_READDEPTH_STENCIL_WRITESTORAGE_WRITE_ONLYSTORAGE_ATOMICTRANSIENTCOMPLEXUNKNOWNTEXTURE_BINDINGSTORAGE_BINDINGRENDER_ATTACHMENTTRANSIENT_ATTACHMENTSHADER_FLOAT32_ATOMICTEXTURE_FORMAT_16BIT_NORMTEXTURE_COMPRESSION_ASTC_HDRTEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURESPIPELINE_STATISTICS_QUERYTIMESTAMP_QUERY_INSIDE_ENCODERSTIMESTAMP_QUERY_INSIDE_PASSESMAPPABLE_PRIMARY_BUFFERSTEXTURE_BINDING_ARRAYBUFFER_BINDING_ARRAYSTORAGE_RESOURCE_BINDING_ARRAYSAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXINGSTORAGE_TEXTURE_ARRAY_NON_UNIFORM_INDEXINGPARTIALLY_BOUND_BINDING_ARRAYMULTI_DRAW_INDIRECT_COUNTADDRESS_MODE_CLAMP_TO_ZEROADDRESS_MODE_CLAMP_TO_BORDERPOLYGON_MODE_LINEPOLYGON_MODE_POINTCONSERVATIVE_RASTERIZATIONVERTEX_WRITABLE_STORAGECLEAR_TEXTUREMULTIVIEWVERTEX_ATTRIBUTE_64BITTEXTURE_ATOMICTEXTURE_FORMAT_NV12TEXTURE_FORMAT_P010EXPERIMENTAL_RAY_QUERYSHADER_F64SHADER_I16SHADER_EARLY_DEPTH_TESTSHADER_INT64SUBGROUP_VERTEXPIPELINE_CACHESHADER_INT64_ATOMIC_MIN_MAXSHADER_INT64_ATOMIC_ALL_OPSVULKAN_GOOGLE_DISPLAY_TIMINGVULKAN_EXTERNAL_MEMORY_WIN32VULKAN_EXTERNAL_MEMORY_FDVULKAN_EXTERNAL_MEMORY_DMA_BUFTEXTURE_INT64_ATOMICUNIFORM_BUFFER_BINDING_ARRAYSEXPERIMENTAL_MESH_SHADEREXPERIMENTAL_RAY_HIT_VERTEX_RETURNEXPERIMENTAL_MESH_SHADER_MULTIVIEWEXTENDED_ACCELERATION_STRUCTURE_VERTEX_FORMATSPASSTHROUGH_SHADERSSHADER_BARYCENTRICSSELECTIVE_MULTIVIEWEXPERIMENTAL_MESH_SHADER_POINTSMULTISAMPLE_ARRAYEXPERIMENTAL_COOPERATIVE_MATRIXSHADER_PER_VERTEXSHADER_DRAW_INDEXACCELERATION_STRUCTURE_BINDING_ARRAYMEMORY_DECORATION_COHERENTMEMORY_DECORATION_VOLATILEEXPERIMENTAL_RAY_TRACING_PIPELINESDEPTH_CLIP_CONTROLDEPTH32FLOAT_STENCIL8TEXTURE_COMPRESSION_BCTEXTURE_COMPRESSION_ETC2TEXTURE_COMPRESSION_ASTCTEXTURE_COMPRESSION_ASTC_SLICED_3DTIMESTAMP_QUERYINDIRECT_FIRST_INSTANCESHADER_F16RG11B10UFLOAT_RENDERABLEBGRA8UNORM_STORAGEFLOAT32_FILTERABLEFLOAT32_BLENDABLEDUAL_SOURCE_BLENDINGCLIP_DISTANCESIMMEDIATESPRIMITIVE_INDEXno valid backend strings found!vulkand3d12metalmtlopenglglwebgpuWGPU_GL_DEBUG_FNSforceenabledforce_enabledenabledWGPU_DX12_AGILITY_SDK_REQUIREWGPU_DX12_AGILITY_SDK_PATHWGPU_DX12_AGILITY_SDK_VERSIONWGPU_NOOP_BACKENDWGPU_DX12_PRESENTATION_SYSTEMdxgifromvisualvisualdxgifromhwndWGPU_DX12_COMPILERWGPU_DX12_USE_FRAME_LATENCY_WAITABLE_OBJECTWGPU_GLES_MINOR_VERSIONautomaticWGPU_GL_FENCE_BEHAVIORnormalautofinishNo suitable graphics adapter found; , not requestedsupport not compiled indrivers/libraries could not be loadednot explicitly enabledhad no fallback adaptersnot compatible with provided surfacefound no adaptersWGPU_ADAPTER_NAME not setB10x5B10x6B10x8B10x10B12x10B12x12", 5);
        v14 = (0_i64 as i128);
        v18 = (0_i64 as i128);
        // __asm_movups(v16, v18);
        v17 = ((v18 as i64) as i128);
        v11 = 0_i64;
        if (0_i64 == 0_i64) {
            // function_f01b77(&v13, a1, &v9, 0);
            v7 = a1;
            // function_cfda3a(&v14, a1, &v13);
            return 0_i64;
        }
    } else {
        v14 = (0_i64 as i128);
        v19 = (0_i64 as i128);
        // __asm_movups(v16, v19);
        v17 = ((v19 as i64) as i128);
        v11 = 0_i64;
    }
    v20 = ((v17 as i64) as i128);
    // function_cd7810(&v7, (int64_t)&v21);
    v22 = v7;
    // __asm_rep_movsb_memcpy((char *)&v7, (char *)&v9, 344);
    // __asm_rep_movsb_memcpy((char *)&v23, (char *)&v14, 72);
    v24 = 0_i64;
    v25 = 0_i64;
    // *v24 = v25 + 1;
    v26 = 0_i64;
    // __asm_rep_movsb_memcpy((char *)v26, (char *)&v7, 416);
    // function_cea3ff(function_ee5a44(a1 + 840, v25, v26, &g286), v26);
    v27 = 0_i64;
    // function_b56ba0();
    v28 = 0_i64;
    v29 = 0_i64;
    while (v29 == 0_i64) {
        v29 = 1_i64;
    }
    // g379 = v29 + 1;
    v30 = 0_i64;
    v31 = 0_i64;
    v32 = 0_i64;
    v33 = v28;
    v34 = 0_i64;
    // *v33 = v34 + 1;
    if (0_i64 != 1_i64) {
        if (v34 < 0_i64) {
            panic!("slice index out of bounds");
        }
        v37 = 0_i64;
        v38 = 0_i64;
        v39 = v38;
        // *v39 = 204;
        // *(int64_t *)(v38 + 8) = 0;
        // *(int64_t *)(v38 + 16) = (int64_t)&g318;
        // *(int64_t *)(v38 + 24) = 0;
        // *(int64_t *)(v38 + 32) = v28;
        // *(int64_t *)(v38 + 40) = v29;
        // *(int32_t *)(v38 + 48) = 0;
        // *(int64_t *)(v38 + 56) = v27;
        // *(int64_t *)(v38 + 64) = v26;
        // *(int64_t *)(v38 + 72) = v32;
        // *(int64_t *)(v38 + 80) = v31;
        // *(int64_t *)(v38 + 88) = v30;
        // *(char *)(v38 + 120) = 0;
        // *(int64_t *)(v38 + (int64_t)&g556) = v25;
        // *(char *)(v38 + (int64_t)&g92) = 0;
        // *(int64_t *)(v38 + (int64_t)&g94) = 0;
        v40 = (0_i64 as i128);
        // __asm_movups(*(int128_t *)(v38 + (int64_t)&g93), v40);
        // *(int64_t *)(v38 + (int64_t)&g95) = v37;
        // *(int64_t *)(v38 + (int64_t)&g96) = v34;
        v41 = 0_i64;
        v35 = v39;
        v36 = v38;
        if (v41 != 0_i64) {
            // function_19d4920(v28, v41);
            v35 = v39;
            v36 = v38;
        }
    } else {
        if (v34 < 0_i64) {
            panic!("slice index out of bounds");
        }
        v42 = 0_i64;
        v43 = 0_i64;
        v44 = v43;
        // *v44 = 204;
        // *(int64_t *)(v43 + 8) = 0;
        // *(int64_t *)(v43 + 16) = (int64_t)&g319;
        // *(int64_t *)(v43 + 24) = 0;
        // *(int64_t *)(v43 + 32) = v28;
        // *(int64_t *)(v43 + 40) = v29;
        // *(int32_t *)(v43 + 48) = 0;
        // *(int64_t *)(v43 + 56) = v27;
        // *(int64_t *)(v43 + 64) = v26;
        // *(int64_t *)(v43 + 72) = v32;
        // *(int64_t *)(v43 + 80) = v31;
        // *(int64_t *)(v43 + 88) = v30;
        // *(char *)(v43 + 120) = 0;
        // *(int64_t *)(v43 + (int64_t)&g556) = v25;
        // *(char *)(v43 + (int64_t)&g92) = 0;
        // *(int64_t *)(v43 + (int64_t)&g94) = 0;
        v45 = (0_i64 as i128);
        // __asm_movups(*(int128_t *)(v43 + (int64_t)&g93), v45);
        // *(int64_t *)(v43 + (int64_t)&g95) = v42;
        // *(int64_t *)(v43 + (int64_t)&g96) = v34;
        // function_19d2520(v28 + 128, function_15fc719(v28 + 496, v43, v43));
        v35 = v44;
        v36 = v43;
    }
    v46 = 0_i64;
    // *v35 = v46 == 204 ? 132 : v46;
    result = 204_i64;
    if (v46 != 204_i64) {
        result = 0_i64;
    }
    return result;
    0_i64
}

// evidence=retdec-exact | addr=0xcfb53b | size=607B | source=crates/kr-screens/src/social/tournaments.rs:780
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cfb53b(a1: i64, a2: i64, a3: u64, a4: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: bool = false;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labcfb63b,
        Labcfb651,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = (0_i64 as i128);
                if (0_i64 != 0_i64) {
                    // function_cfd355(a3, a4);
                    return 0_i64;
                }
                v2 = ((a3 as i64).wrapping_add(8_i64));
                v3 = (0_i64 as i128);
                v4 = ((a3 as i64).wrapping_add(24_i64));
                v5 = (0_i64 as i128);
                if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (a3 as i64).wrapping_rem(_d) } }) == 0_i64) {
                    // __asm_movaps(v5);
                    v7 = (0_i64 as i128);
                    // function_efca63((int64_t *)&v9, (int64_t *)&v7);
                    // function_cd6a26((int64_t)&v7);
                    { _block = CfgBlock::Labcfb63b; continue; }
                } else {
                    v10 = (0_i64 as i128);
                    // __asm_movaps(v5);
                    if ((v10 as i64) == -1_i64) {
                        { _block = CfgBlock::Labcfb63b; continue; }
                    } else {
                        v12 = (0_i64 as i128);
                        v13 = (0_i64 as i128);
                        v7 = (0_i64 as i128);
                        v14 = 0_i64;
                        v16 = 0_i64;
                        v17 = 0_i64;
                        // function_cd54fd((int64_t *)&v8, v17, v16);
                        // function_cd545e((int64_t *)&v7);
                        v6 = v16;
                        v11 = (0_i64 != 0_i64);
                        { _block = CfgBlock::Labcfb651; continue; }
                    }
                }
                _block = CfgBlock::Labcfb63b;
                continue;
            }
            CfgBlock::Labcfb63b => {
                // __asm_movups(0, __asm_movups_97(0));
                v6 = (a3 as i64);
                v19 = (v18 as i64);
                v11 = (1_i64 != 0_i64);
                { _block = CfgBlock::Labcfb651; continue; }
                _block = CfgBlock::Labcfb651;
                continue;
            }
            CfgBlock::Labcfb651 => {
                v20 = 0_i64;
                v22 = (v21 as i64);
                // __asm_movdqa(__asm_movdqu(*(int128_t *)&v23));
                if ((v11 as i64) != 0_i64) {
                    // function_efcb4f(a2, v22, v19, &g211, 18);
                    v7 = (0_i64 as i128);
                    v26 = 0_i64;
                    v27 = 0_i64;
                    // function_ef8e70(v26, v27, "tournament_rewards_claim_success.frvr-unlock-bp-screen__vip-textimg.frvr-main-menu-trophies-icon./img/frvr-ui/ticket-outline.svg.frvr-lboard-end-screen__contentmenu_friends_invite_more_friends./img/lv-up-single-reward-bg.svg.shareable-end-screen__stats-duo.shareable-end-screen__space-div.frvr-bp-rewards-tab__row-titleslottie-bg-shine-loop--spin-wheel.store-market-timer__timer-outer.store-market-timer__timer-innersectioned-section__title--active.lean-end-screen__bottom-buttons.shareable-end-screen__xp-holderwindow.settings.tab.sound.mobilewindow.settings.tab.other.mobileseasonal-event-button-background.inspect-popup__character-holder.customization-screen__blue-blur.customization-screen__stat-text.store-currency-background-image.store-market-timer__info-holder.store-market-item__chatbot-text.sectioned-section__title-holderimg.ftue-overlay__highlight-hand.frvr-tournament-end-screen__bar.lean-end-screen__reward-premium.shareable-end-screen__popupable.frvr-bp-rewards-tab__col-number.class-selection__classes-holder0QqL4WfzFekBNWPZM9Pkjy5yhF6y0ZOPmarket-holder--seasonal-modifier.content-drop-popup__descriptionfrvr-daily-reward-screen--mobile.game-invite-notification__close.seasonal-event-popup-foreground.lean-end-screen__main-container.shareable-end-screen__container.paying-compensation-descriptionwindow.report.popup.reason.erroritem.unlock.origin.rewards.track.customization-screen__stack-row.frvr-settings-section.no-marginwindow.settings.complaint.mobile/img/frvr-ui/renders/free-kr.pngwindow.reward.spinTicketSubtitle.menu-friends-list__section-name./img/frvr-ui/info-checkmark.svg\t", 32, (int64_t *)&v7);
                    v7 = (19_i64 as i128);
                    // function_cea64c((int64_t *)&v7, v27, (int64_t)"tournament_rewards_claim_success.frvr-unlock-bp-screen__vip-textimg.frvr-main-menu-trophies-icon./img/frvr-ui/ticket-outline.svg.frvr-lboard-end-screen__contentmenu_friends_invite_more_friends./img/lv-up-single-reward-bg.svg.shareable-end-screen__stats-duo.shareable-end-screen__space-div.frvr-bp-rewards-tab__row-titleslottie-bg-shine-loop--spin-wheel.store-market-timer__timer-outer.store-market-timer__timer-innersectioned-section__title--active.lean-end-screen__bottom-buttons.shareable-end-screen__xp-holderwindow.settings.tab.sound.mobilewindow.settings.tab.other.mobileseasonal-event-button-background.inspect-popup__character-holder.customization-screen__blue-blur.customization-screen__stat-text.store-currency-background-image.store-market-timer__info-holder.store-market-item__chatbot-text.sectioned-section__title-holderimg.ftue-overlay__highlight-hand.frvr-tournament-end-screen__bar.lean-end-screen__reward-premium.shareable-end-screen__popupable.frvr-bp-rewards-tab__col-number.class-selection__classes-holder0QqL4WfzFekBNWPZM9Pkjy5yhF6y0ZOPmarket-holder--seasonal-modifier.content-drop-popup__descriptionfrvr-daily-reward-screen--mobile.game-invite-notification__close.seasonal-event-popup-foreground.lean-end-screen__main-container.shareable-end-screen__container.paying-compensation-descriptionwindow.report.popup.reason.erroritem.unlock.origin.rewards.track.customization-screen__stack-row.frvr-settings-section.no-marginwindow.settings.complaint.mobile/img/frvr-ui/renders/free-kr.pngwindow.reward.spinTicketSubtitle.menu-friends-list__section-name./img/frvr-ui/info-checkmark.svg\t");
                    v24 = 0_i64;
                    v25 = v27;
                } else {
                    v28 = (v8 as i64);
                    v10 = (v28 as i128);
                    v9 = (v22 as i128);
                    v29 = v6;
                    v30 = 0_i64;
                    v31 = v28;
                    v32 = v22;
                    if (0_i64 != 0_i64) {
                        v33 = v20;
                        v7 = (0_i64 as i128);
                        // function_176e864(&g167, &v33, 1, (int64_t *)&v7);
                        v29 = 1_i64;
                        v30 = 0_i64;
                        v31 = (v10 as i64);
                        v32 = (v9 as i64);
                    }
                    // function_3f795d(v31, v32, v29, v30);
                    v24 = v29;
                    v25 = v32;
                }
                // function_cea6c5(v20 + 80, v25, v24);
                // function_d1f313(*(int64_t *)(v20 + 40));
                // free((int64_t *)a3);
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}
