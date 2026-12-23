// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/store/core.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd002d0 | size=93B | source=crates/kr-screens/src/store/core.rs:138
// attributed_module=kr_screens::store::core | attr_crate=kr-screens | attr_source=crates/kr-screens/src/store/core.rs:138 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d002d0(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    v1 = 0_i64;
    v2 = (v1.wrapping_add(16_i64));
    v3 = 0_i64;
    result = v1;
    if (v3 == 0_i64) {
        result = 0_i64;
    }
    v4 = 0_i64;
    // __asm_rep_movsb_memcpy((char *)(v4 + 2048 * v3), (char *)a2, (int64_t)&g493);
    // *v2 = v3 + 1;
    // *(int64_t *)a3 = a3 + 1;
    return result;
    0_i64
}

// split-locals | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=268 | chunks=7
#[allow(dead_code)]
struct LocalsD834D4 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    result: i64,
    result2: i64,
    result3: i64,
    result4: i64,
    v1: i64,
    v10: i32,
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
    v11: i64,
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
    v129: i128,
    v13: u64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i128,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i128,
    v145: i64,
    v146: i64,
    v147: i64,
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
    v181: i128,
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
    v193: i64,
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
    v225: i128,
    v226: i128,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i128,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i128,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i128,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v245: i64,
    v246: i64,
    v247: i128,
    v248: i128,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i128,
    v253: i128,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i8,
    v26: i64,
    v260: i128,
    v261: i128,
    v262: i128,
    v263: i128,
    v264: i64,
    v265: i128,
    v266: i128,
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
    v281: i128,
    v282: i64,
    v283: i128,
    v284: i64,
    v285: i64,
    v286: i128,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i128,
    v293: i64,
    v294: u64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i128,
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
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: u32,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i128,
    v339: i64,
    v34: i64,
    v340: u64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i128,
    v349: i128,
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
    v393: i128,
    v394: i128,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i64,
    v400: i64,
    v401: i128,
    v402: i128,
    v403: u32,
    v404: i128,
    v405: i128,
    v406: u64,
    v407: u64,
    v408: i32,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i128,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i32,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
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
    v447: i8,
    v448: i64,
    v449: i64,
    v45: i64,
    v450: i64,
    v451: i128,
    v452: i128,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i64,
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
    v72: i128,
    v73: i128,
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
    v84: i128,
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
    v94: i128,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/7 | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d834d4_part0(l: &mut LocalsD834D4, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = 0_i64;
            // __asm_movsd_93(v3);
            l.v4 = (l.a1.wrapping_add(704_i64));
            // *v4 = *v4 + 1;
            // function_b68290();
            // *(int64_t *)(a1 + 712) = __asm_movsd_93(v3);
            l.v5 = 0_i64;
            // *(int128_t *)(a1 + 720) = (int128_t)v5;
            l.v6 = (l.a1.wrapping_add(184_i64));
            l.v7 = l.a3;
            l.v8 = l.a3;
            return Some(if (0_i64 == 0_i64) { 1 } else { 8 });
        }
        1 => {
            l.v9 = 0_i64;
            l.v10 = (0_i64 as i32);
            l.v11 = (-1_i64.wrapping_sub((l.v10 as i64)));
            l.v12 = l.v9;
            return Some(2);
        }
        2 => {
            return Some(if (0_i64 != 0_i64) { 3 } else { 7 });
        }
        3 => {
            l.v13 = (0_i64 as u64);
            // *(int64_t *)(v2 - 8) = 5;
            l.v14 = (0_i64.wrapping_sub(2_i64));
            return Some(if (l.v14 != 0_i64) { 4 } else { 6 });
        }
        4 => {
            l.v15 = 0_i64;
            // function_d359d1(a1, v15);
            l.v7 = l.v11;
            l.v8 = l.v15;
            return Some(32);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(2);
        }
        7 => {
            l.v7 = l.v11;
            l.v8 = 0_i64;
            return Some(8);
        }
        8 => {
            return Some(32);
        }
        9 => {
            return Some(10);
        }
        10 => {
            // *v31 = v436;
            l.v454 = l.v437;
            return Some(14);
        }
        11 => {
            return Some(12);
        }
        12 => {
            // *v31 = v429;
            l.v454 = 0_i64;
            return Some(14);
        }
        13 => {
            return Some(14);
        }
        14 => {
            // *(int64_t *)(v2 + (int64_t)&g552) = v454;
            // function_3b7aeb(v2 + (int64_t)&g551);
            l.v455 = 0_i64;
            l.v456 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            // *v31 = function_d8aca5(v455, *v378) & -256 | 1;
            return Some(16);
        }
        16 => {
            l.v390 = l.v456;
            l.v391 = l.v398;
            l.v392 = l.v455;
            l.v393 = ((l.v405 as i64) as i128);
            l.v367 = l.v389;
            l.v368 = l.v455;
            l.v369 = l.v456;
            return Some(if (l.v398 == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(248);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(198);
        }
        20 => {
            return Some(21);
        }
        21 => {
            // function_3f795d(v231, v239);
            l.v222 = l.v230;
            l.v223 = l.v238;
            l.v224 = l.v237;
            l.v225 = ((l.v236 as i64) as i128);
            l.v181 = ((l.v236 as i64) as i128);
            l.v182 = l.v238;
            return Some(if (l.v230 == l.v177) { 22 } else { 24 });
        }
        22 => {
            return Some(150);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(99);
        }
        25 => {
            return Some(26);
        }
        26 => {
            // *v154 = 1;
            // function_d32885(v187, 1);
            l.v263 = ((l.v248 as i64) as i128);
            l.v264 = l.v250;
            return Some(28);
        }
        27 => {
            return Some(28);
        }
        28 => {
            // function_cf5237(*v157, *v158);
            return Some(30);
        }
        29 => {
            return Some(30);
        }
        30 => {
            // function_cd7a91(*v184);
            l.v236 = ((l.v263 as i64) as i128);
            l.v237 = l.v264;
            l.v238 = 0_i64;
            l.v239 = l.v233;
            return Some(21);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v16 = 0_i64;
            l.v17 = (l.v2.wrapping_add(344_i64));
            // *v17 = a1 + 472;
            l.v18 = (l.v2.wrapping_add(160_i64));
            // *v18 = v6;
            l.v19 = (l.v2.wrapping_add(360_i64));
            // *v19 = a1 + 24;
            l.v20 = (l.v2.wrapping_add(224_i64));
            // *v20 = a1 + 232;
            l.v21 = (l.v2.wrapping_add(216_i64));
            // *(int64_t *)v21 = v8 + 232;
            l.v22 = 0_i64;
            l.v23 = (0_i64 as i128);
            l.v24 = (0_i64 as i128);
            // *(int128_t *)(v2 + 544) = (int128_t)__asm_movdqa_101(v24);
            l.v25 = 0_i64;
            l.v26 = (l.v2.wrapping_add(496_i64));
            // *(int128_t *)v26 = (int128_t)v25;
            l.v27 = (l.v2.wrapping_add(352_i64));
            // *(int64_t *)v27 = a1 + 520;
            l.v28 = (l.v2.wrapping_add(232_i64));
            // *v28 = a1 + 328;
            // *(int64_t *)(v2 + 488) = a1 + 280;
            // *(int64_t *)(v2 + 120) = a1 + 424;
            l.v29 = (l.v2.wrapping_add(480_i64));
            // *v29 = a1 + 48;
            l.v30 = (l.v2.wrapping_add(48_i64));
            l.v31 = l.v30;
            // *v31 = a1 + 144;
            l.v32 = (l.v2.wrapping_add(88_i64));
            // *v32 = a1;
            l.v33 = (l.v2.wrapping_add(240_i64));
            l.v34 = (l.v2.wrapping_add(256_i64));
            l.v35 = l.v33;
            l.v36 = (l.v2.wrapping_add(152_i64));
            l.v37 = (l.v2.wrapping_add(248_i64));
            l.v38 = l.v37;
            l.v39 = (l.v2.wrapping_add(128_i64));
            l.v40 = (l.v2.wrapping_add(32_i64));
            l.v41 = l.v40;
            l.v42 = 0_i64;
            l.v43 = l.v7;
            l.v44 = 0_i64;
            l.v45 = 0_i64;
            // *(int128_t *)v33 = (int128_t)__asm_movapd(__asm_movupd(*(int128_t *)v45));
            l.v46 = (l.v45.wrapping_add(16_i64));
            l.v47 = 0_i64;
            // *v34 = v47;
            // *(int64_t *)v45 = 0;
            // *(int64_t *)(v45 + 8) = 8;
            // *v46 = 0;
            l.v48 = l.v43;
            // *v48 = *v48 + 1;
            l.v49 = 0_i64;
            return Some(33);
        }
        33 => {
            return Some(if (l.v49 != 0_i64) { 34 } else { 40 });
        }
        34 => {
            // *v36 = *v35;
            l.v50 = 0_i64;
            l.v51 = 0_i64;
            l.v52 = (l.v50.wrapping_add(l.v51));
            // *v39 = v50;
            // *v41 = v52;
            l.v53 = l.v43;
            l.v54 = l.v52;
            l.v55 = l.v42;
            return Some(if (l.v51 != 0_i64) { 35 } else { 39 });
        }
        35 => {
            l.v56 = 0_i64;
            l.v53 = -2_i64;
            l.v54 = 0_i64;
            l.v55 = l.v50;
            return Some(if (l.v56 != -2_i64) { 36 } else { 38 });
        }
        36 => {
            l.result = (l.v50.wrapping_add(8_i64));
            // *(int64_t *)(v2 + (int64_t)&g612) = v56;
            // __asm_rep_movsb_memcpy((char *)v16, (char *)result, (int64_t)&g596);
            // *(int64_t *)(v2 - 8) = 3;
            l._ret = l.result;
            return None;
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v57 = l.v54;
            // function_d00392(v57, (v52 - v57) / 2048);
            // function_d00385(*v36, *v39);
            l.v42 = 0_i64;
            l.v43 = l.v53;
            l.v44 = 0_i64;
            l.v45 = 0_i64;
            // *(int128_t *)v33 = (int128_t)__asm_movapd(__asm_movupd(*(int128_t *)v45));
            l.v46 = (l.v45.wrapping_add(16_i64));
            l.v47 = 0_i64;
            // *v34 = v47;
            // *(int64_t *)v45 = 0;
            // *(int64_t *)(v45 + 8) = 8;
            // *v46 = 0;
            l.v48 = l.v43;
            // *v48 = *v48 + 1;
            l.v49 = 0_i64;
            return Some(33);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d834d4_part1(l: &mut LocalsD834D4, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            // function_d0035c(v33);
            l.v58 = (l.a1.wrapping_add(72_i64));
            // *(int64_t *)(v2 + 584) = v58;
            l.v59 = (l.a1.wrapping_add(88_i64));
            l.v60 = 0_i64;
            // *v36 = v42;
            l.v61 = ((l.v24 as i64) as i128);
            l.v62 = l.v47;
            l.v63 = l.a1;
            l.v64 = l.v42;
            return Some(if (l.v60 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(85);
        }
        42 => {
            return Some(84);
        }
        43 => {
            // *v59 = 0;
            l.v74 = 0_i64;
            // *(int64_t *)(v2 + (int64_t)&g32 + 24) = v60;
            // *(int64_t *)(v2 + (int64_t)&g32 + 32) = 0;
            // *(int64_t *)v22 = v74;
            // *(int64_t *)(v2 + (int64_t)&g32 + 8) = v74 + 24 * v60;
            // *(int64_t *)(v2 + (int64_t)&g32 + 16) = v58;
            // *(int64_t *)(v2 + (int64_t)&g32 + 40) = *v20;
            l.v75 = 0_i64;
            // function_d8dfea(v75, v22);
            return Some(if (0_i64 == -1_i64) { 44 } else { 46 });
        }
        44 => {
            l.v76 = 0_i64;
            // *(int64_t *)v76 = 0;
            // *(int64_t *)v16 = 8;
            // *(int64_t *)(v2 + (int64_t)"#\f") = 0;
            // function_d8dea9(v22);
            l.v65 = l.v76;
            l.v72 = ((l.v24 as i64) as i128);
            l.v69 = l.v74;
            l.v67 = l.a1;
            return Some(264);
        }
        45 => {
            return Some(83);
        }
        46 => {
            l.v77 = (l.v2.wrapping_sub(8_i64));
            // *v77 = 24;
            l.v78 = 0_i64;
            // __asm_movups_92(*(int128_t *)24, __asm_movups(*(int128_t *)(v2 + 0x16f0)));
            // *(int64_t *)40 = *(int64_t *)(v2 + 0x1700);
            l.v79 = (l.v2.wrapping_add(768_i64));
            l.v80 = l.v79;
            // *v80 = v78;
            l.v81 = (l.v2.wrapping_add(776_i64));
            // *v81 = 24;
            l.v82 = (l.v2.wrapping_add(784_i64));
            // *v82 = 1;
            l.v83 = (0_i64 as i128);
            l.v84 = (0_i64 as i128);
            l.v85 = (l.v2.wrapping_add(1056_i64));
            l.v86 = 0_i64;
            // *(int128_t *)(v2 + 1088) = (int128_t)v86;
            // *(int128_t *)(v2 + 1072) = (int128_t)__asm_movdqa_101(v84);
            // *(int128_t *)v85 = (int128_t)__asm_movaps_94(v83);
            // *v77 = 1;
            l.v87 = (l.v2.wrapping_add(3824_i64));
            // function_d8dfea(v87, v85);
            l.v88 = l.v87;
            l.v89 = (l.v2.wrapping_add(3840_i64));
            l.v90 = l.v87;
            l.v91 = 1_i64;
            l.v92 = 0_i64;
            return Some(if (0_i64 != -1_i64) { 47 } else { 55 });
        }
        47 => {
            l.v93 = 24_i64;
            return Some(if (l.v91 == 0_i64) { 48 } else { 49 });
        }
        48 => {
            // function_184b37e(v79, 1);
            l.v93 = 0_i64;
            return Some(49);
        }
        49 => {
            // *(int64_t *)(v92 + 40 + v93) = *v89;
            l.v94 = (0_i64 as i128);
            l.v95 = (l.v92.wrapping_add(24_i64));
            // __asm_movups_92(*(int128_t *)(v93 + v95), v94);
            l.v96 = (l.v91.wrapping_add(1_i64));
            // *v82 = v96;
            // function_d8dfea(v87, v85);
            l.v97 = l.v93;
            l.v91 = l.v96;
            l.v92 = l.v95;
            return Some(50);
        }
        50 => {
            return Some(if (0_i64 != -1_i64) { 51 } else { 54 });
        }
        51 => {
            l.v93 = l.v97;
            return Some(if (l.v91 == 0_i64) { 52 } else { 53 });
        }
        52 => {
            // function_184b37e(v79, 1);
            l.v93 = 0_i64;
            return Some(53);
        }
        53 => {
            // *(int64_t *)(v92 + 40 + v93) = *v89;
            l.v94 = (0_i64 as i128);
            l.v95 = (l.v92.wrapping_add(24_i64));
            // __asm_movups_92(*(int128_t *)(v93 + v95), v94);
            l.v96 = (l.v91.wrapping_add(1_i64));
            // *v82 = v96;
            // function_d8dfea(v87, v85);
            l.v97 = l.v93;
            l.v91 = l.v96;
            l.v92 = l.v95;
            return Some(50);
        }
        54 => {
            return Some(55);
        }
        55 => {
            // function_d8dea9(v85);
            l.v98 = 0_i64;
            // *v89 = v98;
            // *v90 = (int128_t)__asm_movdqa_101(__asm_movdqu(*(int128_t *)v79));
            l.v99 = 0_i64;
            return Some(if (l.v98 == 0_i64) { 56 } else { 58 });
        }
        56 => {
            l.v65 = 0_i64;
            l.v72 = ((l.v84 as i64) as i128);
            l.v69 = 0_i64;
            l.v67 = l.v99;
            return Some(264);
        }
        57 => {
            return Some(82);
        }
        58 => {
            l.v100 = 0_i64;
            l.v101 = 0_i64;
            l.v102 = 24_i64;
            l.v103 = l.v85;
            l.v104 = l.v85;
            return Some(if (l.v100 != 0_i64) { 59 } else { 63 });
        }
        59 => {
            l.v105 = l.v100;
            l.v106 = 0_i64;
            l.v107 = (l.v106.wrapping_add(24_i64));
            l.v108 = 0_i64;
            // function_30da80(v85, *(int64_t *)(v106 + 8), v108, v98);
            // function_cf8341(v101, (int64_t *)v85);
            // v105 -= 24;
            l.v102 = l.v108;
            l.v103 = l.v101;
            l.v104 = l.v107;
            return Some(60);
        }
        60 => {
            return Some(if (l.v105 != 0_i64) { 61 } else { 62 });
        }
        61 => {
            l.v106 = l.v107;
            l.v107 = (l.v106.wrapping_add(24_i64));
            l.v108 = 0_i64;
            // function_30da80(v85, *(int64_t *)(v106 + 8), v108, v98);
            // function_cf8341(v101, (int64_t *)v85);
            // v105 -= 24;
            l.v102 = l.v108;
            l.v103 = l.v101;
            l.v104 = l.v107;
            return Some(60);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v109 = l.v104;
            l.v110 = 0_i64;
            l.v111 = l.v110;
            l.v112 = 0_i64;
            // *v111 = v112;
            l.v71 = l.v103;
            l.v66 = l.v109;
            return Some(if (l.v112 == 0_i64) { 64 } else { 66 });
        }
        64 => {
            panic!("index out of bounds");
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v113 = 0_i64;
            l.v114 = 0_i64;
            l.v115 = 0_i64;
            // *v114 = v115 + 1;
            // *v77 = 8;
            l.v116 = 0_i64;
            // *(int64_t *)v116 = v110;
            // function_cea3ff(function_ee5a44(v113 + 840, v115, v116, &g395), v116);
            l.v117 = 0_i64;
            l.v118 = 0_i64;
            // function_b56ba0();
            // *v77 = 1;
            l.v119 = 0_i64;
            return Some(67);
        }
        67 => {
            return Some(if (l.v119 == 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v119 = 1_i64;
            return Some(67);
        }
        69 => {
            // g537 = v119 + 1;
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            // *v120 = v121 + 1;
            return Some(if (0_i64 != 1_i64) { 70 } else { 76 });
        }
        70 => {
            l.v71 = l.v117;
            l.v66 = l.v109;
            return Some(if (l.v121 < 0_i64) { 71 } else { 73 });
        }
        71 => {
            panic!("index out of bounds");
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v124 = 0_i64;
            l.v125 = (l.v2.wrapping_add(64_i64));
            // *v125 = v124;
            l.v126 = (l.v2.wrapping_add(24_i64));
            // *v126 = v116;
            l.v127 = 0_i64;
            l.v128 = l.v127;
            // *v128 = 204;
            // *(int64_t *)(v127 + 8) = 0;
            // *(int64_t *)(v127 + 16) = (int64_t)&g487;
            // *(int64_t *)(v127 + 24) = 0;
            // *(int64_t *)(v127 + 32) = g535;
            // *(int64_t *)(v127 + 40) = v119;
            // *(int32_t *)(v127 + 48) = 0;
            // *(int64_t *)(v127 + 56) = v118;
            // *(int64_t *)(v127 + 64) = v116;
            l.v129 = (0_i64 as i128);
            // *(int128_t *)(v127 + 72) = (int128_t)__asm_movdqu_99(v129);
            // *(int64_t *)(v127 + 88) = *v89;
            // *(char *)(v127 + (int64_t)&g605) = 0;
            // *(int64_t *)(v127 + (int64_t)&g606) = v115;
            // *(char *)(v127 + (int64_t)&g11) = 0;
            // *(int64_t *)(v127 + (int64_t)&g13) = 0;
            l.v130 = 0_i64;
            // *(int128_t *)(v127 + (int64_t)&g12) = (int128_t)v130;
            // *(int64_t *)(v127 + (int64_t)&g14) = *v125;
            // *(int64_t *)(v127 + (int64_t)&g15) = *v126;
            l.v131 = 0_i64;
            // *(int64_t *)v85 = v119;
            l.v132 = 0_i64;
            l.v122 = l.v128;
            l.v123 = l.v132;
            return Some(if (l.v131 != 0_i64) { 74 } else { 75 });
        }
        74 => {
            // function_19d4920(g535, v131);
            l.v122 = l.v128;
            l.v123 = l.v132;
            return Some(75);
        }
        75 => {
            return Some(80);
        }
        76 => {
            l.v71 = l.v117;
            l.v66 = l.v109;
            return Some(if (l.v121 < 0_i64) { 77 } else { 79 });
        }
        77 => {
            panic!("index out of bounds");
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v133 = 0_i64;
            l.v134 = (l.v2.wrapping_add(64_i64));
            // *v134 = v133;
            l.v135 = (l.v2.wrapping_add(24_i64));
            // *v135 = v116;
            l.v136 = 0_i64;
            l.v137 = l.v136;
            // *v137 = 204;
            // *(int64_t *)(v136 + 8) = 0;
            // *(int64_t *)(v136 + 16) = (int64_t)&g488;
            // *(int64_t *)(v136 + 24) = 0;
            // *(int64_t *)(v136 + 32) = g535;
            // *(int64_t *)(v136 + 40) = v119;
            // *(int32_t *)(v136 + 48) = 0;
            // *(int64_t *)(v136 + 56) = v118;
            // *(int64_t *)(v136 + 64) = v116;
            l.v138 = (0_i64 as i128);
            // *(int128_t *)(v136 + 72) = (int128_t)__asm_movdqu_99(v138);
            // *(int64_t *)(v136 + 88) = *v89;
            // *(char *)(v136 + (int64_t)&g605) = 0;
            // *(int64_t *)(v136 + (int64_t)&g606) = v115;
            // *(char *)(v136 + (int64_t)&g11) = 0;
            // *(int64_t *)(v136 + (int64_t)&g13) = 0;
            l.v139 = 0_i64;
            // *(int128_t *)(v136 + (int64_t)&g12) = (int128_t)v139;
            // *(int64_t *)(v136 + (int64_t)&g14) = *v134;
            // *(int64_t *)(v136 + (int64_t)&g15) = *v135;
            l.v140 = 0_i64;
            // *(int64_t *)v85 = v119;
            // function_19d2520(g535 + 128, v140);
            l.v122 = l.v137;
            l.v123 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d834d4_part2(l: &mut LocalsD834D4, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v141 = 0_i64;
            // *v122 = v141 == 204 ? 132 : v141;
            l.v73 = ((l.v84 as i64) as i128);
            l.v70 = 132_i64;
            l.v68 = l.v123;
            return Some(266);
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
            return Some(85);
        }
        85 => {
            l.v142 = l.v63;
            l.v143 = l.v62;
            l.v144 = ((l.v61 as i64) as i128);
            l.v145 = l.v26;
            // *v145 = v142 + 96;
            l.v146 = (l.v142.wrapping_add(112_i64));
            l.v147 = 0_i64;
            l.v148 = ((l.v144 as i64) as i128);
            l.v149 = l.v142;
            l.v150 = l.v64;
            return Some(if (l.v147 != 0_i64) { 86 } else { 151 });
        }
        86 => {
            // *v146 = 0;
            l.v151 = 0_i64;
            l.v152 = 0_i64;
            l.v153 = (l.v151.wrapping_add(l.v152));
            l.v154 = (l.v2.wrapping_sub(8_i64));
            // *v154 = 24;
            l.v155 = 0_i64;
            l.v156 = (l.v2.wrapping_add(6880_i64));
            l.v157 = l.v156;
            // *v157 = v155;
            l.v158 = (l.v2.wrapping_add(6888_i64));
            // *v158 = 24;
            l.v159 = (l.v2.wrapping_add(6896_i64));
            // *v159 = 0;
            // function_184b37e(v156, v147);
            l.v160 = 0_i64;
            l.v161 = 0_i64;
            // *(int64_t *)(v2 + 1064) = v153;
            // *(int64_t *)(v2 + 1072) = *v145;
            // *(int64_t *)(v2 + 1080) = v147;
            // *(int64_t *)(v2 + 1088) = 0;
            l.v162 = 0_i64;
            l.v163 = (l.v162.wrapping_add(8_i64));
            l.v164 = (l.v2.wrapping_add(16_i64));
            l.v165 = l.v161;
            l.v166 = l.v153;
            return Some(if (l.v152 != 0_i64) { 87 } else { 94 });
        }
        87 => {
            l.v167 = (l.v2.wrapping_add(3824_i64));
            l.v168 = 0_i64;
            l.v169 = l.v151;
            l.v170 = l.v161;
            l.v171 = 0_i64;
            return Some(88);
        }
        88 => {
            return Some(if (l.v171 != -1_i64) { 89 } else { 93 });
        }
        89 => {
            // *v167 = (int128_t)__asm_movaps_94(__asm_movups(*(int128_t *)(v169 + 8)));
            // *(int64_t *)(v168 + v162) = v171;
            // *(int128_t *)(v168 + v163) = (int128_t)__asm_movdqu_99(__asm_movdqa(*v167));
            l.v172 = (l.v170.wrapping_add(1_i64));
            l.v173 = (l.v168.wrapping_add(24_i64));
            l.v174 = (l.v169.wrapping_add(24_i64));
            l.v165 = l.v172;
            l.v166 = l.v153;
            return Some(if (l.v152 == l.v173) { 90 } else { 92 });
        }
        90 => {
            return Some(95);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v168 = l.v173;
            l.v169 = l.v174;
            l.v170 = l.v172;
            l.v171 = 0_i64;
            return Some(88);
        }
        93 => {
            l.v165 = l.v170;
            l.v166 = (l.v168.wrapping_add((24_i64.wrapping_add(l.v151))));
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v175 = (l.v2.wrapping_add(1056_i64));
            // *(int64_t *)v175 = v166;
            // function_d8dea9(v175);
            l.v176 = 0_i64;
            l.v177 = (l.v176.wrapping_add(l.v160));
            l.v178 = (l.v2.wrapping_add(272_i64));
            // *(int64_t *)v178 = v160;
            l.v179 = (l.v2.wrapping_add(280_i64));
            // *v179 = v160;
            // *(int64_t *)(v2 + 288) = *v157;
            // *(int64_t *)(v2 + 296) = v177;
            // *v31 = *v164 + 840;
            l.v180 = 0_i64;
            l.v181 = ((l.v144 as i64) as i128);
            l.v182 = l.v180;
            return Some(if (l.v176 != 0_i64) { 96 } else { 149 });
        }
        96 => {
            l.v183 = l.v37;
            l.v184 = (l.v2.wrapping_add(64_i64));
            l.v185 = 0_i64;
            l.v186 = l.v185;
            l.v187 = (l.v2.wrapping_add(768_i64));
            l.v188 = (l.v2.wrapping_add(792_i64));
            l.v189 = (l.v2.wrapping_add(24_i64));
            l.v190 = (l.v2.wrapping_add(168_i64));
            l.v191 = (l.v2.wrapping_add(176_i64));
            l.v192 = (l.v2.wrapping_add(184_i64));
            l.v193 = 0_i64;
            l.v194 = l.v185;
            l.v195 = 0_i64;
            l.v196 = l.v195;
            l.v197 = 0_i64;
            l.v198 = l.v197;
            l.v199 = 0_i64;
            l.v200 = (l.v2.wrapping_add(384_i64));
            l.v201 = (l.v2.wrapping_add(399_i64));
            l.v202 = l.v193;
            l.v203 = 0_i64;
            l.v204 = 0_i64;
            l.v205 = 0_i64;
            l.v206 = 0_i64;
            l.v207 = l.v187;
            l.v208 = (l.v2.wrapping_add(784_i64));
            l.v209 = 0_i64;
            l.v210 = l.v185;
            l.v211 = 0_i64;
            l.v212 = 0_i64;
            l.v213 = 0_i64;
            l.v214 = l.v22;
            l.v215 = 0_i64;
            l.v216 = 0_i64;
            l.v217 = l.v212;
            l.v218 = l.v175;
            l.v219 = (l.v2.wrapping_add(56_i64));
            l.v220 = l.v193;
            l.v221 = l.v195;
            l.v222 = l.v160;
            l.v223 = l.v180;
            l.v224 = l.v163;
            l.v225 = ((l.v144 as i64) as i128);
            return Some(97);
        }
        97 => {
            return Some(if true { 98 } else { 148 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v226 = ((l.v225 as i64) as i128);
            l.v227 = l.v224;
            l.v228 = l.v223;
            l.v229 = l.v222;
            l.v230 = (l.v229.wrapping_add(24_i64));
            // *v179 = v230;
            l.v231 = 0_i64;
            l.v181 = ((l.v226 as i64) as i128);
            l.v182 = l.v228;
            return Some(if (l.v231 == -1_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(148);
        }
        101 => {
            return Some(102);
        }
        102 => {
            // *v35 = v231;
            // __asm_movupd_97(*v183, __asm_movupd(*(int128_t *)(v229 + 8)));
            l.v232 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 103 } else { 145 });
        }
        103 => {
            // function_a5e770(v232);
            l.v233 = 0_i64;
            l.v234 = 0_i64;
            l.v235 = 0_i64;
            return Some(if (l.v235 == 0_i64) { 104 } else { 106 });
        }
        104 => {
            l.v236 = ((l.v226 as i64) as i128);
            l.v237 = l.v227;
            l.v238 = 0_i64;
            l.v239 = l.v233;
            return Some(21);
        }
        105 => {
            return Some(144);
        }
        106 => {
            // *v184 = v235;
            // function_30da80(v185, v233, v234, v227);
            l.v240 = 0_i64;
            // function_cf8341(v240, v186);
            l.v241 = 0_i64;
            l.v242 = l.v241;
            l.v243 = 0_i64;
            // *v242 = v243;
            l.v71 = l.v240;
            l.v66 = l.v233;
            return Some(if (l.v243 == 0_i64) { 107 } else { 109 });
        }
        107 => {
            panic!("index out of bounds");
        }
        108 => {
            return Some(109);
        }
        109 => {
            // unsigned char v244 = llvm_ctpop_i8((char)v243);
            // function_30da80(v187, v233, v234, v227);
            // *v188 = v241;
            l.v245 = 0_i64;
            l.v246 = 0_i64;
            l.v247 = (0_i64 as i128);
            // *v189 = __asm_movsd_93(v247);
            // __asm_movsd(*(int64_t *)(v245 + 56));
            // function_f396b7(v22, v246);
            l.v248 = (0_i64 as i128);
            // __asm_cvttsd2si(v248);
            // __asm_ucomisd(v248, 0x43dfffffffffffff);
            // __asm_ucomisd_96(v248, v248);
            // __asm_ucomisd_96(v248, __asm_xorpd(v247, v247));
            l.v249 = 0_i64;
            l.v250 = 0_i64;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 110 } else { 141 });
        }
        110 => {
            l.v251 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 111 } else { 112 });
        }
        111 => {
            l.v252 = (0_i64 as i128);
            return Some(113);
        }
        112 => {
            l.v252 = (0_i64 as i128);
            return Some(113);
        }
        113 => {
            l.v253 = ((l.v252 as i64) as i128);
            // function_a53c60(v190, v253);
            l.v254 = 0_i64;
            l.v255 = 0_i64;
            l.v256 = 0_i64;
            l.v257 = 0_i64;
            // function_ef6286(v193, function_ef17c2(v254, v255, v256, v257));
            // *v194 = 0;
            // function_cebbd7(v195, v193, v185);
            l.v258 = 0_i64;
            // function_3f795d(*v190, v256);
            return Some(if (0_i64 == 0_i64) { 114 } else { 116 });
        }
        114 => {
            // function_cd6a26(v221, v253);
            l.v250 = l.v257;
            return Some(26);
        }
        115 => {
            return Some(140);
        }
        116 => {
            l.v259 = (0_i64 as i8);
            l.v260 = (0_i64 as i128);
            l.v261 = (0_i64 as i128);
            // *v200 = (int128_t)__asm_movapd(v260);
            // __asm_movupd_97(*v201, v261);
            return Some(if ((l.v259 as i64) == -1_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(26);
        }
        118 => {
            return Some(139);
        }
        119 => {
            // *v202 = v259;
            // __asm_movups_92(*v203, __asm_movups(*v201));
            l.v262 = (0_i64 as i128);
            // __asm_movupd_97(*v204, v262);
            return Some(if (0_i64 == 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d834d4_part3(l: &mut LocalsD834D4, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            // *v154 = 1;
            // function_d32885(v187, 1);
            // function_cd6a26(v220, v262);
            l.v263 = ((l.v261 as i64) as i128);
            l.v264 = l.v197;
            return Some(28);
        }
        121 => {
            return Some(138);
        }
        122 => {
            // function_a06f70(v205, v193);
            // *v206 = 0;
            l.v265 = (0_i64 as i128);
            // *v209 = (int128_t)__asm_movaps_94(__asm_movups(*v208));
            // *v210 = (int128_t)__asm_movaps_94(v265);
            // *v213 = *v211;
            l.v266 = (0_i64 as i128);
            // __asm_movupd_97(*v216, __asm_movupd(*v215));
            // __asm_movupd_97(*v217, v266);
            l.v267 = 0_i64;
            l.v268 = 0_i64;
            // *v189 = v268;
            // *v267 = v268 + 1;
            // *v154 = 72;
            l.v269 = 0_i64;
            // __asm_rep_movsb_memcpy((char *)v269, v218, 72);
            // function_cea3ff(function_ee5a44(*v31, *v189, v269, &g399), v269);
            // *v219 = function_ee5b80(*(int64_t *)(v258 + 752), *(int64_t *)(v258 + 760));
            // *v41 = v269;
            // function_b56ba0();
            // *v154 = 1;
            l.v271 = l.v270;
            l.v270 = 1_i64;
            return Some(123);
        }
        123 => {
            return Some(if (l.v271 == 0_i64) { 124 } else { 125 });
        }
        124 => {
            l.v271 = l.v270;
            l.v270 = 1_i64;
            return Some(123);
        }
        125 => {
            // g537 = v271 + 1;
            l.v273 = l.v272;
            l.v274 = 0_i64;
            // *v273 = v274 + 1;
            return Some(if (l.v280 != 1_i64) { 126 } else { 132 });
        }
        126 => {
            l.v66 = l.v233;
            return Some(if (l.v274 < 0_i64) { 127 } else { 129 });
        }
        127 => {
            panic!("index out of bounds");
        }
        128 => {
            return Some(129);
        }
        129 => {
            // *v275 = v272 + 312;
            // *v276 = function_cd279b(v272);
            // *v39 = v272;
            l.v282 = 0_i64;
            // *(int64_t *)v282 = 204;
            // *(int64_t *)(v282 + 8) = 0;
            // *(int64_t *)(v282 + 16) = (int64_t)&g495;
            // *(int64_t *)(v282 + 24) = 0;
            // *(int64_t *)(v282 + 32) = v272;
            // *(int64_t *)(v282 + 40) = v271;
            // *(int32_t *)(v282 + 48) = 0;
            // *(int64_t *)(v282 + 56) = *v219;
            // *(int64_t *)(v282 + 64) = *v41;
            // __asm_rep_movsb_memcpy((char *)(v282 + 72), v277, (int64_t)&g608);
            // *(int64_t *)(v282 + (int64_t)&g609) = *v189;
            // *(char *)(v282 + (int64_t)&g25) = 0;
            // *(int64_t *)(v282 + (int64_t)&g27) = 0;
            l.v283 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)(v282 + (int64_t)&g26), v283);
            // *(int64_t *)(v282 + (int64_t)&g28) = *v276;
            // *(int64_t *)(v282 + (int64_t)"V\r") = *v39;
            // *v189 = v282;
            l.v284 = 0_i64;
            // *v278 = v271;
            l.v281 = ((l.v283 as i64) as i128);
            return Some(if (l.v284 != 0_i64) { 130 } else { 131 });
        }
        130 => {
            // function_19d4920(v272, v284);
            l.v281 = ((l.v283 as i64) as i128);
            return Some(131);
        }
        131 => {
            return Some(136);
        }
        132 => {
            l.v66 = l.v233;
            return Some(if (l.v274 < 0_i64) { 133 } else { 135 });
        }
        133 => {
            panic!("index out of bounds");
        }
        134 => {
            return Some(135);
        }
        135 => {
            // *v275 = v272 + 496;
            // *v276 = function_cd6176(v272);
            // *v39 = v272;
            l.v285 = 0_i64;
            // *(int64_t *)v285 = 204;
            // *(int64_t *)(v285 + 8) = 0;
            // *(int64_t *)(v285 + 16) = (int64_t)&g496;
            // *(int64_t *)(v285 + 24) = 0;
            // *(int64_t *)(v285 + 32) = v272;
            // *(int64_t *)(v285 + 40) = v271;
            // *(int32_t *)(v285 + 48) = 0;
            // *(int64_t *)(v285 + 56) = *v219;
            // *(int64_t *)(v285 + 64) = *v41;
            // __asm_rep_movsb_memcpy((char *)(v285 + 72), v277, (int64_t)&g608);
            // *(int64_t *)(v285 + (int64_t)&g609) = *v189;
            // *(char *)(v285 + (int64_t)&g25) = 0;
            // *(int64_t *)(v285 + (int64_t)&g27) = 0;
            l.v286 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)(v285 + (int64_t)&g26), v286);
            // *(int64_t *)(v285 + (int64_t)&g28) = *v276;
            // *(int64_t *)(v285 + (int64_t)"V\r") = *v39;
            // *v189 = v285;
            l.v287 = 0_i64;
            // *v278 = v271;
            // function_19d2520(v272 + 128, v287);
            l.v281 = ((l.v286 as i64) as i128);
            return Some(136);
        }
        136 => {
            l.v288 = 0_i64;
            l.v289 = 0_i64;
            // *v288 = v289 == 204 ? 132 : v289;
            // function_cd6a26(v290, v281);
            return Some(30);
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
            return Some(143);
        }
        141 => {
            return Some(26);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(147);
        }
        145 => {
            l.v236 = ((l.v226 as i64) as i128);
            l.v237 = l.v227;
            l.v238 = l.v228;
            l.v239 = 0_i64;
            return Some(21);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(97);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            // function_3b7aeb(v178);
            l.v148 = ((l.v181 as i64) as i128);
            l.v149 = l.v182;
            l.v150 = 0_i64;
            return Some(151);
        }
        151 => {
            l.v291 = l.v149;
            l.v292 = ((l.v148 as i64) as i128);
            l.v293 = (l.v291.wrapping_add(136_i64));
            l.v294 = (0_i64 as u64);
            l.v295 = l.v291;
            l.v296 = l.v150;
            return Some(if ((l.v294 as i64) == 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(181);
        }
        153 => {
            return Some(180);
        }
        154 => {
            l.v299 = 0_i64;
            l.v300 = 0_i64;
            l.v301 = 0_i64;
            l.v302 = l.v300;
            l.v303 = (l.v302.wrapping_add(8_i64));
            return Some(155);
        }
        155 => {
            return Some(if (0_i64 != 0_i64) { 156 } else { 160 });
        }
        156 => {
            l.v304 = (l.v301.wrapping_add(1_i64));
            l.v305 = (l.v302.wrapping_add(24_i64));
            return Some(if ((l.v294 as i64) == l.v304) { 157 } else { 159 });
        }
        157 => {
            l.v298 = l.v291;
            l.v297 = 0_i64;
            return Some(262);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v301 = l.v304;
            l.v302 = l.v305;
            l.v303 = (l.v302.wrapping_add(8_i64));
            return Some(155);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d834d4_part4(l: &mut LocalsD834D4, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            // function_3f795d(*(int64_t *)v302, *v303);
            l.v306 = (l.v2.wrapping_add(64_i64));
            // *v306 = v300;
            l.v307 = (l.v300.wrapping_add(24_i64));
            l.v308 = (l.v301.wrapping_add(1_i64));
            l.v309 = l.v308;
            l.v310 = l.v301;
            l.v311 = l.v301;
            l.v312 = l.v301;
            return Some(if (l.v308 < (l.v294 as i64)) { 161 } else { 177 });
        }
        161 => {
            l.v313 = l.v311;
            l.v314 = 0_i64;
            l.v315 = l.v309;
            l.v316 = (l.v314.wrapping_add(8_i64));
            l.v317 = (l.v314.wrapping_add(16_i64));
            return Some(162);
        }
        162 => {
            return Some(if (0_i64 == 0_i64) { 163 } else { 167 });
        }
        163 => {
            // function_3f795d(*(int64_t *)v314, *v316);
            l.v318 = (l.v315.wrapping_add(1_i64));
            l.v319 = (l.v314.wrapping_add(24_i64));
            l.v312 = l.v313;
            return Some(if (l.v318 >= (l.v294 as i64)) { 164 } else { 166 });
        }
        164 => {
            return Some(178);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v314 = l.v319;
            l.v315 = l.v318;
            l.v316 = (l.v314.wrapping_add(8_i64));
            l.v317 = (l.v314.wrapping_add(16_i64));
            return Some(162);
        }
        167 => {
            l.v320 = 0_i64;
            // *(int64_t *)(v320 + 16) = *v317;
            l.v321 = 0_i64;
            // *(int128_t *)v320 = (int128_t)v321;
            l.v322 = (l.v313.wrapping_add(1_i64));
            l.v323 = (l.v315.wrapping_add(1_i64));
            l.v312 = l.v322;
            return Some(168);
        }
        168 => {
            return Some(if (l.v323 < (l.v294 as i64)) { 169 } else { 176 });
        }
        169 => {
            l.v313 = l.v322;
            l.v314 = 0_i64;
            l.v315 = l.v323;
            l.v316 = (l.v314.wrapping_add(8_i64));
            l.v317 = (l.v314.wrapping_add(16_i64));
            return Some(170);
        }
        170 => {
            return Some(if (0_i64 == 0_i64) { 171 } else { 175 });
        }
        171 => {
            // function_3f795d(*(int64_t *)v314, *v316);
            l.v318 = (l.v315.wrapping_add(1_i64));
            l.v319 = (l.v314.wrapping_add(24_i64));
            l.v312 = l.v313;
            return Some(if (l.v318 >= (l.v294 as i64)) { 172 } else { 174 });
        }
        172 => {
            return Some(178);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v314 = l.v319;
            l.v315 = l.v318;
            l.v316 = (l.v314.wrapping_add(8_i64));
            l.v317 = (l.v314.wrapping_add(16_i64));
            return Some(170);
        }
        175 => {
            l.v320 = 0_i64;
            // *(int64_t *)(v320 + 16) = *v317;
            l.v321 = 0_i64;
            // *(int128_t *)v320 = (int128_t)v321;
            l.v322 = (l.v313.wrapping_add(1_i64));
            l.v323 = (l.v315.wrapping_add(1_i64));
            l.v312 = l.v322;
            return Some(168);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v324 = 0_i64;
            // *(int64_t *)(v324 + 136) = v312;
            l.v298 = l.v324;
            l.v297 = l.v312;
            return Some(262);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v325 = l.v296;
            l.v326 = l.v295;
            // *(int64_t *)(v2 + 96) = __asm_movsd_93(__asm_movsd(*(int64_t *)(v326 + 720)));
            // *(int64_t *)(v2 + 112) = __asm_movsd_93(__asm_movsd(*(int64_t *)(v326 + 728)));
            l.v327 = 0_i64;
            l.v328 = (l.v2.wrapping_add(56_i64));
            // *v328 = v327;
            l.v329 = 0_i64;
            l.v330 = 0_i64;
            l.v331 = (0_i64 as u32);
            l.v332 = 0_i64;
            // *(int64_t *)v22 = v329;
            // *(int64_t *)(v2 + (int64_t)&g32 + 8) = v329 + 16;
            // *(int64_t *)(v2 + (int64_t)&g32 + 16) = v329 + 1 + v330;
            // *(int16_t *)(v2 + (int64_t)&g32 + 24) = (int16_t)v331;
            // *(int64_t *)(v2 + (int64_t)&g32 + 32) = v332;
            l.v333 = 0_i64;
            l.v334 = (l.v2.wrapping_sub(8_i64));
            // *v334 = 8;
            // *v36 = v325;
            return Some(if (l.v333 != 1_i64) { 182 } else { 183 });
        }
        182 => {
            // *v17 = 0;
            l.v338 = ((l.v292 as i64) as i128);
            l.v335 = 0_i64;
            l.v336 = 8_i64;
            l.v337 = l.v325;
            return Some(193);
        }
        183 => {
            l.v339 = 0_i64;
            l.v340 = (0_i64 as u64);
            // *v334 = 8;
            l.v341 = 0_i64;
            // *(int64_t *)8 = (int64_t)v331;
            l.v342 = (l.v2.wrapping_add(3824_i64));
            l.v343 = l.v342;
            // *v343 = v341;
            l.v344 = (l.v2.wrapping_add(3832_i64));
            // *v344 = 8;
            l.v345 = (l.v2.wrapping_add(3840_i64));
            // *v345 = 1;
            l.v346 = (l.v2.wrapping_add(1056_i64));
            l.v347 = (l.v2.wrapping_add(1088_i64));
            // *v347 = *(int64_t *)(v2 + 0x1b00);
            l.v348 = (0_i64 as i128);
            l.v349 = (0_i64 as i128);
            // *(int128_t *)(v2 + 1072) = (int128_t)__asm_movdqa_101(v349);
            // *(int128_t *)v346 = (int128_t)__asm_movdqa_101(v348);
            // *v334 = 1;
            l.v350 = 0_i64;
            l.v351 = 0_i64;
            l.v352 = l.v351;
            l.v353 = 1_i64;
            l.v354 = 1_i64;
            l.v355 = 8_i64;
            l.v356 = l.v351;
            return Some(if (l.v350 == 1_i64) { 184 } else { 192 });
        }
        184 => {
            l.v357 = 8_i64;
            return Some(if (l.v353 == l.v352) { 185 } else { 186 });
        }
        185 => {
            l.v358 = 0_i64;
            // *v334 = -1;
            // function_d16937(v342, v358 == 0 ? -1 : v358);
            l.v357 = 0_i64;
            return Some(186);
        }
        186 => {
            // *(int64_t *)(v357 + 8 * v353) = 8;
            l.v359 = (l.v353.wrapping_add(1_i64));
            // *v345 = v359;
            l.v360 = 0_i64;
            l.v361 = 0_i64;
            l.v362 = l.v357;
            l.v353 = l.v359;
            l.v354 = l.v359;
            l.v355 = l.v357;
            l.v356 = l.v361;
            return Some(187);
        }
        187 => {
            return Some(if (l.v360 == 1_i64) { 188 } else { 191 });
        }
        188 => {
            l.v357 = l.v362;
            return Some(if (l.v353 == l.v361) { 189 } else { 190 });
        }
        189 => {
            l.v358 = 0_i64;
            // *v334 = -1;
            // function_d16937(v342, v358 == 0 ? -1 : v358);
            l.v357 = 0_i64;
            return Some(190);
        }
        190 => {
            // *(int64_t *)(v357 + 8 * v353) = 8;
            l.v359 = (l.v353.wrapping_add(1_i64));
            // *v345 = v359;
            l.v360 = 0_i64;
            l.v361 = 0_i64;
            l.v362 = l.v357;
            l.v353 = l.v359;
            l.v354 = l.v359;
            l.v355 = l.v357;
            l.v356 = l.v361;
            return Some(187);
        }
        191 => {
            return Some(192);
        }
        192 => {
            // *v17 = v356;
            // *v334 = 8;
            l.v338 = ((l.v349 as i64) as i128);
            l.v335 = l.v354;
            l.v336 = l.v355;
            l.v337 = 0_i64;
            return Some(193);
        }
        193 => {
            l.v363 = l.v337;
            l.v364 = (l.v2.wrapping_add(64_i64));
            // *v364 = 8 * v335 + v336;
            l.v365 = (l.v2.wrapping_add(104_i64));
            l.v366 = (l.v2.wrapping_add(200_i64));
            // *v366 = *v365 + (int64_t)"M\v";
            // *(int64_t *)(v2 + 592) = __asm_movsd_93(__asm_addsd_100(__asm_movsd(0x4059000000000000), *v328));
            // *v31 = 0;
            // *v20 = v336;
            return Some(if (l.v336 == 0_i64) { 194 } else { 195 });
        }
        194 => {
            l.v367 = (l.v2.wrapping_add(16_i64));
            l.v368 = l.v326;
            l.v369 = l.v363;
            return Some(247);
        }
        195 => {
            l.v370 = (l.v2.wrapping_add(384_i64));
            l.v371 = l.v370;
            l.v372 = (l.v2.wrapping_add(392_i64));
            l.v373 = (l.v2.wrapping_add(400_i64));
            l.v374 = (l.v2.wrapping_add(168_i64));
            l.v375 = (l.v2.wrapping_add(272_i64));
            l.v376 = (l.v2.wrapping_add(280_i64));
            l.v377 = (l.v2.wrapping_add(288_i64));
            l.v378 = (l.v2.wrapping_add(24_i64));
            l.v379 = l.v27;
            l.v380 = (l.v2.wrapping_add(1064_i64));
            l.v381 = (l.v2.wrapping_add(1072_i64));
            l.v382 = (l.v2.wrapping_add(1056_i64));
            l.v383 = l.v382;
            l.v384 = l.v382;
            l.v385 = l.v382;
            l.v386 = (l.v2.wrapping_add(1080_i64));
            l.v387 = l.v386;
            l.v388 = (l.v2.wrapping_add(1088_i64));
            l.v389 = (l.v2.wrapping_add(16_i64));
            l.v390 = l.v363;
            l.v391 = l.v336;
            l.v392 = l.v326;
            l.v393 = ((l.v338 as i64) as i128);
            return Some(196);
        }
        196 => {
            return Some(if true { 197 } else { 246 });
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v394 = ((l.v393 as i64) as i128);
            l.v395 = l.v392;
            l.v396 = l.v390;
            l.v397 = 0_i64;
            l.v398 = (l.v391.wrapping_add(8_i64));
            // *v371 = 0;
            // *v372 = 8;
            // *v373 = 0;
            // *v374 = v397;
            // *v375 = 0;
            // *v376 = 8;
            // *v377 = 0;
            l.v399 = 0_i64;
            return Some(199);
        }
        199 => {
            return Some(if (l.v399 == 0_i64) { 200 } else { 204 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d834d4_part5(l: &mut LocalsD834D4, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            // function_4e0e74(0, 8);
            // function_176ed0d(v370);
            l.v367 = l.v389;
            l.v368 = l.v395;
            l.v369 = l.v396;
            return Some(if (l.v398 == 0_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(248);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v397 = 0_i64;
            // v398 += 8;
            // *v371 = 0;
            // *v372 = 8;
            // *v373 = 0;
            // *v374 = v397;
            // *v375 = 0;
            // *v376 = 8;
            // *v377 = 0;
            l.v399 = 0_i64;
            return Some(199);
        }
        204 => {
            // *v378 = v397;
            l.v400 = 0_i64;
            l.v401 = (0_i64 as i128);
            l.v402 = (0_i64 as i128);
            l.v403 = (0_i64 as u32);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v403 as i64).wrapping_rem(_d) } }) != 0_i64) { 205 } else { 206 });
        }
        205 => {
            // *v400 = 0;
            return Some(206);
        }
        206 => {
            l.v404 = (0_i64 as i128);
            l.v405 = (0_i64 as i128);
            // __asm_ucomisd_96(v404, v405);
            // *v379 = v403;
            l.v406 = (0_i64 as u64);
            // *v334 = 5;
            l.v407 = ((0_i64.wrapping_sub(2_i64)) as u64);
            // *(int32_t *)v21 = 0;
            return Some(if ((l.v407 as i64) < 6_i64) { 207 } else { 209 });
        }
        207 => {
            l.v408 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        208 => {
            return Some(209);
        }
        209 => {
            // *(int32_t *)v40 = 0;
            l.v409 = 0_i64;
            l.v410 = 0_i64;
            l.v411 = l.v409;
            l.v412 = l.v410;
            return Some(if (l.v410 != 0_i64) { 210 } else { 217 });
        }
        210 => {
            l.v413 = l.v411;
            l.v414 = 0_i64;
            return Some(211);
        }
        211 => {
            return Some(if (l.v414 != 0_i64) { 212 } else { 216 });
        }
        212 => {
            l.v415 = (0_i64 as i128);
            // *v380 = v414;
            // *v381 = *(int64_t *)(v413 + 8);
            // *(int32_t *)(v2 + 1060) = (int32_t)__asm_movss_95(v415);
            // *v383 = 0;
            // function_3b7aa5(*v19, v384);
            l.v416 = (l.v412.wrapping_sub(24_i64));
            l.v411 = (l.v413.wrapping_add(24_i64));
            l.v412 = l.v416;
            return Some(if (l.v416 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(216);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v413 = l.v411;
            l.v414 = 0_i64;
            return Some(211);
        }
        216 => {
            return Some(217);
        }
        217 => {
            // function_4e0e74(*v375, v409);
            l.v417 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 218 } else { 219 });
        }
        218 => {
            // *v385 = 4;
            // function_d34d03(v417, v384);
            return Some(219);
        }
        219 => {
            // *v334 = 8;
            l.v418 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 220 } else { 230 });
        }
        220 => {
            l.v419 = 0_i64;
            l.v420 = 0_i64;
            l.v421 = (0_i64 as i32);
            l.v422 = 0_i64;
            // *v384 = v419;
            // *v380 = v419 + 16;
            // *v381 = v420;
            // *v387 = -1 - (int16_t)v421;
            // *v388 = v422;
            return Some(if (l.v422 != 0_i64) { 221 } else { 229 });
        }
        221 => {
            l.v423 = 0_i64;
            l.v424 = 0_i64;
            // *v388 = v424;
            return Some(if (0_i64 == 2_i64) { 222 } else { 223 });
        }
        222 => {
            // *(char *)(v423 - 680) = 1;
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(if (l.v424 != 0_i64) { 225 } else { 228 });
        }
        225 => {
            l.v423 = 0_i64;
            l.v424 = 0_i64;
            // *v388 = v424;
            return Some(if (0_i64 == 2_i64) { 226 } else { 227 });
        }
        226 => {
            // *(char *)(v423 - 680) = 1;
            return Some(227);
        }
        227 => {
            return Some(224);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v418 = 0_i64;
            return Some(230);
        }
        230 => {
            l.v425 = l.v418;
            l.v426 = 0_i64;
            l.v427 = 0_i64;
            l.v428 = (l.v427.wrapping_add(l.v426));
            // *v384 = v426;
            // *v381 = *v371;
            // *v39 = v428;
            // *(int64_t *)v386 = v428;
            l.v429 = l.v425;
            return Some(if (l.v427 == 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(12);
        }
        232 => {
            return Some(245);
        }
        233 => {
            l.v430 = (l.v426.wrapping_add(24_i64));
            l.v431 = 0_i64;
            l.v432 = l.v431;
            l.v433 = l.v430;
            l.v434 = l.v427;
            l.v435 = l.v426;
            l.v436 = l.v425;
            l.v437 = l.v430;
            return Some(if (l.v431 == -1_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(10);
        }
        235 => {
            return Some(244);
        }
        236 => {
            l.v438 = l.v433;
            l.v439 = 0_i64;
            l.v440 = 0_i64;
            // function_d8a6ff(*v32, *v389, v440, v439, *(int64_t *)(v435 + 16));
            // *v334 = 8;
            // function_3f795d(v432, v439);
            l.v441 = (l.v434.wrapping_sub(24_i64));
            l.v442 = 0_i64;
            l.v429 = l.v442;
            return Some(237);
        }
        237 => {
            return Some(if (l.v441 != 0_i64) { 238 } else { 242 });
        }
        238 => {
            l.v443 = (l.v438.wrapping_add(24_i64));
            l.v444 = 0_i64;
            l.v432 = l.v444;
            l.v433 = l.v443;
            l.v434 = l.v441;
            l.v435 = l.v438;
            l.v436 = l.v442;
            l.v437 = l.v443;
            return Some(if (l.v444 == -1_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(10);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0xd834d4 | source=crates/kr-screens/src/store/core.rs:141 | blocks=240..268
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_d834d4_part6(l: &mut LocalsD834D4, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v438 = l.v433;
            l.v439 = 0_i64;
            l.v440 = 0_i64;
            // function_d8a6ff(*v32, *v389, v440, v439, *(int64_t *)(v435 + 16));
            // *v334 = 8;
            // function_3f795d(v432, v439);
            l.v441 = (l.v434.wrapping_sub(24_i64));
            l.v442 = 0_i64;
            l.v429 = l.v442;
            return Some(237);
        }
        242 => {
            return Some(12);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(196);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            // function_d375dc(*v20, *v17);
            l.v445 = 0_i64;
            l.v446 = (l.v368.wrapping_add(584_i64));
            return Some(if (0_i64 == 0_i64) { 249 } else { 250 });
        }
        249 => {
            l.v447 = (0_i64 as i8);
            return Some(251);
        }
        250 => {
            // *v334 = 112;
            // __asm_rep_movsb_memcpy((char *)v446, (char *)v445, 112);
            l.v447 = (1_i64 as i8);
            return Some(251);
        }
        251 => {
            l.v448 = (l.v368.wrapping_add(208_i64));
            return Some(if (0_i64 == 0_i64) { 252 } else { 256 });
        }
        252 => {
            l.v449 = 0_i64;
            l.v450 = 0_i64;
            l.result2 = 0_i64;
            l.result4 = l.result2;
            return Some(if (0_i64 == 0_i64) { 253 } else { 255 });
        }
        253 => {
            l._ret = l.result2;
            return None;
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(260);
        }
        256 => {
            l.v451 = (0_i64 as i128);
            l.v452 = (0_i64 as i128);
            l.v453 = (l.v368.wrapping_add(696_i64));
            // __asm_ucomisd(__asm_subsd(v452, *v453), 0x408f400000000000);
            // *v453 = __asm_movsd_93(v451);
            l.result3 = 0_i64;
            l.result4 = l.result3;
            return Some(if (0_i64 == 0_i64) { 257 } else { 259 });
        }
        257 => {
            l._ret = l.result3;
            return None;
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            // *(char *)(*v365 + (int64_t)&g39) = 1;
            l._ret = l.result4;
            return None;
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v295 = l.v298;
            l.v296 = 0_i64;
            return Some(181);
        }
        263 => {
            return Some(264);
        }
        264 => {
            // function_176ed0d(v65);
            l.v73 = ((l.v72 as i64) as i128);
            l.v70 = l.v69;
            l.v68 = l.v67;
            return Some(266);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v61 = ((l.v73 as i64) as i128);
            l.v62 = l.v70;
            l.v63 = l.v68;
            l.v64 = 0_i64;
            return Some(85);
        }
        267 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xd834d4 | size=17965B | source=crates/kr-screens/src/store/core.rs:141
// attributed_module=kr_screens::store::core | attr_crate=kr-screens | attr_source=crates/kr-screens/src/store/core.rs:141 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d834d4(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64 {
    let mut l = LocalsD834D4 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        result: 0_i64,
        result2: 0_i64,
        result3: 0_i64,
        result4: 0_i64,
        v1: 0_i64,
        v10: 0_i32,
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
        v11: 0_i64,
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
        v129: 0_i128,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i128,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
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
        v181: 0_i128,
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
        v193: 0_i64,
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
        v225: 0_i128,
        v226: 0_i128,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i128,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i128,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i128,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i128,
        v248: 0_i128,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i8,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_i64,
        v265: 0_i128,
        v266: 0_i128,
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
        v281: 0_i128,
        v282: 0_i64,
        v283: 0_i128,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i128,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i128,
        v293: 0_i64,
        v294: 0_u64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i128,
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
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_u32,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i128,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_u64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i128,
        v349: 0_i128,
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
        v393: 0_i128,
        v394: 0_i128,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i128,
        v402: 0_i128,
        v403: 0_u32,
        v404: 0_i128,
        v405: 0_i128,
        v406: 0_u64,
        v407: 0_u64,
        v408: 0_i32,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i128,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i32,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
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
        v447: 0_i8,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i128,
        v452: 0_i128,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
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
        v72: 0_i128,
        v73: 0_i128,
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
        v84: 0_i128,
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
        v94: 0_i128,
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
            0 => sub_d834d4_part0(&mut l, _pc),
            1 => sub_d834d4_part1(&mut l, _pc),
            2 => sub_d834d4_part2(&mut l, _pc),
            3 => sub_d834d4_part3(&mut l, _pc),
            4 => sub_d834d4_part4(&mut l, _pc),
            5 => sub_d834d4_part5(&mut l, _pc),
            6 => sub_d834d4_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
