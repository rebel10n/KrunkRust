// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/image.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=364 | chunks=10
#[allow(dead_code)]
struct Locals115D680 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    data: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    n: i32,
    result: i64,
    result2: i64,
    size: i32,
    size2: i32,
    size3: i32,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i128,
    v103: i64,
    v104: i32,
    v105: i64,
    v106: i128,
    v107: i128,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i128,
    v113: i128,
    v114: i64,
    v115: i128,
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
    v125: i128,
    v126: i64,
    v127: i128,
    v128: i64,
    v129: i128,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i128,
    v138: i32,
    v139: i32,
    v14: i64,
    v140: i32,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i128,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: u64,
    v152: i128,
    v153: i128,
    v154: i64,
    v155: i32,
    v156: i64,
    v157: i64,
    v158: i32,
    v159: i32,
    v16: i64,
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
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i128,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i32,
    v185: i32,
    v186: i128,
    v187: i64,
    v188: i64,
    v189: i32,
    v19: i32,
    v190: i32,
    v191: i32,
    v192: i64,
    v193: i64,
    v194: i32,
    v195: i128,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i32,
    v2: i128,
    v20: i64,
    v200: i32,
    v201: i64,
    v202: i32,
    v203: i128,
    v204: i64,
    v205: i64,
    v206: i32,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i32,
    v210: i64,
    v211: i128,
    v212: i64,
    v213: i32,
    v214: i32,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i32,
    v223: i32,
    v224: i32,
    v225: i32,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i32,
    v23: i64,
    v230: i32,
    v231: i128,
    v232: i128,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i32,
    v24: i32,
    v240: i64,
    v241: i128,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i32,
    v248: i32,
    v249: i64,
    v25: i128,
    v250: i32,
    v251: i64,
    v252: i64,
    v253: i128,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i128,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i32,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i8,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i128,
    v276: i128,
    v277: i128,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i8,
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
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i128,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: i64,
    v314: u64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i32,
    v32: i128,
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
    v33: u64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: u64,
    v337: i8,
    v338: i128,
    v339: i64,
    v34: u32,
    v340: i8,
    v341: i64,
    v342: i8,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i128,
    v347: i64,
    v348: i64,
    v349: i128,
    v35: i64,
    v350: i64,
    v351: i32,
    v352: i128,
    v353: i64,
    v354: i128,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i128,
    v359: i64,
    v36: i128,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i128,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i128,
    v369: i32,
    v37: i64,
    v370: i128,
    v371: i128,
    v372: i64,
    v373: i32,
    v374: i8,
    v375: i32,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i32,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: u64,
    v386: i64,
    v387: i128,
    v388: i128,
    v389: i128,
    v39: i128,
    v390: i64,
    v391: i128,
    v392: i32,
    v393: i64,
    v394: i64,
    v395: i128,
    v396: i128,
    v397: i32,
    v398: i32,
    v399: i16,
    v4: i64,
    v40: i64,
    v400: i32,
    v401: i64,
    v402: u64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i32,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: u32,
    v414: u64,
    v415: i64,
    v416: i64,
    v417: i64,
    v42: i128,
    v43: i64,
    v44: i128,
    v45: i64,
    v46: i128,
    v47: u64,
    v48: i128,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i32,
    v62: i32,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: u32,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: u32,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i128,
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
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i128,
    v99: i128,
    _ret: i64,
}

// split-helper 1/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part0(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = l.a3;
            l.v4 = 0_i64;
            l.v5 = 0_i64;
            l.v6 = 0_i64;
            l.v7 = (0_i64 as u64);
            return Some(if ((l.v7 as i64) > l.v6) { 1 } else { 38 });
        }
        1 => {
            l.v22 = l.v3;
            l.v33 = (0_i64 as u64);
            l.v23 = 0_i64;
            l.v34 = (0_i64 as u32);
            l.v35 = 0_i64;
            l.v15 = l.a1;
            return Some(if ((l.v34 as i64) != 0_i64) { 2 } else { 17 });
        }
        2 => {
            l.v37 = 0_i64;
            l.v38 = 0_i64;
            l.v40 = 0_i64;
            // function_115e8e0((int64_t *)&v39, v37, v38, (int128_t)v33);
            l.v41 = ((l.v34 as i64) as i32);
            l.v42 = (0_i64 as i128);
            l.v43 = 0_i64;
            l.v44 = (0_i64 as i128);
            // __asm_movupd(*(int128_t *)(v23 + 96), v44);
            // *(char *)(a1 + 412) = 1;
            // function_b68380();
            l.v45 = 0_i64;
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as u64);
            l.v48 = (0_i64 as i128);
            // __asm_ucomisd(v44, v48);
            // __asm_ucomisd_98(v44, 0x43efffffffffffff);
            l.v49 = 0_i64;
            l.v3 = l.v49;
            l.v50 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 3 } else { 13 });
        }
        3 => {
            // g167 = v47 + (int64_t)(v47 == 0);
            l.v57 = 0_i64;
            // g168 = 0;
            l.v58 = l.v57;
            l.v52 = l.v22;
            l.v53 = l.v40;
            return Some(if (0_i64 >= 2_i64) { 4 } else { 12 });
        }
        4 => {
            l.v18 = (0_i64 as i128);
            l.v59 = 0_i64;
            l.v3 = l.v59;
            // function_30d440(&v60, &g59, (int64_t *)&v18, v50);
            return Some(if (l.v57 == 0_i64) { 5 } else { 6 });
        }
        5 => {
            l.v21 = (0_i64 as i32);
            l.v61 = (0_i64 as i32);
            l.v63 = 1_i64;
            l.v62 = (0_i64 as i32);
            return Some(7);
        }
        6 => {
            l.v18 = (0_i64 as i128);
            l.v3 = l.v59;
            // function_30d440((int64_t *)&v21, &g58, (int64_t *)&v18, (int64_t)&g45);
            l.v61 = ((l.v21 as i64) as i32);
            return Some(7);
        }
        7 => {
            l.v16 = 0_i64;
            l.v18 = (0_i64 as i128);
            l.v64 = 0_i64;
            return Some(if ((l.v61 as i64) != 0_i64) { 8 } else { 9 });
        }
        8 => {
            // free((int64_t *)v63);
            l.v64 = l.v63;
            return Some(9);
        }
        9 => {
            l.v56 = l.v63;
            l.v55 = ((l.v62 as i64) as i32);
            l.v54 = 0_i64;
            l.v52 = l.v22;
            l.v53 = l.v64;
            l.v51 = 3173600_i64;
            return Some(if (l.v60 != 0_i64) { 10 } else { 11 });
        }
        10 => {
            // free((int64_t *)v28);
            l.v56 = l.v63;
            l.v55 = ((l.v62 as i64) as i32);
            l.v54 = 0_i64;
            l.v52 = l.v22;
            l.v51 = 3173600_i64;
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(14);
        }
        13 => {
            // g168++;
            l.v52 = (l.v34 as i64);
            l.v53 = l.v40;
            return Some(14);
        }
        14 => {
            l.v20 = l.v56;
            l.v19 = ((l.v55 as i64) as i32);
            l.v17 = l.v54;
            l.v36 = ((l.v44 as i64) as i128);
            l.v32 = ((l.v48 as i64) as i128);
            l.v35 = l.v52;
            l.v15 = l.v53;
            l.v10 = l.v51;
            return Some(if (l.v43 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            // free((int64_t *)v28);
            l.v20 = l.v56;
            l.v19 = ((l.v55 as i64) as i32);
            l.v17 = l.v54;
            l.v36 = ((l.v44 as i64) as i128);
            l.v32 = ((l.v48 as i64) as i128);
            l.v35 = l.v52;
            l.v10 = l.v51;
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v24 = (l.v4 as i32);
            l.v25 = (l.v5 as i128);
            return Some(if (0_i64 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            l.v31 = ((l.v36 as i64) as i128);
            l.v12 = 0_i64;
            l.v11 = l.v6;
            l.v8 = l.a1;
            return Some(50);
        }
        19 => {
            return Some(37);
        }
        20 => {
            l.v65 = (l.v23.wrapping_add(112_i64));
            l.v66 = 0_i64;
            return Some(if (l.v66 == 0_i64) { 21 } else { 27 });
        }
        21 => {
            l.v67 = (0_i64 as u32);
            l.v26 = (l.v67 as i64);
            l.v27 = 0_i64;
            l.v30 = l.v27;
            l.v14 = l.v26;
            l.v29 = 0_i64;
            return Some(if ((l.v67 as i64) != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(113);
        }
        23 => {
            return Some(26);
        }
        24 => {
            return Some(118);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(36);
        }
        27 => {
            l.v68 = l.v66;
            l.v69 = 0_i64;
            // *v68 = v69;
            l.v13 = l.v35;
            l.v9 = l.v10;
            return Some(if (l.v69 < 1_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(48);
        }
        29 => {
            return Some(35);
        }
        30 => {
            l.v29 = 0_i64;
            l.v70 = (0_i64 as u32);
            l.v30 = 0_i64;
            l.v14 = (l.v70 as i64);
            return Some(if ((l.v70 as i64) == 0_i64) { 31 } else { 32 });
        }
        31 => {
            return Some(34);
        }
        32 => {
            return Some(113);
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
            return Some(37);
        }
        37 => {
            return Some(40);
        }
        38 => {
            panic!("index out of bounds");
            return Some(48);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part1(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v72 = l.v71;
            l.v75 = (0_i64 as i128);
            l.v76 = l.v72;
            l.v77 = 1_i64;
            return Some(if (0_i64 != 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(330);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(46);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v79 = (l.v78.wrapping_add(16_i64));
            l.v80 = l.v77;
            l.v81 = l.v76;
            l.v83 = ((l.v82 as i64) as i128);
            l.v84 = ((l.v73 as i64) as i128);
            l.v86 = l.v85;
            l.v88 = l.v87;
            l.v90 = l.v89;
            l.v92 = l.v91;
            l.v94 = (l.v79.wrapping_add(l.v93));
            l.v78 = l.v79;
            return Some(296);
        }
        47 => {
            return Some(48);
        }
        48 => {
            panic!("allocation failed");
            l.v157 = l.v156;
            l.v159 = ((l.v158 as i64) as i32);
            l.v160 = l.v13;
            l.v161 = l.v9;
            return Some(107);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v368 = ((l.v31 as i64) as i128);
            l.v369 = (l.v12 as i32);
            l.v370 = (0_i64 as i128);
            l.v371 = (0_i64 as i128);
            // __asm_ucomiss_104(v371, v370);
            // *(char *)(v23 + 157) = (char)(v369 == 1 == (v369 != 0));
            l.v372 = (l.v23.wrapping_add(80_i64));
            l.v373 = (0_i64 as i32);
            return Some(match (l.v373 as i64) {
                _ => 105, /* unrecovered default arm at 0x115d680 */
            });
        }
        51 => {
            l.v380 = (l.v23.wrapping_add(88_i64));
            l.v381 = 0_i64;
            l.v382 = 0_i64;
            // *v381 = v382;
            return Some(if (l.v382 == 0_i64) { 52 } else { 53 });
        }
        52 => {
            // function_11397d0(*v380);
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            // __asm_movups_93(*(int128_t *)v372, __asm_movups(*(int128_t *)v22));
            l.v383 = 0_i64;
            // *(int32_t *)(v23 + 144) = (int32_t)v383;
            // *(int32_t *)(v23 + 148) = (int32_t)__asm_movss(__asm_movss_100(v24));
            // *(char *)(v23 + 160) = 2;
            l.v384 = (l.v23.wrapping_add(152_i64));
            // *v384 = *v384 + 1;
            l.v385 = (0_i64 as u64);
            l.v378 = 0_i64;
            l.v386 = 0_i64;
            l.v387 = (0_i64 as i128);
            l.v388 = (0_i64 as i128);
            l.v3 = 0_i64;
            l.v389 = (0_i64 as i128);
            l.v379 = (l.v11 as i32);
            l.v390 = 0_i64;
            l.v391 = (0_i64 as i128);
            l.v392 = (0_i64 as i32);
            return Some(if ((l.v392 as i64) != 0_i64) { 56 } else { 74 });
        }
        56 => {
            l.v393 = (l.v392 as i64);
            l.v376 = 0_i64;
            return Some(if (0_i64 == (l.v379 as i64)) { 57 } else { 63 });
        }
        57 => {
            l.v394 = 0_i64;
            l.v3 = l.v394;
            l.v395 = (0_i64 as i128);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i32);
            l.v377 = (l.v376.wrapping_add(l.v378));
            l.v398 = (0_i64 as i32);
            l.v399 = (0_i64 as i16);
            l.v400 = (0_i64 as i32);
            l.v374 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 58 } else { 60 });
        }
        58 => {
            l.v403 = (l.v8.wrapping_add(256_i64));
            // *v403 = *v403 + 1;
            l.v374 = (-1_i64 as i8);
            return Some(356);
        }
        59 => {
            return Some(62);
        }
        60 => {
            return Some(356);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v401 = (l.v393.wrapping_add(4294967295_i64));
            l.v402 = (0_i64 as u64);
            return Some(64);
        }
        64 => {
            return Some(if ((l.v402 as i64) != 0_i64) { 65 } else { 73 });
        }
        65 => {
            l.v393 = 0_i64;
            l.v376 = 0_i64;
            return Some(if (0_i64 == (l.v379 as i64)) { 66 } else { 72 });
        }
        66 => {
            l.v394 = 0_i64;
            l.v3 = l.v394;
            l.v395 = (0_i64 as i128);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i32);
            l.v377 = (l.v376.wrapping_add(l.v378));
            l.v398 = (0_i64 as i32);
            l.v399 = (0_i64 as i16);
            l.v400 = (0_i64 as i32);
            l.v374 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 67 } else { 69 });
        }
        67 => {
            l.v403 = (l.v8.wrapping_add(256_i64));
            // *v403 = *v403 + 1;
            l.v374 = (-1_i64 as i8);
            return Some(356);
        }
        68 => {
            return Some(71);
        }
        69 => {
            return Some(356);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v401 = (l.v393.wrapping_add(4294967295_i64));
            l.v402 = (0_i64 as u64);
            return Some(64);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v375 = (0_i64 as i32);
            return Some(75);
        }
        75 => {
            return Some(if ((l.v375 as i64) == 0_i64) { 76 } else { 96 });
        }
        76 => {
            l.v404 = (l.v3.wrapping_add(16_i64));
            l.v3 = l.v404;
            l.v390 = 0_i64;
            l.v391 = (0_i64 as i128);
            l.v392 = (0_i64 as i32);
            return Some(if ((l.v392 as i64) != 0_i64) { 77 } else { 95 });
        }
        77 => {
            l.v393 = (l.v392 as i64);
            l.v376 = 0_i64;
            return Some(if (0_i64 == (l.v379 as i64)) { 78 } else { 84 });
        }
        78 => {
            l.v394 = 0_i64;
            l.v3 = l.v394;
            l.v395 = (0_i64 as i128);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i32);
            l.v377 = (l.v376.wrapping_add(l.v378));
            l.v398 = (0_i64 as i32);
            l.v399 = (0_i64 as i16);
            l.v400 = (0_i64 as i32);
            l.v374 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 79 } else { 81 });
        }
        79 => {
            l.v403 = (l.v8.wrapping_add(256_i64));
            // *v403 = *v403 + 1;
            l.v374 = (-1_i64 as i8);
            return Some(356);
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part2(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(83);
        }
        81 => {
            return Some(356);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v401 = (l.v393.wrapping_add(4294967295_i64));
            l.v402 = (0_i64 as u64);
            return Some(85);
        }
        85 => {
            return Some(if ((l.v402 as i64) != 0_i64) { 86 } else { 94 });
        }
        86 => {
            l.v393 = 0_i64;
            l.v376 = 0_i64;
            return Some(if (0_i64 == (l.v379 as i64)) { 87 } else { 93 });
        }
        87 => {
            l.v394 = 0_i64;
            l.v3 = l.v394;
            l.v395 = (0_i64 as i128);
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i32);
            l.v377 = (l.v376.wrapping_add(l.v378));
            l.v398 = (0_i64 as i32);
            l.v399 = (0_i64 as i16);
            l.v400 = (0_i64 as i32);
            l.v374 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 88 } else { 90 });
        }
        88 => {
            l.v403 = (l.v8.wrapping_add(256_i64));
            // *v403 = *v403 + 1;
            l.v374 = (-1_i64 as i8);
            return Some(356);
        }
        89 => {
            return Some(92);
        }
        90 => {
            return Some(356);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v401 = (l.v393.wrapping_add(4294967295_i64));
            l.v402 = (0_i64 as u64);
            return Some(85);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v375 = (0_i64 as i32);
            return Some(75);
        }
        96 => {
            return Some(105);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if ((l.v373 as i64) == 0_i64) { 99 } else { 102 });
        }
        99 => {
            l.v405 = (l.v23.wrapping_add(88_i64));
            l.v406 = 0_i64;
            l.v407 = 0_i64;
            // *v406 = v407;
            return Some(if (l.v407 == 0_i64) { 100 } else { 101 });
        }
        100 => {
            // function_fbb760(*v405);
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(55);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v408 = (l.v375 as i64);
            return Some(109);
        }
        106 => {
            return Some(107);
        }
        107 => {
            panic!("allocation failed");
            l.v162 = l.v157;
            l.v163 = ((l.v159 as i64) as i32);
            l.v165 = l.v164;
            l.v166 = l.v160;
            l.v167 = l.v161;
            return Some(120);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v409 = (l.v8.wrapping_add(96_i64));
            l.v410 = 0_i64;
            l.v411 = (l.v8.wrapping_add(80_i64));
            return Some(if (l.v410 == 0_i64) { 110 } else { 111 });
        }
        110 => {
            // function_1dec10(v411, v408, v3);
            return Some(111);
        }
        111 => {
            l.result2 = 0_i64;
            // *(int32_t *)(result2 + 4 * v410) = v379;
            // *v409 = v410 + 1;
            l._ret = l.result2;
            return None;
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if (l.v14 != 1_i64) { 114 } else { 115 });
        }
        114 => {
            l.v413 = (0_i64 as u32);
            l.v412 = 0_i64;
            return Some(116);
        }
        115 => {
            l.v414 = (0_i64 as u64);
            l.v415 = 0_i64;
            l.v412 = l.v415;
            return Some(116);
        }
        116 => {
            l.v280 = l.v30;
            l.v217 = l.v14;
            l.v269 = 0_i64;
            l.v141 = l.v29;
            return Some(122);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v280 = l.v27;
            l.v217 = l.v26;
            l.v269 = 0_i64;
            l.v141 = 0_i64;
            return Some(122);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part3(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v168 = (l.v163 as i64);
            panic!("allocation failed");
            l.v169 = l.v168;
            l.v170 = l.v162;
            l.v171 = l.v165;
            l.v172 = l.v166;
            l.v173 = l.v167;
            return Some(144);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v300 = 0_i64;
            l.v3 = l.v300;
            l.v138 = (l.v217 as i32);
            return Some(if (0_i64 == 0_i64) { 123 } else { 137 });
        }
        123 => {
            l.v301 = 0_i64;
            return Some(if (l.v301 >= 0_i64) { 124 } else { 134 });
        }
        124 => {
            l.v215 = 0_i64;
            l.v218 = 1_i64;
            return Some(if (l.v301 == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(174);
        }
        126 => {
            return Some(133);
        }
        127 => {
            l.size3 = (l.v301 as i32);
            l.mem3 = vec![0u8; ((l.size3 as i64) as usize).min(65536)];
            return Some(if l.mem3.is_empty() { 128 } else { 130 });
        }
        128 => {
            return Some(120);
        }
        129 => {
            return Some(132);
        }
        130 => {
            // memcpy: memcpy(mem3, (int64_t *)v300, size3);
            l.v219 = l.a1;
            l.v215 = 0_i64;
            l.v218 = (l.mem3.len() as i64);
            return Some(174);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(136);
        }
        134 => {
            panic!("capacity overflow");
            l.v221 = l.v20;
            l.v223 = ((l.v19 as i64) as i32);
            l.v232 = ((l.v32 as i64) as i128);
            l.v234 = l.v217;
            l.v243 = l.v141;
            l.v237 = l.v10;
            return Some(180);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(143);
        }
        137 => {
            l.v212 = l.v20;
            l.v213 = ((l.v19 as i64) as i32);
            l.v209 = l.v217;
            l.v188 = l.v20;
            l.v190 = ((l.v19 as i64) as i32);
            l.v197 = l.v217;
            return Some(if ((l.v138 as i64) == 2_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(158);
        }
        139 => {
            return Some(142);
        }
        140 => {
            return Some(164);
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
            l.v174 = l.v169;
            l.v175 = 0_i64;
            // *v174 = v175;
            l.v176 = l.v170;
            l.v177 = l.v171;
            l.v179 = l.v178;
            l.v180 = l.v172;
            l.v181 = l.v173;
            return Some(if (l.v175 == 0_i64) { 145 } else { 146 });
        }
        145 => {
            // function_11397d0(v169);
            l.v176 = l.v170;
            l.v177 = l.v171;
            l.v179 = l.v178;
            l.v180 = l.v172;
            l.v181 = l.v173;
            return Some(146);
        }
        146 => {
            return Some(148);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if (l.v176 != 0_i64) { 149 } else { 152 });
        }
        149 => {
            l.v182 = l.v176;
            l.v183 = 0_i64;
            // *v182 = v183;
            return Some(if (l.v183 == 0_i64) { 150 } else { 151 });
        }
        150 => {
            // function_115d5f0(v176);
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(if (l.v181 >= 1_i64) { 153 } else { 154 });
        }
        153 => {
            // free((int64_t *)v177);
            return Some(154);
        }
        154 => {
            return Some(if (l.v180 >= 1_i64) { 155 } else { 156 });
        }
        155 => {
            // free((int64_t *)v179);
            return Some(156);
        }
        156 => {
            l._ret = 0_i64;
            return None;
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v184 = (0_i64 as i32);
            l.v185 = (0_i64 as i32);
            l.v186 = (0_i64 as i128);
            l.v187 = l.v188;
            l.v189 = ((l.v190 as i64) as i32);
            l.v191 = ((l.v185 as i64) as i32);
            l.v193 = l.v192;
            l.v194 = ((l.v184 as i64) as i32);
            l.v195 = ((l.v186 as i64) as i128);
            l.v196 = l.v197;
            l.v198 = l.v188;
            l.v199 = ((l.v190 as i64) as i32);
            l.v200 = ((l.v185 as i64) as i32);
            l.v201 = l.v192;
            l.v202 = ((l.v184 as i64) as i32);
            l.v203 = ((l.v186 as i64) as i128);
            l.v204 = l.v197;
            return Some(if (0_i64 != -1_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(186);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part4(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(163);
        }
        161 => {
            return Some(200);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v205 = 0_i64;
            l.v206 = (l.v205 as i32);
            l.v207 = l.v205;
            l.v208 = 0_i64;
            // *v207 = v208;
            l.v156 = l.v141;
            l.v158 = ((l.v206 as i64) as i32);
            l.v13 = l.v209;
            l.v9 = l.v10;
            return Some(if (l.v208 < 1_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(48);
        }
        166 => {
            return Some(173);
        }
        167 => {
            l.v211 = (0_i64 as i128);
            l.v187 = l.v212;
            l.v189 = ((l.v213 as i64) as i32);
            l.v191 = ((l.v206 as i64) as i32);
            l.v193 = l.v210;
            l.v195 = ((l.v211 as i64) as i128);
            l.v196 = l.v209;
            l.v198 = l.v212;
            l.v199 = ((l.v213 as i64) as i32);
            l.v200 = ((l.v206 as i64) as i32);
            l.v201 = l.v210;
            l.v203 = ((l.v211 as i64) as i128);
            l.v204 = l.v209;
            return Some(if (0_i64 == -1_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(200);
        }
        169 => {
            return Some(172);
        }
        170 => {
            return Some(186);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v214 = (l.v215 as i32);
            l.v21 = ((l.v214 as i64) as i32);
            l.v216 = 0_i64;
            l.v212 = l.v218;
            l.v213 = ((l.v214 as i64) as i32);
            l.v210 = l.v219;
            l.v209 = l.v216;
            l.v188 = l.v218;
            l.v190 = ((l.v214 as i64) as i32);
            l.v192 = l.v219;
            l.v197 = l.v216;
            return Some(if ((l.v138 as i64) != 2_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(164);
        }
        176 => {
            return Some(179);
        }
        177 => {
            return Some(158);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v220 = l.v221;
            l.v222 = ((l.v223 as i64) as i32);
            l.v225 = ((l.v224 as i64) as i32);
            l.v226 = 1_i64;
            l.v228 = l.v227;
            l.v230 = ((l.v229 as i64) as i32);
            l.v231 = ((l.v232 as i64) as i128);
            l.v233 = l.v234;
            l.v235 = 0_i64;
            l.v236 = l.v237;
            l.v238 = l.v221;
            l.v239 = ((l.v223 as i64) as i32);
            l.v140 = ((l.v224 as i64) as i32);
            l.v135 = 1_i64;
            l.v240 = l.v227;
            l.v139 = ((l.v229 as i64) as i32);
            l.v241 = ((l.v232 as i64) as i128);
            l.v242 = l.v234;
            l.v136 = l.v243;
            l.v134 = 0_i64;
            l.v244 = l.v237;
            l.v245 = l.v22;
            return Some(if (0_i64 != -1_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(206);
        }
        182 => {
            return Some(185);
        }
        183 => {
            return Some(216);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v246 = 0_i64;
            l.v221 = l.v187;
            l.v223 = ((l.v189 as i64) as i32);
            l.v224 = ((l.v191 as i64) as i32);
            l.v227 = l.v193;
            l.v229 = ((l.v194 as i64) as i32);
            l.v232 = ((l.v195 as i64) as i128);
            l.v234 = l.v196;
            l.v243 = -1_i64;
            l.v237 = 0_i64;
            return Some(if (l.v246 == 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(180);
        }
        188 => {
            return Some(199);
        }
        189 => {
            l.v249 = 0_i64;
            l.size = (l.v246 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v156 = l.v141;
            l.v158 = ((l.v191 as i64) as i32);
            l.v13 = l.v22;
            l.v9 = l.v246;
            return Some(if l.mem.is_empty() { 190 } else { 192 });
        }
        190 => {
            return Some(48);
        }
        191 => {
            return Some(198);
        }
        192 => {
            l.v250 = (l.v249 as i32);
            l.v251 = (l.mem.len() as i64);
            // memcpy: memcpy(mem, (int64_t *)*(int64_t *)(v23 + 32), size);
            l.v252 = 0_i64;
            l.v253 = (0_i64 as i128);
            l.v220 = l.v187;
            l.v222 = ((l.v189 as i64) as i32);
            l.v225 = ((l.v191 as i64) as i32);
            l.v247 = ((l.v250 as i64) as i32);
            l.v226 = l.v251;
            l.v228 = l.v193;
            l.v230 = ((l.v194 as i64) as i32);
            l.v231 = ((l.v253 as i64) as i128);
            l.v233 = l.v252;
            l.v235 = l.v246;
            l.v236 = l.v246;
            l.v238 = l.v187;
            l.v239 = ((l.v189 as i64) as i32);
            l.v140 = ((l.v191 as i64) as i32);
            l.v248 = ((l.v250 as i64) as i32);
            l.v135 = l.v251;
            l.v240 = l.v193;
            l.v139 = ((l.v194 as i64) as i32);
            l.v241 = ((l.v253 as i64) as i128);
            l.v242 = l.v252;
            l.v136 = -1_i64;
            l.v134 = l.v246;
            l.v244 = l.v246;
            l.v245 = l.v22;
            return Some(if (0_i64 == -1_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(216);
        }
        194 => {
            return Some(197);
        }
        195 => {
            return Some(206);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(198);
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

// split-helper 6/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part5(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v220 = l.v198;
            l.v222 = ((l.v199 as i64) as i32);
            l.v225 = ((l.v200 as i64) as i32);
            l.v228 = l.v201;
            l.v230 = ((l.v202 as i64) as i32);
            l.v231 = ((l.v203 as i64) as i128);
            l.v233 = l.v204;
            l.v235 = -1_i64;
            l.v236 = l.v10;
            l.v238 = l.v198;
            l.v239 = ((l.v199 as i64) as i32);
            l.v140 = ((l.v200 as i64) as i32);
            l.v240 = l.v201;
            l.v139 = ((l.v202 as i64) as i32);
            l.v241 = ((l.v203 as i64) as i128);
            l.v242 = l.v204;
            l.v136 = -1_i64;
            l.v134 = -1_i64;
            l.v244 = l.v10;
            l.v245 = l.v22;
            return Some(if (0_i64 != -1_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(206);
        }
        202 => {
            return Some(205);
        }
        203 => {
            return Some(216);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v254 = 0_i64;
            l.v238 = l.v220;
            l.v239 = ((l.v222 as i64) as i32);
            l.v140 = ((l.v225 as i64) as i32);
            l.v248 = ((l.v247 as i64) as i32);
            l.v135 = l.v226;
            l.v240 = l.v228;
            l.v139 = ((l.v230 as i64) as i32);
            l.v241 = ((l.v231 as i64) as i128);
            l.v242 = l.v233;
            l.v136 = 0_i64;
            l.v134 = l.v235;
            l.v255 = 1_i64;
            l.v244 = l.v236;
            l.v245 = l.v22;
            return Some(if (l.v254 == 0_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(216);
        }
        208 => {
            return Some(215);
        }
        209 => {
            l.v256 = 0_i64;
            l.size2 = (l.v254 as i32);
            l.mem2 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            l.v157 = l.v141;
            l.v159 = ((l.v225 as i64) as i32);
            l.v164 = l.v226;
            l.v160 = l.v254;
            l.v161 = l.v235;
            return Some(if l.mem2.is_empty() { 210 } else { 212 });
        }
        210 => {
            return Some(107);
        }
        211 => {
            return Some(214);
        }
        212 => {
            l.v257 = (l.mem2.len() as i64);
            // memcpy: memcpy(mem2, (int64_t *)*(int64_t *)(v23 + 56), size2);
            l.v258 = (0_i64 as i128);
            l.v238 = l.v220;
            l.v239 = ((l.v222 as i64) as i32);
            l.v140 = ((l.v225 as i64) as i32);
            l.v248 = (l.v256 as i32);
            l.v135 = l.v226;
            l.v240 = l.v228;
            l.v139 = ((l.v230 as i64) as i32);
            l.v241 = ((l.v258 as i64) as i128);
            l.v242 = 0_i64;
            l.v136 = l.v254;
            l.v134 = l.v235;
            l.v255 = l.v257;
            l.v244 = l.v235;
            l.v245 = l.v257;
            return Some(216);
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
            l.v259 = 0_i64;
            // __asm_movss(__asm_movaps_92(v25));
            // __asm_movss(__asm_movss_100(v24));
            l.v260 = l.v134;
            // __asm_movsd_99(v241);
            return Some(if (l.v269 > 0_i64) { 217 } else { 235 });
        }
        217 => {
            l.v270 = (0_i64 as i8);
            l.v271 = 0_i64;
            l.v272 = l.v242;
            l.v273 = l.v271;
            return Some(if ((l.v270 as i64) != 1_i64) { 218 } else { 222 });
        }
        218 => {
            l.v273 = 0_i64;
            l.v272 = 0_i64;
            return Some(if (l.v273 == 0_i64) { 219 } else { 221 });
        }
        219 => {
            l._ret = 0_i64;
            return None;
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v274 = l.v273;
            return Some(if (0_i64 != 0_i64) { 223 } else { 225 });
        }
        223 => {
            // function_1726d0(&g80);
            l.v261 = (l.v248 as i64);
            l.v266 = ((l.v248 as i64) as i32);
            l.v265 = l.a1;
            l.v262 = l.v244;
            l.v264 = l.v238;
            return Some(289);
        }
        224 => {
            return Some(234);
        }
        225 => {
            // *v274 = -1;
            // function_115f090((int64_t *)&v18, v273 + 8, v238);
            // *v274 = *v274 + 1;
            return Some(if ((l.v18 as i64) == -3_i64) { 226 } else { 228 });
        }
        226 => {
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        227 => {
            return Some(228);
        }
        228 => {
            // __asm_movaps(__asm_movups(v1));
            // __asm_movaps(__asm_movups(0));
            // __asm_movaps(__asm_movups(0));
            l.v275 = (0_i64 as i128);
            l.v276 = (0_i64 as i128);
            l.v277 = (0_i64 as i128);
            // __asm_movdqa_97(__asm_movdqu(0));
            // __asm_movdqa_97(v277);
            // __asm_movdqa_97(v276);
            l.v278 = 0_i64;
            l.v16 = l.v278;
            return Some(if (l.v278 != -2_i64) { 229 } else { 230 });
        }
        229 => {
            // function_115f020(&v16);
            return Some(230);
        }
        230 => {
            // function_115f020(&v260);
            l.v279 = 0_i64;
            l.v31 = ((l.v275 as i64) as i128);
            l.v12 = l.v272;
            l.v11 = l.v279;
            l.v8 = l.a1;
            return Some(if ((l.v21 as i64) != 0_i64) { 231 } else { 232 });
        }
        231 => {
            // free((int64_t *)v238);
            l.v31 = ((l.v275 as i64) as i128);
            l.v12 = l.v272;
            l.v11 = l.v279;
            l.v8 = l.a1;
            return Some(232);
        }
        232 => {
            return Some(50);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(255);
        }
        235 => {
            l.v267 = (l.v239 as i64);
            l.v3 = l.v267;
            l.v281 = (0_i64 as i8);
            l.v282 = 0_i64;
            l.v268 = l.v282;
            l.v263 = l.v244;
            return Some(if ((l.v281 as i64) != 1_i64) { 236 } else { 252 });
        }
        236 => {
            l.v268 = 0_i64;
            l.v3 = l.v267;
            l.v263 = l.v134;
            return Some(if (l.v268 != 0_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(260);
        }
        238 => {
            return Some(251);
        }
        239 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part6(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            // free((int64_t *)v238);
            return Some(241);
        }
        241 => {
            return Some(if ((l.v138 as i64) == 1_i64) { 242 } else { 244 });
        }
        242 => {
            l.v169 = (l.v140 as i64);
            l.v170 = l.v141;
            l.v171 = l.v135;
            l.v178 = l.v255;
            l.v172 = l.v136;
            l.v173 = l.v134;
            return Some(144);
        }
        243 => {
            return Some(250);
        }
        244 => {
            l.v176 = l.v141;
            l.v177 = l.v135;
            l.v179 = l.v255;
            l.v180 = l.v136;
            l.v181 = l.v134;
            return Some(if ((l.v138 as i64) == 0_i64) { 245 } else { 248 });
        }
        245 => {
            l.v283 = (l.v140 as i64);
            l.v284 = l.v283;
            l.v285 = 0_i64;
            // *v284 = v285;
            l.v176 = l.v141;
            l.v177 = l.v135;
            l.v179 = l.v255;
            l.v180 = l.v136;
            l.v181 = l.v134;
            return Some(if (l.v285 == 0_i64) { 246 } else { 247 });
        }
        246 => {
            // function_fbb760(v283);
            l.v176 = l.v141;
            l.v177 = l.v135;
            l.v179 = l.v255;
            l.v180 = l.v136;
            l.v181 = l.v134;
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(148);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(254);
        }
        252 => {
            return Some(260);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v287 = l.v286;
            l.v289 = l.v288;
            l.v3 = 0_i64;
            l.v290 = 0_i64;
            l.v291 = l.v287;
            l.v292 = l.v291;
            l.v293 = l.v290;
            l.v295 = 0_i64;
            l.v296 = 0_i64;
            l.v297 = (l.v296.wrapping_add(l.v292));
            l.v298 = (l.v293.wrapping_add(1_i64));
            l.v3 = l.v298;
            l.v280 = l.v30;
            l.v217 = 0_i64;
            l.v269 = l.v297;
            l.v141 = l.v29;
            l.v290 = l.v298;
            l.v291 = l.v297;
            return Some(256);
        }
        256 => {
            return Some(if (l.v299 != l.v298) { 257 } else { 258 });
        }
        257 => {
            l.v292 = l.v291;
            l.v293 = l.v290;
            l.v295 = 0_i64;
            l.v296 = 0_i64;
            l.v297 = (l.v296.wrapping_add(l.v292));
            l.v298 = (l.v293.wrapping_add(1_i64));
            l.v3 = l.v298;
            l.v280 = l.v30;
            l.v217 = 0_i64;
            l.v269 = l.v297;
            l.v141 = l.v29;
            l.v290 = l.v298;
            l.v291 = l.v297;
            return Some(256);
        }
        258 => {
            return Some(122);
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v302 = (l.v21 as i64);
            l.v303 = l.v268;
            l.v261 = l.v267;
            l.v266 = ((l.v239 as i64) as i32);
            l.v304 = l.v259;
            l.v305 = l.v302;
            l.v306 = l.v238;
            l.v307 = l.v255;
            l.v265 = l.v269;
            l.v262 = l.v263;
            l.v264 = l.v245;
            return Some(if (0_i64 != 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(289);
        }
        262 => {
            return Some(288);
        }
        263 => {
            // *v303 = -1;
            l.v309 = (l.v268.wrapping_add(40_i64));
            l.v311 = l.v309;
            l.v310 = 0_i64;
            // *v311 = v310;
            l.v312 = (l.v3 as u64);
            return Some(if ((l.v312 as i64) < 17_i64) { 264 } else { 274 });
        }
        264 => {
            l.v313 = 0_i64;
            return Some(if ((l.v312 as i64) < 8_i64) { 265 } else { 271 });
        }
        265 => {
            return Some(if ((l.v312 as i64) < 4_i64) { 266 } else { 269 });
        }
        266 => {
            l.v308 = l.v313;
            return Some(if ((l.v312 as i64) != 0_i64) { 267 } else { 268 });
        }
        267 => {
            l.v308 = l.v313;
            return Some(268);
        }
        268 => {
            return Some(270);
        }
        269 => {
            l.v308 = l.v313;
            return Some(270);
        }
        270 => {
            return Some(272);
        }
        271 => {
            l.v308 = l.v313;
            return Some(272);
        }
        272 => {
            return Some(338);
        }
        273 => {
            return Some(287);
        }
        274 => {
            l.v314 = (((l.v312 as i64).wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v314 as i64) < 16_i64) { 275 } else { 277 });
        }
        275 => {
            l.v308 = 0_i64;
            return Some(338);
        }
        276 => {
            return Some(286);
        }
        277 => {
            l.v315 = 0_i64;
            return Some(278);
        }
        278 => {
            return Some(if (l.v315 != 2_i64) { 279 } else { 280 });
        }
        279 => {
            // v315 -= 2;
            return Some(278);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part7(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(if (0_i64 == 0_i64) { 281 } else { 283 });
        }
        281 => {
            l.v308 = 0_i64;
            return Some(338);
        }
        282 => {
            return Some(285);
        }
        283 => {
            l.v308 = 0_i64;
            return Some(338);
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
            // function_1726d0(&g81);
            l.v316 = l.v261;
            l.v317 = (l.v28.wrapping_add(8_i64));
            l.v318 = (l.v262.wrapping_add(40_i64));
            l.v319 = ((l.v266 as i64) as i32);
            l.v320 = l.v240;
            l.v321 = l.v304;
            l.v322 = l.v305;
            l.v323 = l.v306;
            l.v324 = l.v307;
            l.v325 = l.v265;
            l.v326 = l.v264;
            return Some(291);
        }
        290 => {
            return Some(291);
        }
        291 => {
            // function_1d3d10(v327, v318);
            l.v328 = 0_i64;
            l.v154 = l.v328;
            l.v105 = l.v316;
            l.v329 = l.v317;
            l.n = ((l.v319 as i64) as i32);
            l.v330 = l.v320;
            l.v144 = l.v321;
            l.v146 = l.v322;
            l.v131 = l.v323;
            l.v132 = l.v324;
            l.v133 = l.v331;
            l.v143 = l.v332;
            l.v333 = l.v327;
            l.v334 = l.v328;
            l.v142 = l.v325;
            l.v335 = l.v326;
            return Some(293);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v137 = (l.v136 as i128);
            l.v103 = 0_i64;
            l.v101 = 0_i64;
            l.v336 = (0_i64 as u64);
            l.v337 = ((l.v336 as i64) as i8);
            l.v338 = (0_i64 as i128);
            l.v130 = (l.v103.wrapping_sub(120_i64));
            l.data = l.v131;
            l.v80 = 0_i64;
            l.v83 = (0_i64 as i128);
            l.v84 = (0_i64 as i128);
            l.v86 = l.v334;
            l.v88 = l.v131;
            l.v90 = l.v255;
            l.v92 = l.v133;
            l.v94 = l.v335;
            l.v78 = 0_i64;
            return Some(294);
        }
        294 => {
            return Some(if true { 295 } else { 329 });
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v95 = l.v92;
            l.v96 = l.v90;
            l.v97 = l.v88;
            l.v98 = ((l.v84 as i64) as i128);
            l.v99 = ((l.v83 as i64) as i128);
            l.v100 = l.v81;
            l.v93 = 0_i64;
            l.v102 = (0_i64 as i128);
            l.v104 = (0_i64 as i32);
            l.v3 = l.v105;
            l.v82 = ((l.v99 as i64) as i128);
            l.v106 = ((l.v98 as i64) as i128);
            l.v107 = ((l.v102 as i64) as i128);
            l.v108 = l.v86;
            l.v109 = l.v97;
            l.v110 = l.v96;
            l.v111 = l.v95;
            return Some(if ((l.v104 as i64) != 0_i64) { 297 } else { 319 });
        }
        297 => {
            l.v112 = (0_i64 as i128);
            l.v113 = (0_i64 as i128);
            l.v114 = (l.v104 as i64);
            l.v115 = ((l.v98 as i64) as i128);
            l.v116 = 0_i64;
            l.v117 = l.v97;
            l.v118 = l.v96;
            l.v119 = l.v95;
            return Some(if (l.v3 == 0_i64) { 298 } else { 306 });
        }
        298 => {
            l.v120 = (l.v116.wrapping_add(l.v103));
            l.v3 = l.v105;
            l.v117 = l.v131;
            l.v118 = l.v132;
            l.v119 = l.v133;
            return Some(if (0_i64 == 0_i64) { 299 } else { 305 });
        }
        299 => {
            l.v121 = (l.v120.wrapping_sub(16_i64));
            // __asm_movaps(__asm_movups(*(int128_t *)v121));
            l.v122 = (l.v120.wrapping_sub(32_i64));
            // __asm_movaps(__asm_movups(*(int128_t *)v122));
            l.v123 = (l.v120.wrapping_sub(48_i64));
            // __asm_movaps(__asm_movups(*(int128_t *)v123));
            l.v124 = (l.v120.wrapping_sub(112_i64));
            l.v125 = (0_i64 as i128);
            l.v126 = (l.v120.wrapping_sub(96_i64));
            l.v127 = (0_i64 as i128);
            l.v128 = (l.v120.wrapping_sub(80_i64));
            l.v129 = (0_i64 as i128);
            // __asm_movdqa_97(__asm_movdqu(*(int128_t *)(v120 - 64)));
            // __asm_movdqa_97(v129);
            // __asm_movdqa_97(v127);
            l.v18 = (0_i64 as i128);
            // *(int64_t *)v124 = v134;
            // *(int64_t *)(v120 - 104) = v135;
            // *(int64_t *)v126 = v134;
            // *(int64_t *)(v120 - 88) = v136;
            // *(int64_t *)v128 = v132;
            // __asm_movups_93(*(int128_t *)(v120 - 72), __asm_movups(v137));
            // *(int32_t *)(v120 - 56) = v138;
            // *(int32_t *)(v120 - 52) = v139;
            // *(int64_t *)v123 = (int64_t)v140;
            // *(int64_t *)(v120 - 40) = v141;
            // *(int64_t *)v122 = v142;
            // *(int64_t *)(v120 - 24) = v143;
            // *(int64_t *)v121 = v144;
            // *(int32_t *)(v120 - 8) = (int32_t)__asm_movss(__asm_movaps_92(v25));
            l.v145 = (0_i64 as i128);
            // *(int32_t *)(v120 - 4) = (int32_t)__asm_movss(v145);
            return Some(if (l.v146 == 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(358);
        }
        301 => {
            return Some(304);
        }
        302 => {
            // free(data);
            return Some(358);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            l.v147 = l.v119;
            l.v148 = l.v118;
            l.v149 = l.v117;
            l.v150 = 0_i64;
            l.v151 = (0_i64 as u64);
            l.v152 = (0_i64 as i128);
            l.v153 = (0_i64 as i128);
            l.v114 = 0_i64;
            l.v82 = ((l.v152 as i64) as i128);
            l.v106 = ((l.v153 as i64) as i128);
            l.v107 = (0_i64 as i128);
            l.v108 = l.v154;
            l.v109 = l.v149;
            l.v110 = l.v148;
            l.v111 = l.v147;
            return Some(307);
        }
        307 => {
            return Some(if ((l.v151 as i64) != 0_i64) { 308 } else { 318 });
        }
        308 => {
            l.v115 = ((l.v153 as i64) as i128);
            l.v116 = 0_i64;
            l.v117 = l.v149;
            l.v118 = l.v148;
            l.v119 = l.v147;
            return Some(if (l.v3 == 0_i64) { 309 } else { 317 });
        }
        309 => {
            l.v120 = (l.v116.wrapping_add(l.v103));
            l.v3 = l.v105;
            l.v117 = l.v131;
            l.v118 = l.v132;
            l.v119 = l.v133;
            return Some(if (0_i64 == 0_i64) { 310 } else { 316 });
        }
        310 => {
            l.v121 = (l.v120.wrapping_sub(16_i64));
            // __asm_movaps(__asm_movups(*(int128_t *)v121));
            l.v122 = (l.v120.wrapping_sub(32_i64));
            // __asm_movaps(__asm_movups(*(int128_t *)v122));
            l.v123 = (l.v120.wrapping_sub(48_i64));
            // __asm_movaps(__asm_movups(*(int128_t *)v123));
            l.v124 = (l.v120.wrapping_sub(112_i64));
            l.v125 = (0_i64 as i128);
            l.v126 = (l.v120.wrapping_sub(96_i64));
            l.v127 = (0_i64 as i128);
            l.v128 = (l.v120.wrapping_sub(80_i64));
            l.v129 = (0_i64 as i128);
            // __asm_movdqa_97(__asm_movdqu(*(int128_t *)(v120 - 64)));
            // __asm_movdqa_97(v129);
            // __asm_movdqa_97(v127);
            l.v18 = (0_i64 as i128);
            // *(int64_t *)v124 = v134;
            // *(int64_t *)(v120 - 104) = v135;
            // *(int64_t *)v126 = v134;
            // *(int64_t *)(v120 - 88) = v136;
            // *(int64_t *)v128 = v132;
            // __asm_movups_93(*(int128_t *)(v120 - 72), __asm_movups(v137));
            // *(int32_t *)(v120 - 56) = v138;
            // *(int32_t *)(v120 - 52) = v139;
            // *(int64_t *)v123 = (int64_t)v140;
            // *(int64_t *)(v120 - 40) = v141;
            // *(int64_t *)v122 = v142;
            // *(int64_t *)(v120 - 24) = v143;
            // *(int64_t *)v121 = v144;
            // *(int32_t *)(v120 - 8) = (int32_t)__asm_movss(__asm_movaps_92(v25));
            l.v145 = (0_i64 as i128);
            // *(int32_t *)(v120 - 4) = (int32_t)__asm_movss(v145);
            return Some(if (l.v146 == 0_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(358);
        }
        312 => {
            return Some(315);
        }
        313 => {
            // free(data);
            return Some(358);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v147 = l.v119;
            l.v148 = l.v118;
            l.v149 = l.v117;
            l.v150 = 0_i64;
            l.v151 = (0_i64 as u64);
            l.v152 = (0_i64 as i128);
            l.v153 = (0_i64 as i128);
            l.v114 = 0_i64;
            l.v82 = ((l.v152 as i64) as i128);
            l.v106 = ((l.v153 as i64) as i128);
            l.v107 = (0_i64 as i128);
            l.v108 = l.v154;
            l.v109 = l.v149;
            l.v110 = l.v148;
            l.v111 = l.v147;
            return Some(307);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v91 = l.v111;
            l.v89 = l.v110;
            l.v87 = l.v109;
            l.v85 = l.v108;
            l.v74 = ((l.v107 as i64) as i128);
            l.v73 = ((l.v106 as i64) as i128);
            l.v71 = l.v100;
            return Some(if (l.v80 == 1_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part8(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(41);
        }
        321 => {
            return Some(328);
        }
        322 => {
            l.v155 = (0_i64 as i32);
            l.v76 = l.v100;
            l.v77 = 0_i64;
            return Some(if ((l.v155 as i64) == 0_i64) { 323 } else { 325 });
        }
        323 => {
            return Some(46);
        }
        324 => {
            return Some(327);
        }
        325 => {
            l.v71 = 0_i64;
            return Some(41);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(294);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v339 = (l.v72.wrapping_add(l.v103));
            l.v340 = (0_i64 as i8);
            l.v341 = l.v339;
            l.v342 = ((l.v340 as i64) as i8);
            l.v343 = l.v72;
            return Some(if ((l.v340 as i64) >= 0_i64) { 331 } else { 332 });
        }
        331 => {
            l.v344 = 0_i64;
            l.v345 = (l.v103.wrapping_add(l.v344));
            l.v341 = l.v345;
            l.v342 = (0_i64 as i8);
            l.v343 = l.v344;
            return Some(332);
        }
        332 => {
            // *v341 = v337;
            // *(char *)(v103 + 16 + (v343 - 16 & v101)) = v337;
            l.v346 = (0_i64 as i128);
            l.v347 = 0_i64;
            l.v348 = (l.v91.wrapping_add(24_i64));
            l.v349 = (0_i64 as i128);
            // *v348 = (int128_t)__asm_movdqu_94(__asm_psubq(v349, __asm_shufpd(v346, g37, 2)));
            l.v350 = (l.v347.wrapping_add(l.v103));
            // *(int64_t *)(v350 - 136) = v146;
            // *(int64_t *)(v350 - 128) = v87;
            // *(int64_t *)(v347 + v130) = v3;
            // *(int64_t *)(v350 - 112) = v134;
            // *(int64_t *)(v350 - 104) = v135;
            // *(int64_t *)(v350 - 96) = v134;
            // *(int64_t *)(v350 - 88) = v136;
            // *(int64_t *)(v350 - 80) = v89;
            // __asm_movups_93(*(int128_t *)(v350 - 72), __asm_movups(v137));
            l.v351 = (l.v85 as i32);
            // *(int32_t *)(v350 - 56) = v351;
            // *(int32_t *)(v350 - 52) = v139;
            // *(int64_t *)(v350 - 48) = (int64_t)v140;
            // *(int64_t *)(v350 - 40) = v141;
            // *(int64_t *)(v350 - 32) = v142;
            // *(int64_t *)(v350 - 24) = v143;
            // *(int64_t *)(v350 - 16) = v144;
            // *(int32_t *)(v350 - 8) = (int32_t)__asm_movss(__asm_movaps_92(v25));
            l.v352 = (0_i64 as i128);
            // *(int32_t *)(v350 - 4) = (int32_t)__asm_movss(v352);
            l.v18 = (-2_i64 as i128);
            l.v353 = 0_i64;
            l.v354 = ((l.v352 as i64) as i128);
            l.v355 = l.v85;
            l.v356 = l.v353;
            l.v357 = l.v91;
            l.v358 = ((l.v352 as i64) as i128);
            l.v359 = l.v85;
            l.v360 = l.v353;
            l.v361 = l.v91;
            return Some(if ((l.v351 as i64) == 2_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(344);
        }
        334 => {
            return Some(337);
        }
        335 => {
            return Some(346);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v362 = (l.v268.wrapping_add(8_i64));
            l.v316 = l.v267;
            l.v317 = l.v362;
            l.v318 = l.v309;
            l.v319 = ((l.v239 as i64) as i32);
            l.v320 = l.a1;
            l.v321 = l.v259;
            l.v322 = l.v302;
            l.v323 = l.v238;
            l.v324 = l.v255;
            l.v331 = l.v268;
            l.v332 = l.v310;
            l.v327 = l.v362;
            l.v325 = l.v269;
            l.v326 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 339 } else { 341 });
        }
        339 => {
            return Some(291);
        }
        340 => {
            return Some(343);
        }
        341 => {
            l.v154 = 0_i64;
            l.v105 = l.v267;
            l.v329 = l.v362;
            l.n = ((l.v239 as i64) as i32);
            l.v330 = l.a1;
            l.v144 = l.v259;
            l.v146 = l.v302;
            l.v131 = l.v238;
            l.v132 = l.v255;
            l.v133 = l.v268;
            l.v143 = l.v310;
            l.v333 = l.v362;
            l.v334 = l.v308;
            l.v142 = l.v269;
            l.v335 = 0_i64;
            return Some(293);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(344);
        }
        344 => {
            // function_115ea40(&v16, v333);
            l.v363 = ((l.v358 as i64) as i128);
            l.v364 = l.v359;
            l.v365 = l.v360;
            l.v366 = l.v361;
            return Some(352);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v358 = ((l.v354 as i64) as i128);
            l.v359 = l.v355;
            l.v360 = l.v356;
            l.v361 = l.v357;
            l.v363 = ((l.v354 as i64) as i128);
            l.v364 = l.v355;
            l.v365 = l.v356;
            l.v366 = l.v357;
            return Some(if (0_i64 < 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(352);
        }
        348 => {
            return Some(351);
        }
        349 => {
            return Some(344);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(if ((l.v18 as i64) != -2_i64) { 353 } else { 354 });
        }
        353 => {
            // function_115f020((int64_t *)&v18);
            return Some(354);
        }
        354 => {
            l.v367 = l.v366;
            // *v367 = *v367 + 1;
            l.v31 = ((l.v363 as i64) as i128);
            l.v12 = l.v364;
            l.v11 = l.v365;
            l.v8 = l.v330;
            return Some(50);
        }
        355 => {
            return Some(356);
        }
        356 => {
            // *(char *)v377 = v374;
            // *(char *)(v378 + 16 + v3) = v374;
            l.v416 = (l.v8.wrapping_add(264_i64));
            // *v416 = *v416 - 1;
            l.v408 = l.v376;
            return Some(109);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v417 = 0_i64;
            l.v354 = ((l.v145 as i64) as i128);
            l.v355 = l.v154;
            l.v356 = l.v417;
            l.v357 = l.v133;
            l.v358 = ((l.v145 as i64) as i128);
            l.v359 = l.v154;
            l.v360 = l.v417;
            l.v361 = l.v133;
            return Some(if ((l.v138 as i64) != 2_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(346);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x115d680 | source=crates/kr-ui/src/image.rs:208 | blocks=360..364
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115d680_part9(l: &mut Locals115D680, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(363);
        }
        361 => {
            return Some(344);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x115d680 | size=4696B | source=crates/kr-ui/src/image.rs:208
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:208 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_115d680(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut l = Locals115D680 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        data: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        n: 0_i32,
        result: 0_i64,
        result2: 0_i64,
        size: 0_i32,
        size2: 0_i32,
        size3: 0_i32,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i32,
        v105: 0_i64,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_i128,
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
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i32,
        v139: 0_i32,
        v14: 0_i64,
        v140: 0_i32,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i128,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_u64,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i64,
        v155: 0_i32,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i32,
        v159: 0_i32,
        v16: 0_i64,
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
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i128,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i32,
        v185: 0_i32,
        v186: 0_i128,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i32,
        v19: 0_i32,
        v190: 0_i32,
        v191: 0_i32,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i32,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i32,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i32,
        v201: 0_i64,
        v202: 0_i32,
        v203: 0_i128,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i32,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i32,
        v210: 0_i64,
        v211: 0_i128,
        v212: 0_i64,
        v213: 0_i32,
        v214: 0_i32,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i32,
        v223: 0_i32,
        v224: 0_i32,
        v225: 0_i32,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i32,
        v23: 0_i64,
        v230: 0_i32,
        v231: 0_i128,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i32,
        v24: 0_i32,
        v240: 0_i64,
        v241: 0_i128,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i32,
        v248: 0_i32,
        v249: 0_i64,
        v25: 0_i128,
        v250: 0_i32,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i128,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i128,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i32,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i8,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i128,
        v276: 0_i128,
        v277: 0_i128,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i8,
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
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i128,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_i64,
        v314: 0_u64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i32,
        v32: 0_i128,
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
        v33: 0_u64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_u64,
        v337: 0_i8,
        v338: 0_i128,
        v339: 0_i64,
        v34: 0_u32,
        v340: 0_i8,
        v341: 0_i64,
        v342: 0_i8,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i128,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i128,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i32,
        v352: 0_i128,
        v353: 0_i64,
        v354: 0_i128,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i128,
        v359: 0_i64,
        v36: 0_i128,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i128,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i128,
        v369: 0_i32,
        v37: 0_i64,
        v370: 0_i128,
        v371: 0_i128,
        v372: 0_i64,
        v373: 0_i32,
        v374: 0_i8,
        v375: 0_i32,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i32,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_u64,
        v386: 0_i64,
        v387: 0_i128,
        v388: 0_i128,
        v389: 0_i128,
        v39: 0_i128,
        v390: 0_i64,
        v391: 0_i128,
        v392: 0_i32,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i128,
        v396: 0_i128,
        v397: 0_i32,
        v398: 0_i32,
        v399: 0_i16,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i32,
        v401: 0_i64,
        v402: 0_u64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i32,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_u32,
        v414: 0_u64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_u64,
        v48: 0_i128,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i32,
        v62: 0_i32,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u32,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_u32,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i128,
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
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i128,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_115d680_part0(&mut l, _pc),
            1 => sub_115d680_part1(&mut l, _pc),
            2 => sub_115d680_part2(&mut l, _pc),
            3 => sub_115d680_part3(&mut l, _pc),
            4 => sub_115d680_part4(&mut l, _pc),
            5 => sub_115d680_part5(&mut l, _pc),
            6 => sub_115d680_part6(&mut l, _pc),
            7 => sub_115d680_part7(&mut l, _pc),
            8 => sub_115d680_part8(&mut l, _pc),
            9 => sub_115d680_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x115cb10 | size=2028B | source=crates/kr-ui/src/image.rs:231
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_115cb10(a1: i64, a2: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut mem2: i64 = 0_i64;
    let mut mem3: Vec<u8> = Vec::new();
    let mut size: i32 = 0_i32;
    let mut size2: i32 = 0_i32;
    let mut size3: i32 = 0_i32;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: i64 = 0_i64;
    let mut v104: i128 = 0_i128;
    let mut v105: i64 = 0_i64;
    let mut v106: i128 = 0_i128;
    let mut v107: i64 = 0_i64;
    let mut v108: u64 = 0_u64;
    let mut v109: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v110: i64 = 0_i64;
    let mut v111: i64 = 0_i64;
    let mut v112: i64 = 0_i64;
    let mut v113: i64 = 0_i64;
    let mut v114: i128 = 0_i128;
    let mut v115: i64 = 0_i64;
    let mut v116: i64 = 0_i64;
    let mut v117: i64 = 0_i64;
    let mut v118: i64 = 0_i64;
    let mut v119: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v120: i64 = 0_i64;
    let mut v121: i64 = 0_i64;
    let mut v122: i64 = 0_i64;
    let mut v123: i64 = 0_i64;
    let mut v124: i64 = 0_i64;
    let mut v125: i32 = 0_i32;
    let mut v126: i32 = 0_i32;
    let mut v127: i64 = 0_i64;
    let mut v128: i64 = 0_i64;
    let mut v129: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v130: i16 = 0_i16;
    let mut v131: i64 = 0_i64;
    let mut v132: i64 = 0_i64;
    let mut v133: i64 = 0_i64;
    let mut v134: i64 = 0_i64;
    let mut v135: i64 = 0_i64;
    let mut v136: i32 = 0_i32;
    let mut v137: i32 = 0_i32;
    let mut v138: i64 = 0_i64;
    let mut v139: i32 = 0_i32;
    let mut v14: i64 = 0_i64;
    let mut v140: i64 = 0_i64;
    let mut v141: i64 = 0_i64;
    let mut v142: i64 = 0_i64;
    let mut v143: i64 = 0_i64;
    let mut v144: i32 = 0_i32;
    let mut v145: i32 = 0_i32;
    let mut v146: i64 = 0_i64;
    let mut v147: i128 = 0_i128;
    let mut v148: i64 = 0_i64;
    let mut v149: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v150: i64 = 0_i64;
    let mut v151: i64 = 0_i64;
    let mut v152: i64 = 0_i64;
    let mut v153: i64 = 0_i64;
    let mut v154: i128 = 0_i128;
    let mut v155: i128 = 0_i128;
    let mut v156: i128 = 0_i128;
    let mut v157: i64 = 0_i64;
    let mut v158: i64 = 0_i64;
    let mut v159: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v160: i128 = 0_i128;
    let mut v161: i32 = 0_i32;
    let mut v162: i64 = 0_i64;
    let mut v163: i64 = 0_i64;
    let mut v164: i16 = 0_i16;
    let mut v165: i16 = 0_i16;
    let mut v166: i64 = 0_i64;
    let mut v167: i64 = 0_i64;
    let mut v168: i128 = 0_i128;
    let mut v169: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v170: i128 = 0_i128;
    let mut v171: i64 = 0_i64;
    let mut v172: i64 = 0_i64;
    let mut v173: i64 = 0_i64;
    let mut v174: i64 = 0_i64;
    let mut v175: i64 = 0_i64;
    let mut v176: i16 = 0_i16;
    let mut v177: i16 = 0_i16;
    let mut v178: i16 = 0_i16;
    let mut v179: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v180: i64 = 0_i64;
    let mut v181: i64 = 0_i64;
    let mut v182: i64 = 0_i64;
    let mut v183: i64 = 0_i64;
    let mut v184: i128 = 0_i128;
    let mut v185: i128 = 0_i128;
    let mut v186: u64 = 0_u64;
    let mut v187: i64 = 0_i64;
    let mut v188: i64 = 0_i64;
    let mut v189: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v190: i128 = 0_i128;
    let mut v191: i128 = 0_i128;
    let mut v192: i128 = 0_i128;
    let mut v193: i128 = 0_i128;
    let mut v194: i16 = 0_i16;
    let mut v195: i64 = 0_i64;
    let mut v196: i64 = 0_i64;
    let mut v197: i16 = 0_i16;
    let mut v198: i128 = 0_i128;
    let mut v199: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v200: i64 = 0_i64;
    let mut v201: i128 = 0_i128;
    let mut v202: i128 = 0_i128;
    let mut v203: i64 = 0_i64;
    let mut v204: i64 = 0_i64;
    let mut v205: i64 = 0_i64;
    let mut v206: i64 = 0_i64;
    let mut v207: i64 = 0_i64;
    let mut v208: i64 = 0_i64;
    let mut v209: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v210: i64 = 0_i64;
    let mut v211: i64 = 0_i64;
    let mut v212: i64 = 0_i64;
    let mut v213: i64 = 0_i64;
    let mut v214: i64 = 0_i64;
    let mut v215: i64 = 0_i64;
    let mut v216: i64 = 0_i64;
    let mut v217: i64 = 0_i64;
    let mut v218: i64 = 0_i64;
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
    let mut v35: i32 = 0_i32;
    let mut v36: i32 = 0_i32;
    let mut v37: i32 = 0_i32;
    let mut v38: i32 = 0_i32;
    let mut v39: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i16 = 0_i16;
    let mut v46: i16 = 0_i16;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i32 = 0_i32;
    let mut v67: i32 = 0_i32;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i16 = 0_i16;
    let mut v72: i64 = 0_i64;
    let mut v73: i128 = 0_i128;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i32 = 0_i32;
    let mut v92: u64 = 0_u64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab115d2c8,
        Lab115cbd4,
        Lab115d2d6,
        Lab115cbf6,
        Lab115d2e2,
        Lab115d2ef,
        Lab115d070,
        Lab115d07c,
        Lab115d290,
        Lab115d096,
        Lab115cce4,
        Lab115d1c6,
        Lab115cc7d,
        Lab115cf6b,
        Lab115ccac,
        Lab115ce24,
        Lab115ce15,
        Lab115cfe0,
        Lab115d06a,
        Lab115d053,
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
                v4 = (0_i64 as u64);
                v5 = (v4 as i64);
                v6 = v3;
                if ((v4 as i64) > v3) {
                    v15 = 0_i64;
                    v12 = 0_i64;
                    v16 = (v12.wrapping_add(v15));
                    v17 = 0_i64;
                    v13 = 0_i64;
                    if (0_i64 == 0_i64) {
                        if (v13 < 0_i64) {
                            panic!("capacity overflow");
                        }
                        v11 = 0_i64;
                        v8 = 0_i64;
                        v10 = 1_i64;
                        if (v13 == 0_i64) {
                            { _block = CfgBlock::Lab115cbd4; continue; }
                        } else {
                            size = (v13 as i32);
                            mem = vec![0u8; ((size as i64) as usize).min(65536)];
                            v9 = v13;
                            v7 = v17;
                            if mem.is_empty() {
                                { _block = CfgBlock::Lab115d2e2; continue; }
                            } else {
                                // memcpy: memcpy(mem, (int64_t *)v17, size);
                                v11 = v13;
                                v8 = v13;
                                v10 = (mem.len() as i64);
                                { _block = CfgBlock::Lab115cbd4; continue; }
                            }
                        }
                    } else {
                        { _block = CfgBlock::Lab115cbd4; continue; }
                    }
                } else {
                    { _block = CfgBlock::Lab115d2c8; continue; }
                }
                _block = CfgBlock::Lab115d2c8;
                continue;
            }
            CfgBlock::Lab115d2c8 => {
                panic!("index out of bounds");
                v19 = v18;
                v21 = v20;
                v22 = v5;
                v23 = v6;
                v25 = v24;
                { _block = CfgBlock::Lab115d2d6; continue; }
                _block = CfgBlock::Lab115cbd4;
                continue;
            }
            CfgBlock::Lab115cbd4 => {
                v140 = 0_i64;
                v121 = v140;
                if (0_i64 != 1_i64) {
                    v218 = 0_i64;
                    v121 = v218;
                    v52 = v13;
                    v58 = v15;
                    v60 = v140;
                    if (v218 != 0_i64) {
                        { _block = CfgBlock::Lab115cbf6; continue; }
                    } else {
                        { _block = CfgBlock::Lab115d070; continue; }
                    }
                } else {
                    { _block = CfgBlock::Lab115cbf6; continue; }
                }
                _block = CfgBlock::Lab115d2d6;
                continue;
            }
            CfgBlock::Lab115d2d6 => {
                panic!("index out of bounds");
                v9 = v21;
                v7 = v25;
                { _block = CfgBlock::Lab115d2e2; continue; }
                _block = CfgBlock::Lab115cbf6;
                continue;
            }
            CfgBlock::Lab115cbf6 => {
                v138 = v121;
                if (0_i64 != 0_i64) {
                    // function_1726d0(&g76);
                    v148 = v13;
                    v149 = v10;
                    v151 = v140;
                    { _block = CfgBlock::Lab115d290; continue; }
                } else {
                    // *v138 = -1;
                    v120 = (v121.wrapping_add(8_i64));
                    v207 = (v121.wrapping_add(40_i64));
                    v208 = 0_i64;
                    // *v207 = v208;
                    v113 = 0_i64;
                    if (v113 == 0_i64) {
                        // *v138 = 0;
                        v94 = v10;
                        v95 = 0_i64;
                        v96 = 0_i64;
                        { _block = CfgBlock::Lab115d1c6; continue; }
                    } else {
                        // *(int64_t *)(v113 + 88) = v208;
                        v139 = (0_i64 as i32);
                        if ((v139 as i64) == 0_i64) {
                            v209 = 0_i64;
                            v210 = v209;
                            v211 = 0_i64;
                            v212 = (v211.wrapping_add(1_i64));
                            // *v210 = v212;
                            v119 = v209;
                            v19 = v209;
                            v21 = v8;
                            v22 = v10;
                            v23 = v120;
                            v25 = v121;
                            if (0_i64 == 0_i64) {
                                { _block = CfgBlock::Lab115cc7d; continue; }
                            } else {
                                { _block = CfgBlock::Lab115d2d6; continue; }
                            }
                        } else {
                            v213 = (v113.wrapping_add(64_i64));
                            if ((v139 as i64) != 1_i64) {
                                v119 = 0_i64;
                                { _block = CfgBlock::Lab115cc7d; continue; }
                            } else {
                                v214 = 0_i64;
                                v215 = v214;
                                v216 = 0_i64;
                                v217 = (v216.wrapping_add(1_i64));
                                // *v215 = v217;
                                v119 = v214;
                                v19 = v214;
                                v21 = v8;
                                v22 = v10;
                                v23 = v120;
                                v25 = v121;
                                if (0_i64 == 0_i64) {
                                    { _block = CfgBlock::Lab115cc7d; continue; }
                                } else {
                                    { _block = CfgBlock::Lab115d2d6; continue; }
                                }
                            }
                        }
                    }
                }
                _block = CfgBlock::Lab115d2e2;
                continue;
            }
            CfgBlock::Lab115d2e2 => {
                panic!("allocation failed");
                v28 = v7;
                _block = CfgBlock::Lab115d2ef;
                continue;
            }
            CfgBlock::Lab115d2ef => {
                panic!("allocation failed");
                _block = CfgBlock::Lab115d070;
                continue;
            }
            CfgBlock::Lab115d070 => {
                // function_225610(&g150);
                v30 = v29;
                v32 = v31;
                v34 = v33;
                v36 = ((v35 as i64) as i32);
                v38 = ((v37 as i64) as i32);
                v40 = v39;
                v42 = v41;
                v44 = v43;
                v46 = ((v45 as i64) as i16);
                v48 = v47;
                v50 = ((v49 as i64) as i128);
                v51 = v52;
                v54 = v53;
                v56 = v55;
                v57 = v58;
                v59 = v60;
                { _block = CfgBlock::Lab115d07c; continue; }
                _block = CfgBlock::Lab115d07c;
                continue;
            }
            CfgBlock::Lab115d07c => {
                v61 = ((v50 as i64) as i128);
                v62 = (0_i64 as i128);
                // __asm_movq_95(v48, v62);
                v63 = v30;
                v64 = v32;
                v65 = v34;
                v66 = ((v36 as i64) as i32);
                v67 = ((v38 as i64) as i32);
                v68 = v40;
                v69 = v42;
                v70 = v44;
                v71 = ((v46 as i64) as i16);
                v72 = v48;
                v73 = ((v62 as i64) as i128);
                v74 = v51;
                v75 = -1_i64;
                v76 = 0_i64;
                v77 = v54;
                v78 = v56;
                v79 = v57;
                v80 = v59;
                v81 = -1_i64;
                { _block = CfgBlock::Lab115d096; continue; }
                _block = CfgBlock::Lab115d290;
                continue;
            }
            CfgBlock::Lab115d290 => {
                v206 = 0_i64;
                v122 = v141;
                v123 = v142;
                v124 = v143;
                v125 = ((v144 as i64) as i32);
                v126 = ((v145 as i64) as i32);
                v127 = v146;
                v106 = ((v147 as i64) as i128);
                v98 = v206;
                v5 = v149;
                v128 = v150;
                v134 = v151;
                v105 = v150;
                v29 = v141;
                v31 = v142;
                v33 = v143;
                v35 = ((v144 as i64) as i32);
                v37 = ((v145 as i64) as i32);
                v39 = v146;
                v49 = ((v147 as i64) as i128);
                v52 = v148;
                v58 = v15;
                v60 = v151;
                if (v206 != 0_i64) {
                    { _block = CfgBlock::Lab115cce4; continue; }
                } else {
                    { _block = CfgBlock::Lab115d070; continue; }
                }
                _block = CfgBlock::Lab115d096;
                continue;
            }
            CfgBlock::Lab115d096 => {
                v82 = (v79.wrapping_add(v12));
                // __asm_movq_95(v63, v73);
                v83 = (v82.wrapping_add(112_i64));
                v84 = 0_i64;
                if (v84 != 0_i64) {
                    v85 = v84;
                    v86 = 0_i64;
                    // *v85 = v86;
                    if (v86 == 0_i64) {
                        // function_115d5f0(*v83);
                    }
                }
                // *v83 = v68;
                // *(int64_t *)(v82 + 120) = 0x7ff8000000000000;
                v87 = (v82.wrapping_add(24_i64));
                if (0_i64 >= 1_i64) {
                    // free((int64_t *)*(int64_t *)(v82 + 32));
                }
                v88 = (v82.wrapping_add(48_i64));
                v89 = (v82.wrapping_add(56_i64));
                if (0_i64 >= 1_i64) {
                    // free((int64_t *)*v89);
                }
                // *v87 = v75;
                // *(int64_t *)(v82 + 32) = (int64_t)v71;
                // *(int64_t *)(v82 + 40) = v75;
                // *v88 = v81;
                // *v89 = v70;
                // *(int64_t *)(v82 + 64) = v81;
                // *(int64_t *)(v82 + 72) = __asm_movsd_99(__asm_movsd(v72));
                // *(int64_t *)(v82 + 136) = v76;
                v90 = 0_i64;
                // __asm_movss_100(v66);
                // __asm_movss_100(v67);
                // function_115d680(v80, v90, (int64_t)&v91, v74, v77, v78);
                v92 = (0_i64 as u64);
                v19 = v74;
                v21 = v90;
                v22 = (v92 as i64);
                v23 = v3;
                v26 = v77;
                v27 = v78;
                v25 = v81;
                if ((v92 as i64) > v3) {
                    // __asm_ucomisd_98(__asm_movsd(v72), v63);
                    v93 = 0_i64;
                    // *(char *)(v79 + 159 + v93) = 1;
                    v94 = v64;
                    v95 = v93;
                    v96 = v69;
                    { _block = CfgBlock::Lab115d1c6; continue; }
                } else {
                    { _block = CfgBlock::Lab115d2d6; continue; }
                }
                _block = CfgBlock::Lab115cce4;
                continue;
            }
            CfgBlock::Lab115cce4 => {
                v97 = v98;
                v99 = 0_i64;
                if (v99 >= 9223372036854775807_i64) {
                    // function_172700(&g82);
                    v18 = v99;
                    v20 = v8;
                    v6 = 0_i64;
                    v24 = v105;
                    { _block = CfgBlock::Lab115d2c8; continue; }
                } else {
                    // *v97 = v99 + 1;
                    v104 = ((v106 as i64) as i128);
                    v103 = v99;
                    v100 = v15;
                    if (0_i64 == 0_i64) {
                        { _block = CfgBlock::Lab115cf6b; continue; }
                    } else {
                        if (v8 < 17_i64) {
                            if (v8 < 8_i64) {
                                { _block = CfgBlock::Lab115ce24; continue; }
                            } else {
                                v102 = v107;
                                { _block = CfgBlock::Lab115ce24; continue; }
                            }
                        } else {
                            v108 = ((v8.wrapping_sub(17_i64)) as u64);
                            if ((v108 as i64) < 16_i64) {
                                v101 = 0_i64;
                                { _block = CfgBlock::Lab115ce15; continue; }
                            } else {
                                v109 = 0_i64;
                                v110 = v109;
                                while (v109 != 0_i64) {
                                    v109 = (v110.wrapping_sub(2_i64));
                                    v110 = v109;
                                }
                                v101 = v109;
                                if (0_i64 == 0_i64) {
                                    v101 = v109;
                                    { _block = CfgBlock::Lab115ce15; continue; }
                                } else {
                                    { _block = CfgBlock::Lab115ce15; continue; }
                                }
                            }
                        }
                    }
                }
                _block = CfgBlock::Lab115d1c6;
                continue;
            }
            CfgBlock::Lab115d1c6 => {
                v111 = v95;
                if (v11 != 0_i64) {
                    // free((int64_t *)v94);
                    v111 = 0_i64;
                }
                return 0_i64;
                _block = CfgBlock::Lab115cc7d;
                continue;
            }
            CfgBlock::Lab115cc7d => {
                v112 = 0_i64;
                v114 = (0_i64 as i128);
                v115 = 0_i64;
                v116 = 0_i64;
                if (v116 == 0_i64) {
                    { _block = CfgBlock::Lab115ccac; continue; }
                } else {
                    v117 = v116;
                    v118 = 0_i64;
                    // *v117 = v118;
                    v19 = v119;
                    v21 = v8;
                    v22 = v116;
                    v23 = v120;
                    v25 = v121;
                    if (v118 < 1_i64) {
                        { _block = CfgBlock::Lab115d2d6; continue; }
                    } else {
                        { _block = CfgBlock::Lab115ccac; continue; }
                    }
                }
                _block = CfgBlock::Lab115cf6b;
                continue;
            }
            CfgBlock::Lab115cf6b => {
                // *v97 = v99;
                v30 = v122;
                v32 = v123;
                v34 = v124;
                v36 = ((v125 as i64) as i32);
                v38 = ((v126 as i64) as i32);
                v40 = v127;
                v42 = v128;
                v44 = v129;
                v46 = ((v130 as i64) as i16);
                v48 = v131;
                v50 = ((v104 as i64) as i128);
                v51 = v103;
                v54 = v132;
                v56 = v133;
                v57 = v100;
                v59 = v134;
                { _block = CfgBlock::Lab115d07c; continue; }
                _block = CfgBlock::Lab115ccac;
                continue;
            }
            CfgBlock::Lab115ccac => {
                v135 = 0_i64;
                v136 = (v112 as i32);
                v137 = (v115 as i32);
                // *v138 = *v138 + 1;
                v91 = ((v139 as i64) as i32);
                v122 = v15;
                v123 = v10;
                v124 = v135;
                v125 = ((v136 as i64) as i32);
                v126 = ((v137 as i64) as i32);
                v127 = v116;
                v106 = ((v114 as i64) as i128);
                v98 = v140;
                v5 = v116;
                v128 = v113;
                v134 = a1;
                v105 = v121;
                v141 = v15;
                v142 = v10;
                v143 = v135;
                v144 = ((v136 as i64) as i32);
                v145 = ((v137 as i64) as i32);
                v146 = v116;
                v147 = ((v114 as i64) as i128);
                v148 = v119;
                v149 = v116;
                v150 = v113;
                v151 = a1;
                if (0_i64 != 1_i64) {
                    { _block = CfgBlock::Lab115d290; continue; }
                } else {
                    { _block = CfgBlock::Lab115cce4; continue; }
                }
                _block = CfgBlock::Lab115ce24;
                continue;
            }
            CfgBlock::Lab115ce24 => {
                v152 = 0_i64;
                v153 = 0_i64;
                v154 = (0_i64 as i128);
                v155 = (0_i64 as i128);
                v156 = (0_i64 as i128);
                v157 = 0_i64;
                v158 = 0_i64;
                v159 = (0_i64 as i128);
                v160 = (0_i64 as i128);
                v161 = (0_i64 as i32);
                v163 = v162;
                v165 = ((v164 as i64) as i16);
                v167 = v166;
                v168 = ((v155 as i64) as i128);
                v169 = ((v156 as i64) as i128);
                v170 = ((v159 as i64) as i128);
                if ((v161 as i64) != 0_i64) {
                    v184 = (0_i64 as i128);
                    v185 = (0_i64 as i128);
                    v172 = (v161 as i64);
                    v198 = ((v156 as i64) as i128);
                    v186 = (0_i64 as u64);
                    v187 = 0_i64;
                    v180 = v166;
                    if (v8 == 0_i64) {
                        v180 = v8;
                        if (({ let _d = 536870912_i64; if _d == 0 { 0_i64 } else { (v186 as i64).wrapping_rem(_d) } }) == 0_i64) {
                            v193 = (0_i64 as i128);
                            // __asm_movq_95(v8, v193);
                            if (0_i64 == -1_i64) {
                                v194 = (v172 as i16);
                                v176 = ((v194 as i64) as i16);
                                v173 = -1_i64;
                                v177 = ((v194 as i64) as i16);
                                v174 = -1_i64;
                                if (0_i64 != -1_i64) {
                                    { _block = CfgBlock::Lab115cfe0; continue; }
                                } else {
                                    { _block = CfgBlock::Lab115d06a; continue; }
                                }
                            } else {
                                v195 = 0_i64;
                                if (v195 == 0_i64) {
                                    v176 = (1_i64 as i16);
                                    v173 = 0_i64;
                                    v177 = (1_i64 as i16);
                                    v174 = 0_i64;
                                    if (0_i64 != -1_i64) {
                                        { _block = CfgBlock::Lab115cfe0; continue; }
                                    } else {
                                        { _block = CfgBlock::Lab115d06a; continue; }
                                    }
                                } else {
                                    v196 = 0_i64;
                                    size2 = (v195 as i32);
                                    mem2 = 0_i64;
                                    v9 = v195;
                                    v7 = -1_i64;
                                    if (mem2 == 0_i64) {
                                        { _block = CfgBlock::Lab115d2e2; continue; }
                                    } else {
                                        v197 = (mem2 as i16);
                                        // memcpy: memcpy(mem2, (int64_t *)v196, size2);
                                        v176 = ((v197 as i64) as i16);
                                        v173 = v195;
                                        v183 = v122;
                                        v182 = v196;
                                        v178 = ((v197 as i64) as i16);
                                        v175 = v195;
                                        v171 = -1_i64;
                                        if (0_i64 == -1_i64) {
                                            { _block = CfgBlock::Lab115d053; continue; }
                                        } else {
                                            { _block = CfgBlock::Lab115cfe0; continue; }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    v181 = v180;
                    v188 = 0_i64;
                    v189 = (0_i64 as u64);
                    v190 = (0_i64 as i128);
                    v191 = (0_i64 as i128);
                    v192 = (0_i64 as i128);
                    v179 = v181;
                    while ((v189 as i64) != 0_i64) {
                        v172 = 0_i64;
                        v198 = ((v191 as i64) as i128);
                        v186 = (0_i64 as u64);
                        v187 = 0_i64;
                        v180 = v179;
                        if (v8 == 0_i64) {
                            v180 = v8;
                            if (({ let _d = 536870912_i64; if _d == 0 { 0_i64 } else { (v186 as i64).wrapping_rem(_d) } }) == 0_i64) {
                                v193 = (0_i64 as i128);
                                // __asm_movq_95(v8, v193);
                                if (0_i64 == -1_i64) {
                                    v194 = (v172 as i16);
                                    v176 = ((v194 as i64) as i16);
                                    v173 = -1_i64;
                                    v177 = ((v194 as i64) as i16);
                                    v174 = -1_i64;
                                    if (0_i64 != -1_i64) {
                                        { _block = CfgBlock::Lab115cfe0; continue; }
                                    } else {
                                        { _block = CfgBlock::Lab115d06a; continue; }
                                    }
                                } else {
                                    v195 = 0_i64;
                                    if (v195 == 0_i64) {
                                        v176 = (1_i64 as i16);
                                        v173 = 0_i64;
                                        v177 = (1_i64 as i16);
                                        v174 = 0_i64;
                                        if (0_i64 != -1_i64) {
                                            { _block = CfgBlock::Lab115cfe0; continue; }
                                        } else {
                                            { _block = CfgBlock::Lab115d06a; continue; }
                                        }
                                    } else {
                                        v196 = 0_i64;
                                        size2 = (v195 as i32);
                                        mem2 = 0_i64;
                                        v9 = v195;
                                        v7 = -1_i64;
                                        if (mem2 == 0_i64) {
                                            { _block = CfgBlock::Lab115d2e2; continue; }
                                        } else {
                                            v197 = (mem2 as i16);
                                            // memcpy: memcpy(mem2, (int64_t *)v196, size2);
                                            v176 = ((v197 as i64) as i16);
                                            v173 = v195;
                                            v183 = v122;
                                            v182 = v196;
                                            v178 = ((v197 as i64) as i16);
                                            v175 = v195;
                                            v171 = -1_i64;
                                            if (0_i64 == -1_i64) {
                                                { _block = CfgBlock::Lab115d053; continue; }
                                            } else {
                                                { _block = CfgBlock::Lab115cfe0; continue; }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        v181 = v180;
                        v188 = 0_i64;
                        v189 = (0_i64 as u64);
                        v190 = (0_i64 as i128);
                        v191 = (0_i64 as i128);
                        v192 = (0_i64 as i128);
                        v179 = v181;
                    }
                    v163 = v153;
                    v165 = (v172 as i16);
                    v167 = v181;
                    v168 = ((v190 as i64) as i128);
                    v169 = ((v191 as i64) as i128);
                    v170 = ((v192 as i64) as i128);
                }
                v199 = (0_i64 as i128);
                v129 = v163;
                v130 = ((v165 as i64) as i16);
                v131 = v167;
                v104 = ((v160 as i64) as i128);
                v103 = v152;
                v132 = 0_i64;
                v133 = v102;
                v100 = v122;
                while (0_i64 == 0_i64) {
                    v200 = (v157.wrapping_add(16_i64));
                    v157 = v200;
                    v201 = ((v169 as i64) as i128);
                    v202 = ((v168 as i64) as i128);
                    v203 = v167;
                    v158 = 0_i64;
                    v159 = (0_i64 as i128);
                    v160 = (0_i64 as i128);
                    v161 = (0_i64 as i32);
                    v167 = v203;
                    v168 = ((v202 as i64) as i128);
                    v169 = ((v201 as i64) as i128);
                    v170 = ((v159 as i64) as i128);
                    if ((v161 as i64) != 0_i64) {
                        v184 = (0_i64 as i128);
                        v185 = (0_i64 as i128);
                        v172 = (v161 as i64);
                        v198 = ((v201 as i64) as i128);
                        v186 = (0_i64 as u64);
                        v187 = 0_i64;
                        v180 = v203;
                        if (v8 == 0_i64) {
                            v180 = v8;
                            if (({ let _d = 536870912_i64; if _d == 0 { 0_i64 } else { (v186 as i64).wrapping_rem(_d) } }) == 0_i64) {
                                v193 = (0_i64 as i128);
                                // __asm_movq_95(v8, v193);
                                if (0_i64 == -1_i64) {
                                    v194 = (v172 as i16);
                                    v176 = ((v194 as i64) as i16);
                                    v173 = -1_i64;
                                    v177 = ((v194 as i64) as i16);
                                    v174 = -1_i64;
                                    if (0_i64 != -1_i64) {
                                        { _block = CfgBlock::Lab115cfe0; continue; }
                                    } else {
                                        { _block = CfgBlock::Lab115d06a; continue; }
                                    }
                                } else {
                                    v195 = 0_i64;
                                    if (v195 == 0_i64) {
                                        v176 = (1_i64 as i16);
                                        v173 = 0_i64;
                                        v177 = (1_i64 as i16);
                                        v174 = 0_i64;
                                        if (0_i64 != -1_i64) {
                                            { _block = CfgBlock::Lab115cfe0; continue; }
                                        } else {
                                            { _block = CfgBlock::Lab115d06a; continue; }
                                        }
                                    } else {
                                        v196 = 0_i64;
                                        size2 = (v195 as i32);
                                        mem2 = 0_i64;
                                        v9 = v195;
                                        v7 = -1_i64;
                                        if (mem2 == 0_i64) {
                                            { _block = CfgBlock::Lab115d2e2; continue; }
                                        } else {
                                            v197 = (mem2 as i16);
                                            // memcpy: memcpy(mem2, (int64_t *)v196, size2);
                                            v176 = ((v197 as i64) as i16);
                                            v173 = v195;
                                            v183 = v122;
                                            v182 = v196;
                                            v178 = ((v197 as i64) as i16);
                                            v175 = v195;
                                            v171 = -1_i64;
                                            if (0_i64 == -1_i64) {
                                                { _block = CfgBlock::Lab115d053; continue; }
                                            } else {
                                                { _block = CfgBlock::Lab115cfe0; continue; }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        v181 = v180;
                        v188 = 0_i64;
                        v189 = (0_i64 as u64);
                        v190 = (0_i64 as i128);
                        v191 = (0_i64 as i128);
                        v192 = (0_i64 as i128);
                        v179 = v181;
                        while ((v189 as i64) != 0_i64) {
                            v172 = 0_i64;
                            v198 = ((v191 as i64) as i128);
                            v186 = (0_i64 as u64);
                            v187 = 0_i64;
                            v180 = v179;
                            if (v8 == 0_i64) {
                                v180 = v8;
                                if (({ let _d = 536870912_i64; if _d == 0 { 0_i64 } else { (v186 as i64).wrapping_rem(_d) } }) == 0_i64) {
                                    v193 = (0_i64 as i128);
                                    // __asm_movq_95(v8, v193);
                                    if (0_i64 == -1_i64) {
                                        v194 = (v172 as i16);
                                        v176 = ((v194 as i64) as i16);
                                        v173 = -1_i64;
                                        v177 = ((v194 as i64) as i16);
                                        v174 = -1_i64;
                                        if (0_i64 != -1_i64) {
                                            { _block = CfgBlock::Lab115cfe0; continue; }
                                        } else {
                                            { _block = CfgBlock::Lab115d06a; continue; }
                                        }
                                    } else {
                                        v195 = 0_i64;
                                        if (v195 == 0_i64) {
                                            v176 = (1_i64 as i16);
                                            v173 = 0_i64;
                                            v177 = (1_i64 as i16);
                                            v174 = 0_i64;
                                            if (0_i64 != -1_i64) {
                                                { _block = CfgBlock::Lab115cfe0; continue; }
                                            } else {
                                                { _block = CfgBlock::Lab115d06a; continue; }
                                            }
                                        } else {
                                            v196 = 0_i64;
                                            size2 = (v195 as i32);
                                            mem2 = 0_i64;
                                            v9 = v195;
                                            v7 = -1_i64;
                                            if (mem2 == 0_i64) {
                                                { _block = CfgBlock::Lab115d2e2; continue; }
                                            } else {
                                                v197 = (mem2 as i16);
                                                // memcpy: memcpy(mem2, (int64_t *)v196, size2);
                                                v176 = ((v197 as i64) as i16);
                                                v173 = v195;
                                                v183 = v122;
                                                v182 = v196;
                                                v178 = ((v197 as i64) as i16);
                                                v175 = v195;
                                                v171 = -1_i64;
                                                if (0_i64 == -1_i64) {
                                                    { _block = CfgBlock::Lab115d053; continue; }
                                                } else {
                                                    { _block = CfgBlock::Lab115cfe0; continue; }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            v181 = v180;
                            v188 = 0_i64;
                            v189 = (0_i64 as u64);
                            v190 = (0_i64 as i128);
                            v191 = (0_i64 as i128);
                            v192 = (0_i64 as i128);
                            v179 = v181;
                        }
                        v163 = v153;
                        v165 = (v172 as i16);
                        v167 = v181;
                        v168 = ((v190 as i64) as i128);
                        v169 = ((v191 as i64) as i128);
                        v170 = ((v192 as i64) as i128);
                    }
                    v199 = (0_i64 as i128);
                    v129 = v163;
                    v130 = ((v165 as i64) as i16);
                    v131 = v167;
                    v104 = ((v160 as i64) as i128);
                    v103 = v152;
                    v132 = 0_i64;
                    v133 = v102;
                    v100 = v122;
                }
                { _block = CfgBlock::Lab115cf6b; continue; }
                _block = CfgBlock::Lab115ce15;
                continue;
            }
            CfgBlock::Lab115ce15 => {
                v102 = v101;
                { _block = CfgBlock::Lab115ce24; continue; }
                _block = CfgBlock::Lab115cfe0;
                continue;
            }
            CfgBlock::Lab115cfe0 => {
                v204 = 0_i64;
                v183 = v122;
                v182 = 1_i64;
                v178 = ((v176 as i64) as i16);
                v175 = v173;
                v171 = 0_i64;
                if (v204 == 0_i64) {
                    { _block = CfgBlock::Lab115d053; continue; }
                } else {
                    v205 = 0_i64;
                    size3 = (v204 as i32);
                    mem3 = vec![0u8; ((size3 as i64) as usize).min(65536)];
                    v28 = v204;
                    if mem3.is_empty() {
                        { _block = CfgBlock::Lab115d2ef; continue; }
                    } else {
                        // memcpy: memcpy(mem3, (int64_t *)v205, size3);
                        v183 = v205;
                        v182 = (mem3.len() as i64);
                        v178 = ((v176 as i64) as i16);
                        v175 = v173;
                        v171 = v204;
                        { _block = CfgBlock::Lab115d053; continue; }
                    }
                }
                _block = CfgBlock::Lab115d06a;
                continue;
            }
            CfgBlock::Lab115d06a => {
                // *v97 = v99;
                v63 = v122;
                v64 = v123;
                v65 = v124;
                v66 = ((v125 as i64) as i32);
                v67 = ((v126 as i64) as i32);
                v68 = v127;
                v69 = v128;
                v70 = v153;
                v71 = ((v177 as i64) as i16);
                v72 = v8;
                v73 = ((v193 as i64) as i128);
                v74 = v99;
                v75 = v174;
                v76 = 0_i64;
                v77 = 0_i64;
                v78 = v102;
                v79 = v122;
                v80 = v134;
                v81 = -1_i64;
                { _block = CfgBlock::Lab115d096; continue; }
                _block = CfgBlock::Lab115d053;
                continue;
            }
            CfgBlock::Lab115d053 => {
                // *v97 = v99;
                v30 = v183;
                v32 = v123;
                v34 = v124;
                v36 = ((v125 as i64) as i32);
                v38 = ((v126 as i64) as i32);
                v40 = v127;
                v42 = v128;
                v44 = v182;
                v46 = ((v178 as i64) as i16);
                v48 = v8;
                v50 = ((v193 as i64) as i128);
                v51 = v99;
                v54 = 0_i64;
                v56 = v102;
                v57 = v122;
                v59 = v134;
                if (v175 == -2_i64) {
                    { _block = CfgBlock::Lab115d07c; continue; }
                } else {
                    v29 = v183;
                    v31 = v123;
                    v33 = v124;
                    v35 = ((v125 as i64) as i32);
                    v37 = ((v126 as i64) as i32);
                    v39 = v127;
                    v41 = v128;
                    v43 = v182;
                    v45 = ((v178 as i64) as i16);
                    v47 = v8;
                    v49 = ((v193 as i64) as i128);
                    v52 = v99;
                    v53 = 0_i64;
                    v55 = v102;
                    v58 = v122;
                    v60 = v134;
                    v63 = v183;
                    v64 = v123;
                    v65 = v124;
                    v66 = ((v125 as i64) as i32);
                    v67 = ((v126 as i64) as i32);
                    v68 = v127;
                    v69 = v128;
                    v70 = v182;
                    v71 = ((v178 as i64) as i16);
                    v72 = v8;
                    v73 = ((v193 as i64) as i128);
                    v74 = v99;
                    v75 = v175;
                    v76 = 0_i64;
                    v77 = 0_i64;
                    v78 = v102;
                    v79 = v122;
                    v80 = v134;
                    v81 = v171;
                    if (v175 != -3_i64) {
                        { _block = CfgBlock::Lab115d096; continue; }
                    } else {
                        { _block = CfgBlock::Lab115d070; continue; }
                    }
                }
                break;
            }
        }
    }
    0_i64
}

// evidence=native-exact | addr=0x11aa6c0 | size=868B | source=crates/kr-ui/src/image.rs:231 | panic_locs=1
pub fn sub_11aa6c0() {
    todo!()
}

// evidence=retdec-exact | addr=0x115be50 | size=1087B | source=crates/kr-ui/src/image.rs:317
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_115be50(a1: i64, a2: i64, data: i64, a4: i64, a5: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut mem2: Vec<u8> = Vec::new();
    let mut mem3: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut size: i32 = 0_i32;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: u64 = 0_u64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: u64 = 0_u64;
    let mut v37: u64 = 0_u64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i64 = 0_i64;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab115be99,
        Lab115bf41,
        Lab115c267,
        Lab115c08f,
        Lab115c276,
        Lab115c25b,
        Lab115c0fd,
        Lab115c1d9,
        Lab115c10a,
        Lab115c1fa,
        Lab115c1ec,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = (a1.wrapping_add(48_i64));
                if (a5 == 0_i64) {
                    return 0_i64;
                }
                v4 = 0_i64;
                if (a4 < 5_i64) {
                    { _block = CfgBlock::Lab115be99; continue; }
                } else {
                    if (0_i64 == 0_i64) {
                        { _block = CfgBlock::Lab115bf41; continue; }
                    } else {
                        { _block = CfgBlock::Lab115be99; continue; }
                    }
                }
                _block = CfgBlock::Lab115be99;
                continue;
            }
            CfgBlock::Lab115be99 => {
                v5 = (a1.wrapping_add(248_i64));
                v6 = 0_i64;
                if (v6 == 0_i64) {
                    if (a4 >= 0_i64) {
                        size = (a4 as i32);
                        mem = vec![0u8; ((size as i64) as usize).min(65536)];
                        v14 = a4;
                        v8 = a4;
                        if mem.is_empty() {
                            { _block = CfgBlock::Lab115c276; continue; }
                        } else {
                            v18 = data;
                            // memcpy: memcpy(mem, v18, size);
                            v19 = a4;
                            v20 = (a1.wrapping_add(64_i64));
                            v21 = 0_i64;
                            mem2 = vec![0u8; ((size as i64) as usize).min(65536)];
                            v14 = a4;
                            v8 = a4;
                            if mem2.is_empty() {
                                { _block = CfgBlock::Lab115c276; continue; }
                            } else {
                                // memcpy: memcpy(mem2, v18, size);
                                if (v21 == 0_i64) {
                                    // function_1deea0(v3);
                                }
                                v22 = 0_i64;
                                v23 = (a1.wrapping_add(56_i64));
                                v24 = 0_i64;
                                v25 = 0_i64;
                                // *(int64_t *)v25 = a4;
                                // *(int64_t *)(v25 + 8) = (int64_t)mem2;
                                // *(int64_t *)(v25 + 16) = a4;
                                // *(int64_t *)(v25 + 24) = -1;
                                // *(int64_t *)(v25 + 48) = -1;
                                // *(int64_t *)(v25 + 72) = 0;
                                // *(int32_t *)(v25 + 80) = -1;
                                v26 = (0_i64 as i128);
                                // __asm_movupd(*(int128_t *)(v25 + 96), v26);
                                // *(int64_t *)(v25 + 112) = 0;
                                // *(int64_t *)(v25 + 120) = 0x7ff8000000000000;
                                // __asm_movupd(*(int128_t *)(v25 + 128), v26);
                                // __asm_movupd(*(int128_t *)(v25 + 144), v26);
                                // *(char *)(v25 + 160) = 0;
                                // *v20 = v21 + 1;
                                v27 = 0_i64;
                                // function_115c750(v5, &v19, v27);
                                if (0_i64 == 0_i64) {
                                    v28 = (0_i64 as u64);
                                    if ((v28 as i64) <= v27) {
                                        panic!("index out of bounds");
                                    }
                                    v29 = 0_i64;
                                    // *(char *)(v29 + 158 + *v23) = 1;
                                    v12 = v29;
                                    v15 = v27;
                                    v11 = 0_i64;
                                    v9 = v21;
                                } else {
                                    v12 = v24;
                                    v15 = v27;
                                    v11 = 0_i64;
                                    v9 = v21;
                                }
                                { _block = CfgBlock::Lab115c08f; continue; }
                            }
                        }
                    } else {
                        panic!("capacity overflow");
                        { _block = CfgBlock::Lab115bf41; continue; }
                    }
                } else {
                    v30 = 0_i64;
                    v31 = (0_i64 as u64);
                    v13 = a4;
                    v16 = (v31 as i64);
                    v7 = a4;
                    v10 = v30;
                    if ((v31 as i64) > v30) {
                        v32 = 0_i64;
                        v33 = 0_i64;
                        v34 = (v33.wrapping_add(160_i64));
                        v12 = v32;
                        v15 = a4;
                        v11 = v4;
                        v9 = v30;
                        if (0_i64 == 3_i64) {
                            v12 = v32;
                            v15 = a4;
                            v11 = v4;
                            v9 = v30;
                            if (0_i64 == 1_i64) {
                                v12 = v32;
                                v15 = a4;
                                v11 = v4;
                                v9 = v30;
                                if (0_i64 != 0_i64) {
                                    // __asm_ucomisd_98(v2, *(int64_t *)(v33 + 96));
                                    // *v34 = 0;
                                    // *(char *)(v33 + 158) = 1;
                                    v12 = v32;
                                    v15 = a4;
                                    v11 = v4;
                                    v9 = v30;
                                }
                            }
                        }
                        { _block = CfgBlock::Lab115c08f; continue; }
                    } else {
                        { _block = CfgBlock::Lab115c267; continue; }
                    }
                }
                _block = CfgBlock::Lab115bf41;
                continue;
            }
            CfgBlock::Lab115bf41 => {
                v35 = 0_i64;
                v12 = a4;
                v15 = a4;
                v11 = v4;
                v9 = 0_i64;
                { _block = CfgBlock::Lab115c08f; continue; }
                _block = CfgBlock::Lab115c267;
                continue;
            }
            CfgBlock::Lab115c267 => {
                panic!("index out of bounds");
                v14 = v13;
                v8 = v7;
                { _block = CfgBlock::Lab115c276; continue; }
                _block = CfgBlock::Lab115c08f;
                continue;
            }
            CfgBlock::Lab115c08f => {
                v36 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { v11.wrapping_rem(_d) } }) as u64);
                v37 = (0_i64 as u64);
                if ((v37 as i64) > (v36 as i64)) {
                    v39 = 0_i64;
                    v40 = 0_i64;
                    v38 = 0_i64;
                    if (v38 == 0_i64) {
                        mem3 = vec![0u8; (240_i64 as usize).min(65536)];
                        if mem3.is_empty() {
                            panic!("allocation failed");
                            { _block = CfgBlock::Lab115c25b; continue; }
                        } else {
                            v42 = ((v41 as i64) as i128);
                            v43 = (mem3.len() as i64);
                            v44 = (0_i64 as i128);
                            v45 = (0_i64 as i128);
                            // __asm_movupd(v45, v44);
                            v46 = (0_i64 as i128);
                            // __asm_movupd(v46, v44);
                            // *(int64_t *)(v43 + 80) = 0;
                            // *(int32_t *)mem3 = 0;
                            // *(int32_t *)(v43 + 8) = 0;
                            v47 = (0_i64 as i128);
                            // __asm_movupd(v47, v44);
                            // *(int64_t *)(v43 + 31) = 0;
                            // *(char *)(v43 + 39) = -64;
                            // *(int64_t *)(v43 + 40) = 0;
                            // *(int32_t *)(v43 + 96) = 0;
                            // *(int32_t *)(v43 + 108) = 0;
                            v48 = (0_i64 as i128);
                            // __asm_movupd(v48, v44);
                            v49 = (0_i64 as i128);
                            // __asm_movupd(v49, v44);
                            // *(int32_t *)(v43 + 151) = 0;
                            // *(int32_t *)(v43 + 156) = 0;
                            // *(int32_t *)(v43 + 176) = 0;
                            // *(int32_t *)(v43 + 188) = 0;
                            // *(char *)(v43 + 216) = -1;
                            // *(int64_t *)(v43 + 225) = 0;
                            // *(int64_t *)(v43 + 220) = 0;
                            // *(int64_t *)(v40 + 2120) = v43;
                            { _block = CfgBlock::Lab115c1d9; continue; }
                        }
                    } else {
                        if (0_i64 != 1_i64) {
                            { _block = CfgBlock::Lab115c0fd; continue; }
                        } else {
                            if (0_i64 != v9) {
                                { _block = CfgBlock::Lab115c0fd; continue; }
                            } else {
                                if (0_i64 == 0_i64) {
                                    result = 0_i64;
                                    if (0_i64 == 0_i64) {
                                        return result;
                                    }
                                }
                                { _block = CfgBlock::Lab115c10a; continue; }
                            }
                        }
                    }
                } else {
                    { _block = CfgBlock::Lab115c25b; continue; }
                }
                _block = CfgBlock::Lab115c276;
                continue;
            }
            CfgBlock::Lab115c276 => {
                panic!("allocation failed");
                panic!("index out of bounds");
                _block = CfgBlock::Lab115c25b;
                continue;
            }
            CfgBlock::Lab115c25b => {
                panic!("index out of bounds");
                v13 = v12;
                v16 = (v37 as i64);
                v7 = a4;
                v10 = v9;
                { _block = CfgBlock::Lab115c267; continue; }
                _block = CfgBlock::Lab115c0fd;
                continue;
            }
            CfgBlock::Lab115c0fd => {
                v50 = (v38.wrapping_add(232_i64));
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab115c1d9; continue; }
                } else {
                    { _block = CfgBlock::Lab115c10a; continue; }
                }
                _block = CfgBlock::Lab115c1d9;
                continue;
            }
            CfgBlock::Lab115c1d9 => {
                // *v50 = 1;
                v51 = 0_i64;
                v52 = v51;
                v53 = 0_i64;
                if (v51 == 0_i64) {
                    { _block = CfgBlock::Lab115c1fa; continue; }
                } else {
                    { _block = CfgBlock::Lab115c1ec; continue; }
                }
                _block = CfgBlock::Lab115c10a;
                continue;
            }
            CfgBlock::Lab115c10a => {
                v54 = 0_i64;
                v52 = v54;
                v53 = v54;
                if (v54 != 0_i64) {
                    { _block = CfgBlock::Lab115c1ec; continue; }
                } else {
                    { _block = CfgBlock::Lab115c1fa; continue; }
                }
                _block = CfgBlock::Lab115c1fa;
                continue;
            }
            CfgBlock::Lab115c1fa => {
                v55 = 0_i64;
                if (v53 == 0_i64) {
                    // function_1dec10(v55, v37, v15);
                }
                v56 = 0_i64;
                // *(int32_t *)(v56 + 4 * v53) = (int32_t)v11;
                // *(int64_t *)(a1 + (int64_t)&g24) = v53 + 1;
                // *(char *)(a1 + (int64_t)&g35) = 1;
                return 0_i64;
                _block = CfgBlock::Lab115c1ec;
                continue;
            }
            CfgBlock::Lab115c1ec => {
                v57 = 0_i64;
                v53 = v52;
                if (0_i64 == v11) {
                    // *(char *)(a1 + (int64_t)&g35) = 1;
                    return 0_i64;
                }
                { _block = CfgBlock::Lab115c1fa; continue; }
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0x115f570 | source=crates/kr-ui/src/image.rs:695 | blocks=85 | chunks=3
#[allow(dead_code)]
struct Locals115F570 {
    a1: i64,
    a2: i64,
    a3: i64,
    dest_mem: i64,
    mem: i64,
    mem2: Vec<u8>,
    result: i64,
    size: u64,
    size2: i32,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i8,
    v22: i64,
    v23: u64,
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
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: bool,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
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
    v78: i128,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x115f570 | source=crates/kr-ui/src/image.rs:695 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115f570_part0(l: &mut Locals115F570, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a3;
            l.v2 = l.a2;
            l.v3 = l.a1;
            l.v4 = (0_i64 != 0_i64);
            l.v5 = l.a3;
            l.v6 = l.a2;
            return Some(if (l.a3 >= 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(22);
        }
        2 => {
            return Some(5);
        }
        3 => {
            return Some(83);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v8 = l.v7;
            l.v10 = l.v9;
            l.v12 = l.v11;
            l.v14 = l.v13;
            return Some(if (l.v19 == l.v18) { 7 } else { 8 });
        }
        7 => {
            // function_16cac0(&v18, v12, (char)v16, (int32_t)v15, v10, v8, v19);
            l.v14 = l.v17;
            return Some(8);
        }
        8 => {
            // *(char *)(v19 + v20) = v21;
            l.v22 = (l.v19.wrapping_add(1_i64));
            l.v24 = ((l.v23 as i64).wrapping_add(1_i64));
            l.v25 = l.v22;
            l.v26 = l.v24;
            l.v27 = l.v12;
            l.v28 = l.v14;
            l.v29 = l.v10;
            l.v30 = l.v8;
            l.v31 = l.mem;
            l.v32 = l.v22;
            l.v33 = l.v20;
            l.v34 = l.v10;
            l.v35 = l.v8;
            l.v36 = l.v22;
            return Some(if (l.v24 >= (l.size as i64)) { 9 } else { 11 });
        }
        9 => {
            return Some(64);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(13);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v37 = l.v25;
            l.v38 = l.v25;
            l.v39 = l.v26;
            l.v40 = l.v27;
            l.v41 = l.v28;
            l.v42 = l.v29;
            l.v43 = l.v30;
            return Some(29);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v68 = 1_i64;
            l.v69 = l.v13;
            return Some(if (l.v19 == l.v18) { 16 } else { 17 });
        }
        16 => {
            // function_16cac0(&v18, v68, (char)v60, (int32_t)43, v58, v57, v19);
            l.v69 = l.v17;
            return Some(17);
        }
        17 => {
            // *(char *)(v19 + v20) = (char)v61;
            l.v70 = (l.v19.wrapping_add(1_i64));
            l.v25 = l.v70;
            l.v26 = (l.v46 as i64);
            l.v27 = l.v68;
            l.v28 = l.v69;
            l.v29 = l.v58;
            l.v30 = l.v57;
            l.v31 = l.mem;
            l.v32 = l.v70;
            l.v33 = l.v20;
            l.v34 = l.v58;
            l.v35 = l.v57;
            l.v36 = l.v70;
            return Some(if ((l.v46 as i64) >= (l.size as i64)) { 18 } else { 20 });
        }
        18 => {
            return Some(64);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(13);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v72 = l.v71;
            l.v74 = l.v73;
            l.v76 = l.v75;
            return Some(if (0_i64 != 0_i64) { 23 } else { 63 });
        }
        23 => {
            l.size = (l.v5 as u64);
            l.mem = 0_i64;
            l.v77 = (l.size as i64);
            return Some(if (l.mem == 0_i64) { 24 } else { 26 });
        }
        24 => {
            panic!("allocation failed");
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v17 = l.v6;
            l.v20 = l.mem;
            l.v18 = (l.size as i64);
            l.v37 = 0_i64;
            l.v38 = l.v76;
            l.v39 = 0_i64;
            l.v40 = l.v17;
            l.v41 = l.v17;
            l.v42 = l.v74;
            l.v43 = l.v72;
            return Some(27);
        }
        27 => {
            return Some(if true { 28 } else { 61 });
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v44 = l.v43;
            l.v13 = l.v41;
            l.v23 = (l.v39 as u64);
            l.v19 = l.v37;
            l.v21 = (0_i64 as i8);
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v11 = l.v40;
            l.v9 = l.v42;
            l.v7 = l.v44;
            return Some(if (((l.v23 as i64).wrapping_add(0_i64)) != 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(6);
        }
        31 => {
            return Some(60);
        }
        32 => {
            l.v45 = ((l.v23 as i64).wrapping_add(1_i64));
            l.v46 = (((l.v23 as i64).wrapping_add(3_i64)) as u64);
            return Some(if ((l.v23 as i64) > 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(61);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if (l.v45 != (l.size as i64)) { 36 } else { 45 });
        }
        36 => {
            l.v49 = (l.v13.wrapping_add(l.v45));
            // unsigned char v50 = *(char *)v49;
            return Some(if (0_i64 < -64_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(61);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v51 = 0_i64;
            l.v47 = l.v49;
            l.v48 = l.v51;
            return Some(if ((l.v46 as i64) != (l.size as i64)) { 40 } else { 44 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x115f570 | source=crates/kr-ui/src/image.rs:695 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115f570_part1(l: &mut Locals115F570, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v47 = l.v49;
            l.v48 = l.v51;
            return Some(if (0_i64 < -64_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(61);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(46);
        }
        45 => {
            l.v47 = (l.v13.wrapping_add(l.v45));
            l.v48 = 0_i64;
            return Some(46);
        }
        46 => {
            l.v52 = l.v48;
            l.v53 = l.v47;
            l.v54 = 0_i64;
            l.v55 = (l.v53.wrapping_add(l.v54));
            // unsigned char v56 = *(char *)v55;
            l.v57 = 0_i64;
            l.v58 = 0_i64;
            l.v59 = (0_i64.wrapping_add(4294967248_i64));
            l.v15 = l.v52;
            l.v16 = l.v53;
            l.v11 = l.v54;
            l.v9 = l.v58;
            l.v7 = l.v57;
            return Some(if (l.v59 < 16_i64) { 47 } else { 57 });
        }
        47 => {
            l.v60 = l.v53;
            l.v61 = 0_i64;
            return Some(if (l.v52 == 43_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(15);
        }
        49 => {
            return Some(56);
        }
        50 => {
            // unsigned char v62 = *(char *)(v55 + 1);
            l.v63 = 0_i64;
            l.v64 = 0_i64;
            l.v65 = (0_i64.wrapping_add(4294967248_i64));
            l.v15 = 0_i64;
            l.v16 = l.v63;
            l.v11 = l.v64;
            l.v9 = l.v58;
            l.v7 = l.v57;
            return Some(if (l.v65 < 16_i64) { 51 } else { 53 });
        }
        51 => {
            l.v67 = 0_i64;
            l.v60 = l.v63;
            l.v61 = l.v67;
            return Some(15);
        }
        52 => {
            return Some(55);
        }
        53 => {
            return Some(6);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(59);
        }
        57 => {
            return Some(6);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(27);
        }
        61 => {
            // function_1726a0(v13, size, (int32_t)v45, v46, (char (**)[33])&g129, v44);
            panic!("allocation failed");
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v18 = 0_i64;
            l.v31 = 1_i64;
            l.v32 = l.v76;
            l.v33 = 1_i64;
            l.v34 = l.v74;
            l.v35 = l.v72;
            l.v36 = 0_i64;
            return Some(64);
        }
        64 => {
            l.v3 = 0_i64;
            l.v1 = l.v36;
            l.v2 = l.v33;
            l.v79 = l.v31;
            l.v80 = 0_i64;
            l.result = (l.size2 as i64);
            return Some(if ((l.v78 as i64) != -1_i64) { 65 } else { 70 });
        }
        65 => {
            // *(int64_t *)(v3 + 16) = result;
            // __asm_movups_93(v78, __asm_movups(0));
            return Some(if (l.v18 == 0_i64) { 66 } else { 68 });
        }
        66 => {
            l._ret = l.result;
            return None;
        }
        67 => {
            return Some(68);
        }
        68 => {
            // free(v79);
            l._ret = 0_i64;
            return None;
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v4 = (0_i64 != 0_i64);
            l.v81 = l.v32;
            l.v82 = l.v34;
            l.v83 = l.v35;
            return Some(if ((l.size2 as i64) >= 0_i64) { 71 } else { 81 });
        }
        71 => {
            l.dest_mem = l.v80;
            l.v84 = 1_i64;
            return Some(if ((l.size2 as i64) != 0_i64) { 72 } else { 76 });
        }
        72 => {
            l.mem2 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 73 } else { 75 });
        }
        73 => {
            panic!("allocation failed");
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.dest_mem = 0_i64;
            l.v84 = (l.mem2.len() as i64);
            return Some(76);
        }
        76 => {
            // *(int64_t *)&v78 = result;
            // *(int64_t *)(v3 + 8) = v84;
            // *(int64_t *)(v3 + 16) = result;
            return Some(if (l.v18 == 0_i64) { 77 } else { 79 });
        }
        77 => {
            l._ret = l.dest_mem;
            return None;
        }
        78 => {
            return Some(79);
        }
        79 => {
            // free(v79);
            l._ret = 0_i64;
            return None;
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x115f570 | source=crates/kr-ui/src/image.rs:695 | blocks=80..85
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115f570_part2(l: &mut Locals115F570, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(83);
        }
        82 => {
            return Some(83);
        }
        83 => {
            panic!("capacity overflow");
            l.v75 = l.v81;
            l.v5 = l.v1;
            l.v6 = l.v2;
            l.v73 = l.v82;
            l.v71 = l.v83;
            return Some(22);
        }
        84 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x115f570 | size=650B | source=crates/kr-ui/src/image.rs:695
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:695 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_115f570(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = Locals115F570 {
        a1,
        a2,
        a3,
        dest_mem: 0_i64,
        mem: 0_i64,
        mem2: Vec::new(),
        result: 0_i64,
        size: 0_u64,
        size2: 0_i32,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i8,
        v22: 0_i64,
        v23: 0_u64,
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
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: false,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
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
        v78: 0_i128,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_115f570_part0(&mut l, _pc),
            1 => sub_115f570_part1(&mut l, _pc),
            2 => sub_115f570_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=310 | chunks=8
#[allow(dead_code)]
struct Locals115FF40 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    a8: i64,
    a9: i64,
    data: i64,
    dest_mem: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    result: i64,
    result2: i64,
    result3: i8,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i128,
    v107: i32,
    v108: i128,
    v109: i128,
    v11: i64,
    v110: i64,
    v111: i128,
    v112: i64,
    v113: i64,
    v115: i64,
    v117: i64,
    v119: i64,
    v12: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i128,
    v129: i128,
    v13: i64,
    v130: i128,
    v131: i64,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i128,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i128,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i128,
    v148: i128,
    v149: i128,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i32,
    v155: i64,
    v156: i32,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i128,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i128,
    v168: i64,
    v169: i128,
    v17: i64,
    v170: i128,
    v171: i128,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: u64,
    v179: i64,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i64,
    v183: i128,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i128,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i128,
    v204: i128,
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
    v227: i128,
    v228: i128,
    v229: i128,
    v23: i64,
    v230: i128,
    v231: i128,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: u32,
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
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: u64,
    v273: i128,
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
    v283: u32,
    v284: i64,
    v285: u32,
    v286: i64,
    v289: i128,
    v29: i64,
    v290: u64,
    v291: u64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: u64,
    v299: i64,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: u64,
    v304: u64,
    v305: i64,
    v306: i64,
    v308: i64,
    v31: i64,
    v310: i64,
    v312: i64,
    v313: i64,
    v316: i8,
    v317: i8,
    v318: i8,
    v319: i8,
    v320: i8,
    v321: i8,
    v322: i128,
    v323: i128,
    v324: i64,
    v325: i64,
    v326: u64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v34: u64,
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
    v45: i64,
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
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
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
    v99: i64,
    _ret: i64,
}

// split-helper 1/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part0(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            // function_30b8b0(&v3, a2, a3 < 512 ? a3 : 512);
            l.v4 = l.v3;
            l.v5 = (l.v1 as i64);
            l.v6 = 4_i64;
            l.v8 = 0_i64;
            l.v9 = 0_i64;
            l.v10 = (l.v9 | 1_i64);
            l.v11 = l.a5;
            l.v12 = l.a6;
            return Some(if (l.v8 != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(87);
        }
        2 => {
            return Some(52);
        }
        3 => {
            return Some(if (l.v5 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            l.v6 = 0_i64;
            l.v10 = 0_i64;
            l.v11 = l.a5;
            l.v12 = l.a6;
            return Some(87);
        }
        5 => {
            return Some(51);
        }
        6 => {
            l.v6 = 0_i64;
            l.v13 = 0_i64;
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 39 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v30 = l.v29;
            l.v15 = l.v13;
            // unsigned char v32 = *(char *)v30;
            l.v33 = 0_i64;
            return Some(if (0_i64 < 0_i64) { 10 } else { 32 });
        }
        10 => {
            l.v34 = (({ let _d = 32_i64; if _d == 0 { 0_i64 } else { l.v33.wrapping_rem(_d) } }) as u64);
            l.v35 = 0_i64;
            l.v36 = (l.v30.wrapping_add(2_i64));
            return Some(if (0_i64 < 224_i64) { 11 } else { 17 });
        }
        11 => {
            l.v37 = 0_i64;
            l.v38 = (l.v37.wrapping_add(4294967287_i64));
            l.v39 = 0_i64;
            l.v28 = l.v36;
            l.v16 = l.v37;
            l.v21 = l.v39;
            l.v31 = l.v36;
            l.v17 = l.v37;
            l.v22 = l.v39;
            return Some(if (l.v38 < 5_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(57);
        }
        13 => {
            return Some(16);
        }
        14 => {
            return Some(62);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(31);
        }
        17 => {
            l.v40 = 0_i64;
            return Some(if (0_i64 < 240_i64) { 18 } else { 24 });
        }
        18 => {
            l.v41 = (l.v30.wrapping_add(3_i64));
            l.v42 = 0_i64;
            l.v43 = (l.v42.wrapping_add(4294967287_i64));
            l.v44 = 0_i64;
            l.v28 = l.v41;
            l.v16 = l.v42;
            l.v21 = l.v44;
            l.v31 = l.v41;
            l.v17 = l.v42;
            l.v22 = l.v44;
            return Some(if (l.v43 < 5_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(57);
        }
        20 => {
            return Some(23);
        }
        21 => {
            return Some(62);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(30);
        }
        24 => {
            l.v45 = (l.v30.wrapping_add(4_i64));
            // unsigned char v46 = *(char *)(v30 + 3);
            l.v47 = 0_i64;
            l.v48 = (l.v47.wrapping_add(4294967287_i64));
            l.v49 = 0_i64;
            l.v28 = l.v45;
            l.v16 = l.v47;
            l.v21 = l.v49;
            l.v31 = l.v45;
            l.v17 = l.v47;
            l.v22 = l.v49;
            return Some(if (l.v48 < 5_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(57);
        }
        26 => {
            return Some(29);
        }
        27 => {
            return Some(62);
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
            return Some(38);
        }
        32 => {
            l.v50 = (l.v30.wrapping_add(1_i64));
            l.v51 = (l.v33.wrapping_add(4294967287_i64));
            l.v52 = 0_i64;
            l.v28 = l.v50;
            l.v16 = l.v33;
            l.v21 = l.v52;
            l.v31 = l.v50;
            l.v17 = l.v33;
            l.v22 = l.v52;
            return Some(if (l.v51 < 5_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(57);
        }
        34 => {
            return Some(37);
        }
        35 => {
            return Some(62);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(7);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part1(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v6 = l.v5;
            l.v14 = l.v5;
            l.v18 = l.v16;
            l.v23 = l.v21;
            return Some(41);
        }
        41 => {
            l.v10 = 0_i64;
            l.v11 = l.v18;
            l.v12 = l.v23;
            return Some(if ((l.v5.wrapping_sub(l.v14)) >= 5_i64) { 42 } else { 48 });
        }
        42 => {
            l.data = (l.v14.wrapping_add(l.v7));
            l.v6 = l.data;
            l.v53 = 0_i64;
            l.v26 = l.v53;
            l.v19 = l.v18;
            l.v24 = l.v23;
            l.v27 = l.v53;
            l.v20 = l.v18;
            l.v25 = l.v23;
            return Some(if (0_i64 == 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(186);
        }
        44 => {
            return Some(47);
        }
        45 => {
            return Some(93);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(50);
        }
        48 => {
            return Some(87);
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
            return Some(53);
        }
        53 => {
            l.v55 = l.v54;
            panic!("index out of bounds");
            l.v59 = l.v55;
            return Some(251);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v278 = l.v277;
            l.v97 = l.v98;
            l.v99 = l.v278;
            l.v100 = l.v205;
            return Some(188);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v279 = ((l.v28.wrapping_sub(l.v30)).wrapping_add(l.v15));
            l.v6 = l.v279;
            l.v13 = l.v279;
            l.v29 = l.v28;
            return Some(if (l.v28 == (l.v7.wrapping_add(l.v5))) { 58 } else { 60 });
        }
        58 => {
            return Some(40);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(9);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v280 = l.v22;
            l.v281 = l.v17;
            l.v282 = l.v31;
            l.v283 = (l.v281 as u32);
            l.v28 = l.v282;
            l.v16 = l.v281;
            l.v21 = l.v280;
            return Some(if ((l.v283 as i64) != 32_i64) { 63 } else { 85 });
        }
        63 => {
            l.v14 = l.v15;
            l.v18 = l.v281;
            l.v23 = l.v280;
            return Some(if ((l.v283 as i64) < 133_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(41);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v284 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } });
            l.v285 = (l.v284 as u32);
            return Some(if ((l.v285 as i64) > 31_i64) { 67 } else { 74 });
        }
        67 => {
            return Some(if ((l.v285 as i64) == 32_i64) { 68 } else { 69 });
        }
        68 => {
            // unsigned char v287 = *(char *)(v281 % 256 + (int64_t)&g70);
            l.v286 = 0_i64;
            return Some(73);
        }
        69 => {
            l.v14 = l.v15;
            l.v18 = l.v281;
            l.v23 = l.v284;
            return Some(if ((l.v285 as i64) != 48_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(41);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v286 = 0_i64;
            return Some(73);
        }
        73 => {
            return Some(81);
        }
        74 => {
            return Some(if ((l.v285 as i64) == 0_i64) { 75 } else { 76 });
        }
        75 => {
            // unsigned char v288 = *(char *)(v281 % 256 + (int64_t)&g70);
            l.v286 = 0_i64;
            return Some(80);
        }
        76 => {
            l.v14 = l.v15;
            l.v18 = l.v281;
            l.v23 = l.v284;
            return Some(if ((l.v285 as i64) != 22_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(41);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v286 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part2(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v28 = l.v282;
            l.v16 = l.v286;
            l.v21 = l.v284;
            l.v14 = l.v15;
            l.v18 = l.v286;
            l.v23 = l.v284;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v286.wrapping_rem(_d) } }) == 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(41);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(57);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v26 = l.v10;
            l.v19 = l.v11;
            l.v24 = l.v12;
            l.v27 = l.v10;
            l.v20 = l.v11;
            l.v25 = l.v12;
            return Some(if (l.v4 < 1_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(93);
        }
        89 => {
            return Some(92);
        }
        90 => {
            return Some(186);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v131 = l.a1;
            return Some(if (l.v27 != 0_i64) { 94 } else { 96 });
        }
        94 => {
            l._ret = 0_i64;
            return None;
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v98 = (l.v1 as i64);
            l.v97 = l.v98;
            l.v99 = l.v20;
            l.v100 = l.v25;
            return Some(if ((l.a3 as i64) < 4_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(188);
        }
        98 => {
            return Some(185);
        }
        99 => {
            return Some(if (0_i64 == 944130375_i64) { 100 } else { 121 });
        }
        100 => {
            return Some(if (0_i64 == 0_i64) { 101 } else { 103 });
        }
        101 => {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if (0_i64 == 0_i64) { 104 } else { 106 });
        }
        104 => {
            panic!("allocation failed");
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v289 = (0_i64 as i128);
            // __asm_movups_93(v1, v289);
            l.v102 = 0_i64;
            l.v110 = 1_i64;
            // __asm_movups_93(v1, v289);
            l.v135 = 2_i64;
            // function_504cb0(&v136, &v102, &v135);
            l.v290 = ((l.v1 as i64) as u64);
            return Some(if (l.v136 == 0_i64) { 107 } else { 118 });
        }
        107 => {
            l.v291 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v290 as i64).wrapping_rem(_d) } }) as u64);
            l.v292 = ((l.v291 as i64).wrapping_add(4294967295_i64));
            return Some(108);
        }
        108 => {
            return Some(if (l.v292 >= 5_i64) { 109 } else { 116 });
        }
        109 => {
            return Some(if ((l.v291 as i64) == 255_i64) { 110 } else { 112 });
        }
        110 => {
            // function_179390(&v79, "file does not contain any image dataToo many bytes skippedassertion failed: self.capacity() >= buf.len()", 36, v29...
            l.v188 = l.v98;
            l.v189 = l.v25;
            return Some(235);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v135 = 2_i64;
            // function_504cb0(&v136, &v102, &v135);
            return Some(if (l.v136 != 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(119);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(108);
        }
        116 => {
            l._ret = (l.result3 as i64);
            return None;
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v79 = 0_i64;
            // __asm_movups_93((int128_t)v7, __asm_movups(v1));
            l.v188 = l.v98;
            l.v189 = l.v25;
            return Some(235);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part3(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(184);
        }
        121 => {
            l.v97 = l.v98;
            l.v99 = l.v20;
            l.v100 = l.v25;
            return Some(if ((l.a3 as i64) < 8_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(188);
        }
        123 => {
            return Some(183);
        }
        124 => {
            return Some(if (0_i64 != 727905341920923785_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(188);
        }
        126 => {
            return Some(182);
        }
        127 => {
            l.v6 = 16_i64;
            l.v57 = l.v293;
            l.v56 = l.v294;
            l.v58 = l.v295;
            l.v59 = l.v296;
            return Some(128);
        }
        128 => {
            return Some(if (l.v296 < (l.a3 as i64)) { 129 } else { 180 });
        }
        129 => {
            l.v298 = ((l.v297.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v298 as i64) >= (l.a3 as i64)) { 130 } else { 132 });
        }
        130 => {
            panic!("index out of bounds");
            l.v54 = l.v299;
            return Some(53);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v300 = (l.v297.wrapping_add(2_i64));
            l.v54 = l.v300;
            return Some(if (l.v300 >= (l.a3 as i64)) { 133 } else { 135 });
        }
        133 => {
            return Some(53);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v301 = (l.v297.wrapping_add(3_i64));
            return Some(if (l.v301 >= (l.a3 as i64)) { 136 } else { 138 });
        }
        136 => {
            return Some(252);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v303 = (l.v302 as u64);
            l.v304 = ((l.v297.wrapping_add(4_i64)) as u64);
            return Some(if ((l.v303 as i64) < (l.v304 as i64)) { 139 } else { 141 });
        }
        139 => {
            // function_172550(v304, v303, a3, (char (**)[30])&g135, v56, v57);
            l.v77 = 0_i64;
            l.v75 = (l.a3 as i64);
            l.v73 = l.v305;
            l.v71 = l.v56;
            l.v69 = l.v57;
            l.v65 = l.v306;
            return Some(256);
        }
        140 => {
            return Some(141);
        }
        141 => {
            // unsigned char v307 = *(char *)(v297 + a2);
            l.v6 = 0_i64;
            // unsigned char v309 = *(char *)(v297 + v308);
            // unsigned char v311 = *(char *)(v297 + v310);
            l.v312 = 0_i64;
            // unsigned char v314 = *(char *)(v297 + v313);
            // unsigned char v315 = *(char *)(v304 + a2);
            l.v205 = 0_i64;
            return Some(if (0_i64 == 73_i64) { 142 } else { 150 });
        }
        142 => {
            l.v316 = (0_i64 as i8);
            return Some(if ((l.v316 as i64) == 68_i64) { 143 } else { 149 });
        }
        143 => {
            l.v317 = (0_i64 as i8);
            return Some(if ((l.v317 as i64) == 65_i64) { 144 } else { 148 });
        }
        144 => {
            l.v318 = (0_i64 as i8);
            l.v277 = l.v312;
            return Some(if ((l.v318 as i64) == 84_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(55);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(176);
        }
        150 => {
            return Some(if (0_i64 == 97_i64) { 151 } else { 175 });
        }
        151 => {
            l.v319 = (0_i64 as i8);
            return Some(if ((l.v319 as i64) == 99_i64) { 152 } else { 174 });
        }
        152 => {
            l.v320 = (0_i64 as i8);
            return Some(if ((l.v320 as i64) == 84_i64) { 153 } else { 173 });
        }
        153 => {
            l.v321 = (0_i64 as i8);
            return Some(if ((l.v321 as i64) == 76_i64) { 154 } else { 172 });
        }
        154 => {
            // function_1510c00(&v198);
            l.v6 = 0_i64;
            l.dest_mem = 0_i64;
            l.v204 = (0_i64 as i128);
            // __asm_movups_93(v323, v204);
            l.v222 = 0_i64;
            return Some(if (l.v324 != -1_i64) { 155 } else { 165 });
        }
        155 => {
            // memcpy: memcpy(&v137, &v139, 592);
            l.v325 = l.v202;
            l.v210 = l.v312;
            l.v209 = l.v222;
            return Some(if (l.v325 != -1_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(260);
        }
        157 => {
            return Some(164);
        }
        158 => {
            l.v269 = 0_i64;
            l.v327 = ((l.v272 as i64).wrapping_sub((l.v326 as i64)));
            l.v263 = l.v327;
            l.v259 = l.v327;
            l.v255 = 158913789955_i64;
            l.v253 = l.v312;
            l.v251 = 0_i64;
            l.v249 = l.v222;
            return Some(if (0_i64 == 0_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(286);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part4(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(163);
        }
        161 => {
            return Some(288);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(171);
        }
        165 => {
            l.v243 = 0_i64;
            l.v247 = 0_i64;
            l.v244 = 0_i64;
            l.v236 = (l.a3 as i64);
            l.v234 = 0_i64;
            l.v220 = l.dest_mem;
            l.v218 = 0_i64;
            l.v216 = 158913789955_i64;
            l.v214 = l.v243;
            l.v212 = l.v312;
            return Some(if ((l.a3 as i64) == 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(266);
        }
        167 => {
            return Some(170);
        }
        168 => {
            return Some(272);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v329 = 0_i64;
            l.v330 = 0_i64;
            l.v331 = (l.v297.wrapping_add(l.v330));
            l.v332 = (l.v331.wrapping_add(20_i64));
            l.v6 = l.v332;
            l.v302 = l.v332;
            l.v295 = l.v330;
            l.v296 = (l.v331.wrapping_add(12_i64));
            l.v294 = l.v329;
            l.v293 = l.v205;
            l.v277 = l.v329;
            return Some(if (l.v332 > (l.a3 as i64)) { 177 } else { 179 });
        }
        177 => {
            return Some(55);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v57 = l.v293;
            l.v56 = l.v294;
            l.v297 = l.v296;
            l.v58 = l.v295;
            l.v59 = l.v297;
            return Some(128);
        }
        180 => {
            return Some(251);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            // free((int64_t *)v7);
            l.v27 = l.v26;
            l.v20 = l.v19;
            l.v25 = l.v24;
            return Some(93);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v101 = l.v96;
            // function_511520(&v102, a2, a3);
            l.v103 = l.v102;
            return Some(if (l.v103 == -1_i64) { 189 } else { 204 });
        }
        189 => {
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            // __asm_movups_93(v1, v109);
            // __asm_movups_93((int128_t)v79, v108);
            l.v78 = l.v110;
            // function_5100e0((int64_t *)&v111, &v78);
            return Some(if (0_i64 != 0_i64) { 190 } else { 198 });
        }
        190 => {
            // unsigned char v114 = *(char *)(v112 + v113 + 3);
            l.v6 = 0_i64;
            // unsigned char v116;
            // unsigned char v118;
            // unsigned char v120;
            return Some(if (0_i64 != -1_i64) { 191 } else { 192 });
        }
        191 => {
            l.v115 = l.v121;
            // v116 = *v115;
            // *v115 = (char)(((int32_t)((int64_t)v116 * v122) + 127) % 0x10000 * (int32_t)&g200 / 0x800000);
            l.v117 = (l.v121.wrapping_add(1_i64));
            // v118 = *v117;
            l.v123 = l.v6;
            // *v117 = (char)(((int32_t)((0x100000000 * v123 >> 32) * (int64_t)v118) + 127) % 0x10000 * (int32_t)&g200 / 0x800000);
            l.v119 = (l.v121.wrapping_add(2_i64));
            // v120 = *v119;
            l.v124 = l.v6;
            // *v119 = (char)(((int32_t)((0x100000000 * v124 >> 32) * (int64_t)v120) + 127) % 0x10000 * (int32_t)&g200 / 0x800000);
            return Some(192);
        }
        192 => {
            l.v125 = (l.v112.wrapping_add(4_i64));
            l.v112 = l.v125;
            return Some(193);
        }
        193 => {
            return Some(if (l.v126 != l.v125) { 194 } else { 197 });
        }
        194 => {
            l.v121 = (l.v112.wrapping_add(l.v113));
            // v114 = *(char *)(v121 + 3);
            l.v122 = 0_i64;
            l.v6 = l.v122;
            return Some(if (0_i64 != -1_i64) { 195 } else { 196 });
        }
        195 => {
            l.v115 = l.v121;
            // v116 = *v115;
            // *v115 = (char)(((int32_t)((int64_t)v116 * v122) + 127) % 0x10000 * (int32_t)&g200 / 0x800000);
            l.v117 = (l.v121.wrapping_add(1_i64));
            // v118 = *v117;
            // *v117 = (char)(((int32_t)((0x100000000 * v6 >> 32) * (int64_t)v118) + 127) % 0x10000 * (int32_t)&g200 / 0x800000);
            l.v119 = (l.v121.wrapping_add(2_i64));
            // v120 = *v119;
            // *v119 = (char)(((int32_t)((0x100000000 * v6 >> 32) * (int64_t)v120) + 127) % 0x10000 * (int32_t)&g200 / 0x800000);
            return Some(196);
        }
        196 => {
            l.v125 = (l.v112.wrapping_add(4_i64));
            l.v112 = l.v125;
            return Some(193);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.mem = vec![0u8; (48_i64 as usize).min(65536)];
            l.v105 = 0_i64;
            l.v104 = l.v99;
            return Some(if !l.mem.is_empty() { 199 } else { 203 });
        }
        199 => {
            l.v127 = (l.mem.len() as i64);
            // *mem = 1;
            // *(int64_t *)(v127 + 8) = 1;
            l.v128 = (0_i64 as i128);
            // __asm_movups_93(*(int128_t *)(v127 + 16), v128);
            // __asm_xorps(v128, v128);
            l.v129 = (0_i64 as i128);
            // __asm_xorps(v109, v109);
            l.v130 = (0_i64 as i128);
            // *(int32_t *)a1 = 0;
            // *(int64_t *)(v131 + 8) = v127;
            // *(int32_t *)(v131 + 16) = (int32_t)__asm_movss(v129);
            // *(int32_t *)(v131 + 20) = (int32_t)__asm_movss(v130);
            // *(int64_t *)(v131 + 24) = 0;
            l.result = l.v127;
            return Some(if (l.v79 != 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part5(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            // free((int64_t *)v101);
            l.result = 0_i64;
            return Some(201);
        }
        201 => {
            l._ret = l.result;
            return None;
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(208);
        }
        204 => {
            l.v132 = (0_i64 as i128);
            l.v133 = (0_i64 as i128);
            l.v134 = (0_i64 as i128);
            // __asm_movaps(__asm_movups(0));
            l.v106 = (0_i64 as i128);
            // __asm_movapd_101(v133);
            l.v3 = 0_i64;
            l.v135 = 0_i64;
            l.v136 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            l.v137 = 0_i64;
            // function_1166790((int64_t)&v102);
            l.v138 = (0_i64 as i128);
            l.v139 = 0_i64;
            // *(int64_t *)(v131 + 24) = 0;
            // __asm_movupd(*(int128_t *)(v131 + 8), v138);
            // *(int32_t *)a1 = -1;
            l._ret = 0_i64;
            return None;
        }
        206 => {
            return Some(207);
        }
        207 => {
            panic!("runtime panic");
            l.v105 = l.v97;
            l.v104 = 0_i64;
            return Some(208);
        }
        208 => {
            panic!("allocation failed");
            l.v6 = 0_i64;
            // memcpy: memcpy((int64_t *)&v106, &v136, 824);
            l.v3 = 0_i64;
            l.v141 = l.v104;
            return Some(210);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v142 = (0_i64 as i128);
            l.v143 = l.v105;
            l.v144 = l.v100;
            l.v145 = l.v101;
            l.v146 = 0_i64;
            l.v147 = (0_i64 as i128);
            l.v148 = (0_i64 as i128);
            l.v149 = (0_i64 as i128);
            l.v150 = 0_i64;
            l.v151 = 0_i64;
            l.v152 = 0_i64;
            l.v153 = 0_i64;
            // memcpy: memcpy((int64_t *)&v154, &v155, 260);
            // memcpy: memcpy((int64_t *)&v156, &v157, 137);
            // memcpy: memcpy(&v159, &v158, 362);
            l.v160 = l.v145;
            l.v161 = ((l.v142 as i64) as i128);
            l.v162 = l.v143;
            l.v163 = l.v144;
            return Some(if ((l.v107 as i64) == -1_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(233);
        }
        212 => {
            return Some(232);
        }
        213 => {
            l.v168 = l.v141;
            // __asm_movaps(__asm_movaps_92((int128_t)v146));
            l.v169 = (0_i64 as i128);
            l.v170 = (0_i64 as i128);
            l.v171 = (0_i64 as i128);
            // __asm_movaps(__asm_movaps_92((int128_t)v150));
            // __asm_movaps(v171);
            // __asm_movaps(v170);
            l.v102 = 0_i64;
            // memcpy: memcpy(&v172, (int64_t *)&v154, 260);
            // memcpy: memcpy(&v173, (int64_t *)&v156, 137);
            l.v6 = 0_i64;
            // memcpy: memcpy(&v174, &v159, 362);
            return Some(if (l.v102 != 2_i64) { 214 } else { 229 });
        }
        214 => {
            // memcpy: memcpy(&v3, &v102, 976);
            l.mem2 = vec![0u8; (0_i64 as usize).min(65536)];
            l.v166 = l.v145;
            l.v167 = ((l.v142 as i64) as i128);
            l.v165 = l.v143;
            l.v164 = l.v144;
            return Some(if l.mem2.is_empty() { 215 } else { 217 });
        }
        215 => {
            return Some(245);
        }
        216 => {
            return Some(228);
        }
        217 => {
            // memcpy: memcpy(mem2, &v3, (int32_t)&g171);
            l.v6 = 0_i64;
            l.result2 = 0_i64;
            l.v96 = l.v145;
            l.v97 = l.v143;
            l.v99 = l.v168;
            l.v100 = l.v144;
            return Some(if (l.result2 != 0_i64) { 218 } else { 225 });
        }
        218 => {
            l.v61 = (l.result3 as i64);
            l.v62 = l.v168;
            l.v63 = l.v144;
            return Some(if (0_i64 != 0_i64) { 219 } else { 223 });
        }
        219 => {
            l.v175 = 0_i64;
            l.v176 = l.v175;
            l.v177 = 0_i64;
            l.v178 = (0_i64 as u64);
            // *v177 = v178;
            l.v61 = l.v175;
            l.v62 = l.v168;
            l.v63 = l.v144;
            return Some(if ((l.v178 as i64) >= 1_i64) { 220 } else { 222 });
        }
        220 => {
            l.v179 = 0_i64;
            // *(int32_t *)a1 = 0;
            // *(int64_t *)(v131 + 8) = v179;
            l.v180 = (0_i64 as i128);
            l.v181 = (0_i64 as i128);
            // __asm_movlpd(*(int64_t *)(v131 + 16), __asm_cvtpd2ps(__asm_subpd(__asm_orpd(v180, v181), v181)));
            // *(int64_t *)(v131 + 24) = result2;
            l._ret = l.result2;
            return None;
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(254);
        }
        224 => {
            return Some(227);
        }
        225 => {
            return Some(188);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(231);
        }
        229 => {
            // function_1166790((int64_t)&v110);
            l.v96 = l.v145;
            l.v97 = l.v143;
            l.v99 = l.v168;
            l.v100 = l.v144;
            return Some(188);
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
            panic!("runtime panic");
            l.v166 = l.v160;
            l.v167 = ((l.v161 as i64) as i128);
            l.v165 = l.v162;
            l.v164 = l.v163;
            return Some(245);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v190 = l.v189;
            l.v191 = l.v188;
            l.v192 = ((l.v187 as i64) as i128);
            l.v193 = l.v186;
            // function_5184a0(&v102);
            l.v194 = l.v79;
            l.v195 = 9_i64;
            l.v196 = l.v193;
            l.v197 = 0_i64;
            return Some(if (l.v194 != 7_i64) { 236 } else { 242 });
        }
        236 => {
            l.mem3 = vec![0u8; (24_i64 as usize).min(65536)];
            l.v182 = l.v193;
            l.v183 = ((l.v192 as i64) as i128);
            l.v184 = l.v191;
            l.v185 = l.v190;
            return Some(if l.mem3.is_empty() { 237 } else { 239 });
        }
        237 => {
            return Some(249);
        }
        238 => {
            return Some(241);
        }
        239 => {
            l.v199 = (l.mem3.len() as i64);
            // *mem3 = v194;
            // *(int64_t *)(v199 + 8) = v193;
            // *(int64_t *)(v199 + 16) = 0x100000000 * v191 >> 32;
            l.v198 = 512_i64;
            l.v195 = 4_i64;
            l.v196 = 0_i64;
            l.v197 = 0_i64;
            return Some(247);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part6(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(244);
        }
        242 => {
            return Some(247);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            panic!("allocation failed");
            l.v182 = l.v166;
            l.v183 = ((l.v167 as i64) as i128);
            l.v184 = l.v165;
            l.v185 = l.v164;
            return Some(249);
        }
        246 => {
            return Some(247);
        }
        247 => {
            // *v197 = v196;
            l.v156 = ((l.v154 as i64) as i32);
            l.v200 = 0_i64;
            l.v139 = l.v200;
            l.v6 = l.v159;
            l.v89 = l.v195;
            // __asm_movups_93(v192, __asm_movaps_92((int128_t)v200));
            l.v3 = 2_i64;
            // function_1166790((int64_t)&v89);
            l.v96 = l.v193;
            l.v97 = l.v191;
            l.v99 = (l.v107 as i64);
            l.v100 = l.v190;
            return Some(188);
        }
        248 => {
            return Some(249);
        }
        249 => {
            panic!("allocation failed");
            panic!("allocation failed");
            l.v79 = 0_i64;
            l.v186 = l.v182;
            l.v187 = ((l.v183 as i64) as i128);
            l.v188 = l.v184;
            l.v189 = l.v185;
            return Some(235);
        }
        250 => {
            return Some(251);
        }
        251 => {
            panic!("index out of bounds");
            return Some(252);
        }
        252 => {
            l.v6 = (l.a3 as i64);
            panic!("index out of bounds");
            l.v61 = l.v58;
            l.v62 = l.v56;
            l.v63 = l.v57;
            return Some(254);
        }
        253 => {
            return Some(254);
        }
        254 => {
            panic!("index out of bounds");
            panic!("allocation failed");
            panic!("allocation failed");
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v64 = l.v65;
            l.v67 = l.v66;
            l.v68 = l.v69;
            l.v70 = l.v71;
            l.v72 = l.v73;
            l.v74 = l.v75;
            l.v76 = l.v77;
            l.v78 = l.v67;
            l.v79 = l.v72;
            // function_506400((int64_t *)&v80, &v78, v74, v76);
            l.v81 = (0_i64 as i128);
            l.v6 = 0_i64;
            l.v83 = (0_i64 as i128);
            l.v85 = (0_i64 as i128);
            // __asm_movups_93(v86, v83);
            // __asm_movups_93(v87, v85);
            l.v88 = l.v89;
            // __asm_movups_93((int128_t)v88, v81);
            l.v3 = 2_i64;
            l.v90 = 0_i64;
            l.v91 = l.v68;
            l.v92 = l.v70;
            return Some(258);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v93 = l.v92;
            l.v94 = l.v91;
            l.v95 = l.v90;
            // function_1166790((int64_t)&v89);
            l.v96 = l.v95;
            l.v97 = l.v98;
            l.v99 = l.v93;
            l.v100 = l.v94;
            return Some(188);
        }
        259 => {
            return Some(260);
        }
        260 => {
            // function_150fee0(&v201, &v202);
            // memcpy: memcpy(&v78, &v137, 584);
            // __asm_movups_93(v203, __asm_xorps(v204, v204));
            l.v162 = l.v98;
            l.v163 = l.v205;
            return Some(if (l.v208 == -1_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(233);
        }
        262 => {
            return Some(265);
        }
        263 => {
            l.v206 = l.v209;
            l.v207 = l.v210;
            // function_517250(&v78);
            return Some(306);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v211 = l.v212;
            l.v213 = l.v214;
            l.v215 = l.v216;
            l.v217 = l.v218;
            l.v219 = l.v220;
            l.v78 = l.v217;
            l.v79 = l.v215;
            l.v221 = 0_i64;
            l.v6 = l.v222;
            // function_506400(&v223, &v78, v215, v217);
            l.v224 = l.v223;
            l.v89 = 0_i64;
            l.v225 = (0_i64 as i128);
            l.v226 = (0_i64 as i128);
            l.v227 = (0_i64 as i128);
            l.v228 = (0_i64 as i128);
            l.v229 = (0_i64 as i128);
            l.v230 = (0_i64 as i128);
            // __asm_movups_93(v231, v226);
            // __asm_movups_93(v86, v228);
            // __asm_movups_93(v87, v230);
            l.v3 = 2_i64;
            // function_517000(&v139);
            l.v232 = l.v3;
            l.v90 = l.v221;
            l.v91 = l.v205;
            l.v92 = l.v211;
            l.v141 = l.v211;
            return Some(if (l.v232 != 2_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(210);
        }
        268 => {
            return Some(271);
        }
        269 => {
            return Some(258);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v233 = l.v234;
            l.v235 = l.v236;
            // function_1510fc0(&v78, &v139, v233 + a2, v235, 0);
            l.v237 = l.v78;
            l.v238 = l.v79;
            return Some(if (l.v237 != -1_i64) { 273 } else { 275 });
        }
        273 => {
            l.v6 = (l.v241 as i64);
            l.v220 = 0_i64;
            l.v218 = l.v237;
            l.v216 = l.v238;
            l.v214 = l.v243;
            l.v212 = 0_i64;
            return Some(266);
        }
        274 => {
            return Some(285);
        }
        275 => {
            l.v6 = 293370939650_i64;
            l.v240 = l.v244;
            l.v239 = l.v243;
            return Some(if (l.v244 != 293370939650_i64) { 276 } else { 282 });
        }
        276 => {
            l.v245 = (l.v238.wrapping_add(l.v233));
            l.v246 = ((l.a3 as i64).wrapping_sub(l.v245));
            l.v236 = l.v246;
            l.v234 = l.v245;
            l.v220 = l.v247;
            l.v218 = 0_i64;
            l.v216 = 158913789955_i64;
            l.v214 = l.v243;
            l.v212 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(266);
        }
        278 => {
            return Some(281);
        }
        279 => {
            return Some(272);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x115ff40 | source=crates/kr-ui/src/image.rs:720 | blocks=280..310
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115ff40_part7(l: &mut Locals115FF40, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(284);
        }
        282 => {
            return Some(308);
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
            l.v248 = l.v249;
            l.v250 = l.v251;
            l.v252 = l.v253;
            l.v254 = l.v255;
            l.v257 = l.v256;
            l.v258 = l.v259;
            // function_517000(&v137);
            l.v77 = l.v258;
            l.v75 = l.v257;
            l.v73 = l.v254;
            l.v71 = l.v252;
            l.v69 = l.v205;
            l.v66 = l.v250;
            l.v65 = l.v248;
            return Some(256);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v261 = l.v260;
            l.v262 = l.v263;
            l.v265 = (l.v261.wrapping_add(l.v264));
            // function_1510fc0(&v78, &v137, v265, v262, 0);
            l.v266 = l.v78;
            l.v267 = l.v79;
            return Some(if (l.v266 != -1_i64) { 289 } else { 291 });
        }
        289 => {
            l.v259 = l.v262;
            l.v256 = l.v265;
            l.v255 = l.v267;
            l.v253 = 0_i64;
            l.v251 = l.v266;
            l.v249 = 0_i64;
            return Some(286);
        }
        290 => {
            return Some(305);
        }
        291 => {
            l.v240 = 293370939650_i64;
            l.v239 = l.v267;
            return Some(if (0_i64 != 293370939650_i64) { 292 } else { 302 });
        }
        292 => {
            l.v268 = l.v202;
            l.v210 = 0_i64;
            l.v209 = l.v269;
            return Some(if (l.v268 != -1_i64) { 293 } else { 295 });
        }
        293 => {
            return Some(260);
        }
        294 => {
            return Some(301);
        }
        295 => {
            l.v270 = (l.v267.wrapping_add(l.v261));
            l.v271 = ((l.v272 as i64).wrapping_sub(l.v270));
            l.v263 = l.v271;
            l.v260 = l.v270;
            l.v259 = l.v271;
            l.v256 = l.v270;
            l.v255 = 158913789955_i64;
            l.v253 = 0_i64;
            l.v251 = 0_i64;
            l.v249 = l.v269;
            return Some(if (0_i64 == 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(286);
        }
        297 => {
            return Some(300);
        }
        298 => {
            return Some(288);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(304);
        }
        302 => {
            return Some(308);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            // function_517870(&v78);
            l.v77 = 0_i64;
            l.v75 = 0_i64;
            l.v73 = 0_i64;
            l.v71 = l.v207;
            l.v69 = l.v205;
            l.v66 = 3_i64;
            l.v65 = l.v206;
            return Some(256);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v274 = l.v239;
            l.v275 = l.v240;
            l.v6 = 40_i64;
            l.v276 = 0_i64;
            l.v220 = l.v276;
            l.v218 = 0_i64;
            l.v216 = 158913789955_i64;
            l.v214 = l.v274;
            l.v212 = 0_i64;
            return Some(266);
        }
        309 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x115ff40 | size=8237B | source=crates/kr-ui/src/image.rs:720
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:719 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_115ff40(a1: i64, a2: i64, a3: u64, a4: i64, a5: i64, a6: i64, a7: i64, a8: i64, a9: i64) -> i64 {
    let mut l = Locals115FF40 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        data: 0_i64,
        dest_mem: 0_i64,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        result: 0_i64,
        result2: 0_i64,
        result3: 0_i8,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i128,
        v107: 0_i32,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i128,
        v112: 0_i64,
        v113: 0_i64,
        v115: 0_i64,
        v117: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i32,
        v155: 0_i64,
        v156: 0_i32,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i128,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_u64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_i128,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i128,
        v204: 0_i128,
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
        v227: 0_i128,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_i128,
        v231: 0_i128,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_u32,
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
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_u64,
        v273: 0_i128,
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
        v283: 0_u32,
        v284: 0_i64,
        v285: 0_u32,
        v286: 0_i64,
        v289: 0_i128,
        v29: 0_i64,
        v290: 0_u64,
        v291: 0_u64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_u64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_u64,
        v304: 0_u64,
        v305: 0_i64,
        v306: 0_i64,
        v308: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v316: 0_i8,
        v317: 0_i8,
        v318: 0_i8,
        v319: 0_i8,
        v320: 0_i8,
        v321: 0_i8,
        v322: 0_i128,
        v323: 0_i128,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_u64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v34: 0_u64,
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
        v45: 0_i64,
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
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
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
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_115ff40_part0(&mut l, _pc),
            1 => sub_115ff40_part1(&mut l, _pc),
            2 => sub_115ff40_part2(&mut l, _pc),
            3 => sub_115ff40_part3(&mut l, _pc),
            4 => sub_115ff40_part4(&mut l, _pc),
            5 => sub_115ff40_part5(&mut l, _pc),
            6 => sub_115ff40_part6(&mut l, _pc),
            7 => sub_115ff40_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=539 | chunks=14
#[allow(dead_code)]
struct Locals1164950 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u32,
    a5: i64,
    a6: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    mem4: Vec<u8>,
    mem5: i64,
    mem6: Vec<u8>,
    size: i64,
    size2: i32,
    v1: i64,
    v10: i64,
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
    v11: i32,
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
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i8,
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
    v143: u64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: u64,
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
    v181: i64,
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
    v211: i8,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: u64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i128,
    v226: i64,
    v227: u32,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: u64,
    v236: i128,
    v237: i128,
    v238: u64,
    v24: i64,
    v240: i128,
    v241: i128,
    v242: i32,
    v243: i128,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i128,
    v248: i64,
    v249: i8,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i8,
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
    v3: u64,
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
    v315: i128,
    v316: i128,
    v317: i128,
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
    v328: i8,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i8,
    v342: i64,
    v343: i64,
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
    v357: u64,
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
    v391: i128,
    v392: i128,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i8,
    v4: i64,
    v40: i64,
    v400: u64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: u64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v42: i64,
    v43: i64,
    v44: i64,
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
    v6: i8,
    v60: i64,
    v61: i64,
    v63: i64,
    v64: i64,
    v65: i8,
    v66: i8,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i8,
    v70: i64,
    v71: i8,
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
    v83: i8,
    v84: i8,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i128,
    v92: i128,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i32,
    v98: i32,
    v99: u64,
    _ret: i64,
}

// split-helper 1/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part0(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v3 = (l.v2 as u64);
            l.v4 = (l.a4 as i64);
            l.v5 = 0_i64;
            // function_34ea90((int64_t *)&v6, a2, v5);
            l.v7 = (0_i64 as i8);
            l.v8 = l.v4;
            return Some(if ((l.v6 as i64) == 0_i64) { 1 } else { 23 });
        }
        1 => {
            // function_351dc0((int64_t *)&v11, v2, v3, (int64_t)"<svgrustbothhomeweekHome1280formzoomt", 4, v2);
            // function_5f7e90(&v12, (int64_t *)&v11);
            l.v9 = 0_i64;
            l.v10 = l.v4;
            return Some(if (l.v12 != 1_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(326);
        }
        3 => {
            return Some(22);
        }
        4 => {
            return Some(if (l.v2 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(332);
        }
        6 => {
            return Some(21);
        }
        7 => {
            return Some(if ((l.v3 as i64) > l.v2) { 8 } else { 14 });
        }
        8 => {
            return Some(if (0_i64 > -65_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(332);
        }
        10 => {
            return Some(13);
        }
        11 => {
            return Some(372);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(20);
        }
        14 => {
            return Some(if ((l.v3 as i64) != l.v2) { 15 } else { 17 });
        }
        15 => {
            return Some(372);
        }
        16 => {
            return Some(19);
        }
        17 => {
            return Some(332);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(25);
        }
        23 => {
            return Some(292);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v13 = l.v1;
            l.v15 = l.v14;
            l.v17 = l.v16;
            l.v9 = l.v18;
            l.v10 = 0_i64;
            return Some(if (l.v25 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(326);
        }
        28 => {
            return Some(43);
        }
        29 => {
            return Some(if (l.v25 >= l.v26) { 30 } else { 36 });
        }
        30 => {
            l.v13 = l.v1;
            l.v15 = l.v14;
            l.v17 = l.v16;
            l.v9 = l.v18;
            l.v10 = l.v26;
            l.v24 = l.v25;
            l.v23 = l.a3;
            l.v22 = l.v1;
            l.v21 = l.v16;
            l.v19 = l.v18;
            l.v20 = l.v26;
            return Some(if (l.v25 != l.v26) { 31 } else { 33 });
        }
        31 => {
            return Some(374);
        }
        32 => {
            return Some(35);
        }
        33 => {
            return Some(326);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(42);
        }
        36 => {
            l.v13 = l.v1;
            l.v15 = l.v14;
            l.v17 = l.v16;
            l.v9 = l.v18;
            l.v10 = l.v25;
            l.v24 = l.v25;
            l.v23 = l.a3;
            l.v22 = l.v1;
            l.v21 = l.v16;
            l.v19 = l.v18;
            l.v20 = l.v26;
            return Some(if (0_i64 < -64_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(374);
        }
        38 => {
            return Some(41);
        }
        39 => {
            return Some(326);
        }
        _ => None,
    }
}

// split-helper 2/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part1(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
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
            l.v28 = l.v27;
            l.v30 = l.v29;
            l.v32 = l.v31;
            l.v33 = l.v28;
            l.v34 = 1_i64;
            l.v36 = l.v35;
            l.v37 = 0_i64;
            return Some(if (l.v30 == 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(180);
        }
        46 => {
            return Some(58);
        }
        47 => {
            l.v55 = l.v48;
            l.v56 = l.v52;
            l.v57 = l.v50;
            return Some(if (l.v30 >= l.v35) { 48 } else { 52 });
        }
        48 => {
            l.v46 = l.v30;
            l.v51 = l.v57;
            l.v53 = l.v56;
            l.v49 = l.v55;
            l.v42 = l.v28;
            l.v39 = l.v35;
            l.v47 = l.v30;
            l.v45 = l.v31;
            l.v44 = l.v54;
            l.v43 = l.v28;
            l.v38 = l.v35;
            l.v40 = l.v35;
            return Some(if (l.v30 != l.v35) { 49 } else { 51 });
        }
        49 => {
            return Some(379);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(56);
        }
        52 => {
            l.v46 = l.v30;
            l.v51 = l.v57;
            l.v53 = l.v56;
            l.v49 = l.v55;
            l.v42 = l.v28;
            l.v39 = l.v30;
            l.v47 = l.v30;
            l.v45 = l.v31;
            l.v44 = l.v54;
            l.v43 = l.v28;
            l.v38 = l.v35;
            l.v40 = l.v41;
            return Some(if (0_i64 < -64_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(379);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(243);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v29 = l.v58;
            l.v50 = l.v59;
            l.v52 = l.v60;
            l.v48 = 62_i64;
            l.v27 = l.v61;
            l.v41 = l.v35;
            l.v46 = l.v58;
            l.v51 = l.v59;
            l.v53 = l.v60;
            // unsigned char v62;
            l.v49 = 0_i64;
            l.v42 = l.v61;
            l.v39 = l.v35;
            return Some(if (0_i64 == 62_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(44);
        }
        61 => {
            return Some(64);
        }
        62 => {
            return Some(243);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v64 = l.v63;
            l.v66 = ((l.v65 as i64) as i8);
            return Some(if (l.v67 != 0_i64) { 66 } else { 67 });
        }
        66 => {
            // free(v68);
            return Some(67);
        }
        67 => {
            l.v70 = l.v69;
            l.v71 = ((l.v66 as i64) as i8);
            l.v72 = l.v64;
            return Some(if (l.v73 == 3_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(233);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v74 = (l.v73.wrapping_add(1_i64));
            l.v75 = 0_i64;
            l.v76 = (l.v75.wrapping_add(l.v54));
            l.v77 = 0_i64;
            l.v78 = l.v77;
            l.v79 = l.v76;
            l.v80 = l.v75;
            l.v81 = l.v74;
            l.v82 = l.v64;
            l.v83 = ((l.v66 as i64) as i8);
            l.v70 = l.v69;
            l.v71 = ((l.v66 as i64) as i8);
            l.v72 = l.v64;
            return Some(if (l.v77 == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(233);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(184);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v121;
            // unsigned char v144;
            return Some(if (0_i64 != 34_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(65);
        }
        77 => {
            return Some(92);
        }
        78 => {
            l.v145 = ((l.v143 as i64).wrapping_add(l.v96));
            l.v133 = l.v1;
            l.v136 = l.v69;
            l.v132 = l.v146;
            l.v142 = 4_i64;
            l.v141 = 1_i64;
            l.v140 = 0_i64;
            l.v138 = l.v137;
            l.v135 = l.v126;
            l.v134 = l.v147;
            l.v139 = l.v147;
            l.v131 = ((l.v84 as i64) as i8);
            l.v128 = l.v96;
            l.v127 = l.v145;
            l.v125 = l.v121;
            l.v122 = l.v73;
            l.v123 = l.v95;
            l.v124 = l.a2;
            return Some(if (l.v145 < 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(376);
        }
        _ => None,
    }
}

// split-helper 3/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part2(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(91);
        }
        81 => {
            l.v130 = l.v129;
            return Some(if (l.v96 == 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(507);
        }
        83 => {
            return Some(90);
        }
        84 => {
            l.v133 = l.v1;
            l.v136 = l.v69;
            l.v132 = l.v146;
            l.v142 = 4_i64;
            l.v141 = 1_i64;
            l.v140 = 0_i64;
            l.v138 = l.v137;
            l.v135 = l.v126;
            l.v134 = l.v147;
            l.v139 = l.v147;
            l.v131 = ((l.v84 as i64) as i8);
            l.v128 = l.v96;
            l.v127 = l.v145;
            l.v125 = l.v121;
            l.v122 = l.v73;
            l.v123 = l.v95;
            l.v124 = l.a2;
            return Some(if (0_i64 < -64_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(376);
        }
        86 => {
            return Some(89);
        }
        87 => {
            return Some(507);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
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
            l.v148 = l.v111;
            l.v143 = ((l.v112.wrapping_add(l.v103)) as u64);
            l.v149 = ((l.v143 as i64).wrapping_add(1_i64));
            return Some(if ((l.v143 as i64) >= (l.v99 as i64)) { 94 } else { 98 });
        }
        94 => {
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v113;
            l.v150 = l.v113;
            return Some(if (l.v149 > (l.v99 as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(65);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(105);
        }
        98 => {
            l.v151 = ((l.v143 as i64).wrapping_add(l.v100));
            // v144 = *(char *)v151;
            l.v121 = 0_i64;
            l.v129 = l.v103;
            return Some(if (l.v149 > (l.v99 as i64)) { 99 } else { 101 });
        }
        99 => {
            return Some(75);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v150 = l.v121;
            l.v129 = l.v149;
            return Some(if (0_i64 == 34_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(75);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v105 = l.v148;
            l.v101 = l.v149;
            l.v102 = l.v150;
            return Some(199);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v152 = (l.v117 as u64);
            l.v153 = (l.v107.wrapping_add((8_i64.wrapping_add(l.v118))));
            l.v154 = l.v118;
            l.v155 = 0_i64;
            l.v156 = 0_i64;
            l.v119 = -9187201950435737472_i64;
            l.v120 = l.v154;
            return Some(108);
        }
        108 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 109 } else { 113 });
        }
        109 => {
            l.v157 = (l.v154.wrapping_add(16_i64));
            l.v158 = l.v157;
            l.v159 = (l.v153.wrapping_add(16_i64));
            l.v119 = -9187201950435737472_i64;
            l.v120 = l.v157;
            return Some(if (l.v157 > (l.v152 as i64)) { 110 } else { 112 });
        }
        110 => {
            return Some(113);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v153 = l.v159;
            l.v154 = l.v158;
            l.v155 = 0_i64;
            l.v156 = 0_i64;
            l.v119 = -9187201950435737472_i64;
            l.v120 = l.v154;
            return Some(108);
        }
        113 => {
            return Some(115);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v160 = l.v120;
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v106;
            return Some(if (l.v106 == l.v160) { 116 } else { 118 });
        }
        116 => {
            return Some(65);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v161 = (l.v106.wrapping_sub(l.v160));
            l.v162 = 0_i64;
            l.v163 = (l.v162.wrapping_add(l.v160));
            l.v111 = l.v119;
            l.v112 = l.v163;
            l.v113 = l.v160;
            return Some(119);
        }
        119 => {
            return Some(if (0_i64 != 34_i64) { 120 } else { 124 });
        }
        _ => None,
    }
}

// split-helper 4/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part3(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v164 = (l.v162.wrapping_add(1_i64));
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v160;
            l.v165 = l.v164;
            return Some(if (l.v161 == l.v164) { 121 } else { 123 });
        }
        121 => {
            return Some(65);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v162 = l.v165;
            l.v163 = (l.v162.wrapping_add(l.v160));
            l.v111 = l.v119;
            l.v112 = l.v163;
            l.v113 = l.v160;
            return Some(119);
        }
        124 => {
            return Some(93);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v166 = l.v69;
            l.v167 = l.v137;
            l.v168 = l.v96;
            l.v169 = l.a2;
            l.v170 = l.v85;
            l.v171 = 0_i64;
            l.v172 = l.v73;
            l.v173 = l.v95;
            return Some(368);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v321 = l.v1;
            l.v322 = l.v146;
            l.v323 = l.v370;
            l.v324 = l.v246;
            l.v325 = l.v371;
            l.v326 = l.v372;
            l.v327 = l.v126;
            l.v331 = l.v248;
            l.v318 = l.v248;
            l.v328 = ((l.v249 as i64) as i8);
            l.v329 = l.a3;
            l.v319 = l.v250;
            l.v320 = l.v251;
            l.v330 = l.v347;
            l.v332 = l.a2;
            return Some(if (l.v250 > (l.v190.wrapping_sub(l.v248))) { 129 } else { 131 });
        }
        129 => {
            return Some(381);
        }
        130 => {
            return Some(137);
        }
        131 => {
            l.v201 = l.v1;
            l.v205 = l.v146;
            l.v192 = l.v370;
            l.v194 = l.v246;
            l.v196 = l.v371;
            l.v187 = l.v372;
            l.v203 = l.v126;
            l.v211 = ((l.v249 as i64) as i8);
            l.v188 = l.v250;
            l.v199 = l.a3;
            l.v186 = l.v245;
            l.v207 = l.v347;
            l.v185 = l.v248;
            l.v210 = l.a2;
            return Some(if (l.v250 == 0_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(418);
        }
        133 => {
            return Some(136);
        }
        134 => {
            return Some(395);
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
            panic!("capacity overflow");
            l.v191 = l.v374;
            l.v193 = l.v348;
            l.v195 = l.v375;
            l.v197 = l.v373;
            l.v198 = l.v350;
            l.v200 = l.v353;
            l.v202 = l.v352;
            l.v204 = l.v146;
            l.v206 = l.v354;
            l.v208 = -1_i64;
            l.v209 = l.a2;
            return Some(383);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v376 = (l.v286.wrapping_add(l.v282));
            l.v377 = (l.v376.wrapping_add(1_i64));
            l.v303 = l.v376;
            l.v304 = l.v377;
            l.v305 = l.v288;
            l.v306 = l.v289;
            l.v307 = l.v377;
            l.v308 = l.v287;
            l.v309 = l.v288;
            l.v310 = l.v289;
            return Some(if (l.v376 >= l.v35) { 141 } else { 143 });
        }
        141 => {
            return Some(146);
        }
        142 => {
            return Some(145);
        }
        143 => {
            return Some(151);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v378 = l.v307;
            l.v379 = l.v309;
            l.v380 = l.v310;
            l.v29 = l.v35;
            l.v50 = l.v307;
            l.v52 = l.v307;
            l.v48 = l.v308;
            l.v27 = l.v309;
            l.v41 = l.v310;
            return Some(if (l.v307 > l.v35) { 147 } else { 149 });
        }
        147 => {
            return Some(44);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(167);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v61 = l.v305;
            l.v60 = l.v304;
            l.v58 = l.v303;
            // v62 = *(char *)(v58 + v31);
            l.v59 = l.v282;
            return Some(if (l.v60 > l.v35) { 152 } else { 154 });
        }
        152 => {
            return Some(59);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v378 = l.v60;
            l.v379 = l.v61;
            l.v380 = l.v306;
            l.v59 = l.v60;
            return Some(if (0_i64 == 62_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(59);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(167);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v410 = (l.v295 as u64);
            l.v411 = (l.v282.wrapping_add(l.v31));
            l.v384 = (l.v411.wrapping_add(8_i64));
            l.v412 = l.v296;
            l.v413 = 0_i64;
            l.v414 = 0_i64;
            l.v382 = 0_i64;
            l.v297 = l.v412;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part4(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(if (l.v382 == -9187201950435737472_i64) { 161 } else { 165 });
        }
        161 => {
            l.v415 = (l.v412.wrapping_add(16_i64));
            l.v416 = l.v415;
            l.v297 = l.v415;
            return Some(if (l.v415 > (l.v410 as i64)) { 162 } else { 164 });
        }
        162 => {
            return Some(165);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v412 = l.v416;
            l.v413 = 0_i64;
            l.v414 = 0_i64;
            l.v382 = 0_i64;
            l.v297 = l.v412;
            return Some(160);
        }
        165 => {
            return Some(169);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v277 = l.v378;
            l.v278 = l.v379;
            l.v280 = l.v380;
            return Some(448);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v381 = l.v382;
            l.v383 = l.v384;
            l.v385 = l.v297;
            l.v29 = l.v35;
            l.v50 = l.v282;
            l.v52 = l.v284;
            l.v48 = l.v283;
            l.v27 = l.v383;
            l.v41 = l.v381;
            return Some(if (l.v283 == l.v385) { 170 } else { 172 });
        }
        170 => {
            return Some(44);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v386 = (l.v385.wrapping_add(l.v284));
            l.v387 = (l.v35.wrapping_sub((l.v385.wrapping_sub(l.v282))));
            l.v388 = 0_i64;
            return Some(173);
        }
        173 => {
            return Some(if (0_i64 != 62_i64) { 174 } else { 178 });
        }
        174 => {
            l.v389 = (l.v388.wrapping_add(1_i64));
            l.v390 = l.v389;
            l.v29 = l.v35;
            l.v50 = l.v282;
            l.v52 = l.v386;
            l.v48 = l.v387;
            l.v27 = l.v383;
            l.v41 = l.v381;
            return Some(if (l.v387 == l.v389) { 175 } else { 177 });
        }
        175 => {
            return Some(44);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v388 = l.v390;
            return Some(173);
        }
        178 => {
            l.v286 = (l.v388.wrapping_add(l.v385));
            l.v287 = l.v387;
            l.v288 = l.v383;
            l.v289 = l.v381;
            return Some(140);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v69 = l.v37;
            l.v95 = l.v34;
            l.v137 = l.v32;
            l.v228 = l.v69;
            l.v11 = (0_i64 as i32);
            l.size = 0_i64;
            l.v391 = (0_i64 as i128);
            l.v312 = 0_i64;
            // __asm_movsd_92(v391);
            l.v392 = (0_i64 as i128);
            // __asm_movsd_92(v392);
            // __asm_movsd_92(v392);
            l.v78 = l.size;
            l.v79 = l.v54;
            l.v80 = 0_i64;
            l.v81 = 0_i64;
            l.v82 = l.v33;
            l.v83 = ((l.v254 as i64) as i8);
            l.v70 = l.v258;
            l.v71 = ((l.v254 as i64) as i8);
            l.v72 = l.v33;
            return Some(if (l.size != 0_i64) { 181 } else { 232 });
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(if true { 183 } else { 231 });
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v84 = ((l.v83 as i64) as i8);
            l.v85 = l.v82;
            l.v73 = l.v81;
            l.v86 = (l.v80.wrapping_add(l.v54));
            l.v87 = 0_i64;
            l.v88 = 0_i64;
            l.v89 = 0_i64;
            l.v90 = l.v78;
            l.v91 = ((l.v92 as i64) as i128);
            // function_30d440(&v12, &g52, (int64_t *)&v91, v89);
            l.v67 = l.v12;
            l.v93 = l.v94;
            // function_351dc0(&v12, v95, v69, v2, v93, v85);
            // function_5f7e90((int64_t *)&v91, &v12);
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v85;
            return Some(if ((l.v91 as i64) != 0_i64) { 185 } else { 229 });
        }
        185 => {
            l.v96 = (l.v93.wrapping_add(22164864_i64));
            return Some(if (l.v96 != 0_i64) { 186 } else { 196 });
        }
        186 => {
            return Some(if (l.v69 > l.v96) { 187 } else { 191 });
        }
        187 => {
            return Some(if (0_i64 <= 191_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(126);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(195);
        }
        191 => {
            return Some(if (l.v69 != l.v96) { 192 } else { 194 });
        }
        192 => {
            return Some(126);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v97 = (l.v87 as i32);
            l.v98 = (l.v88 as i32);
            l.v99 = ((l.v69.wrapping_sub(l.v96)) as u64);
            l.v100 = (l.v96.wrapping_add(l.v95));
            l.v101 = 0_i64;
            l.v102 = l.v85;
            return Some(197);
        }
        197 => {
            return Some(if true { 198 } else { 228 });
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v103 = l.v101;
            l.v104 = l.v105;
            l.v106 = ((l.v99 as i64).wrapping_sub(l.v103));
            l.v107 = (l.v103.wrapping_add(l.v100));
            return Some(if (l.v106 < 16_i64) { 200 } else { 211 });
        }
        _ => None,
    }
}

// split-helper 6/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part5(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v102;
            l.v108 = 0_i64;
            return Some(if ((l.v99 as i64) == l.v103) { 201 } else { 203 });
        }
        201 => {
            return Some(228);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(if (0_i64 != 34_i64) { 205 } else { 209 });
        }
        205 => {
            // v108++;
            return Some(if (l.v106 == l.v108) { 206 } else { 208 });
        }
        206 => {
            return Some(65);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(204);
        }
        209 => {
            return Some(93);
        }
        210 => {
            return Some(227);
        }
        211 => {
            l.v109 = 0_i64;
            return Some(if (l.v109 != 0_i64) { 212 } else { 224 });
        }
        212 => {
            l.v110 = 0_i64;
            l.v111 = l.v104;
            l.v112 = l.v110;
            l.v113 = l.v109;
            return Some(213);
        }
        213 => {
            return Some(if (0_i64 != 34_i64) { 214 } else { 222 });
        }
        214 => {
            l.v114 = (l.v110.wrapping_add(1_i64));
            l.v115 = l.v114;
            return Some(if (l.v109 == l.v114) { 215 } else { 221 });
        }
        215 => {
            l.v116 = (l.v106.wrapping_sub(16_i64));
            l.v117 = l.v116;
            l.v118 = l.v109;
            l.v119 = l.v104;
            l.v120 = l.v109;
            return Some(if (l.v109 > l.v116) { 216 } else { 218 });
        }
        216 => {
            return Some(115);
        }
        217 => {
            return Some(220);
        }
        218 => {
            return Some(107);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v110 = l.v115;
            l.v111 = l.v104;
            l.v112 = l.v110;
            l.v113 = l.v109;
            return Some(213);
        }
        222 => {
            return Some(93);
        }
        223 => {
            return Some(226);
        }
        224 => {
            l.v117 = (l.v106.wrapping_sub(16_i64));
            l.v118 = 0_i64;
            return Some(107);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(197);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(65);
        }
        230 => {
            return Some(182);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v393 = l.v72;
            return Some(if (l.v69 > (l.v190.wrapping_sub(l.v147))) { 234 } else { 236 });
        }
        234 => {
            // function_1dc630(&v190, v147, v69, 1, 1, v393);
            // memcpy: memcpy((int64_t *)(v147 + v126), (int64_t *)v95, (int32_t)v69);
            l.v394 = l.v126;
            return Some(251);
        }
        235 => {
            return Some(242);
        }
        236 => {
            l.v394 = l.v276;
            return Some(if (l.v69 == 0_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(251);
        }
        238 => {
            return Some(241);
        }
        239 => {
            // memcpy: memcpy((int64_t *)(v147 + v126), (int64_t *)v95, (int32_t)v69);
            l.v394 = l.v126;
            return Some(251);
        }
        _ => None,
    }
}

// split-helper 7/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part6(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v374 = l.v260;
            l.v348 = l.v263;
            l.v375 = l.v264;
            l.v349 = l.v46;
            l.v373 = l.v51;
            l.v350 = l.v31;
            l.v351 = l.v53;
            l.v352 = l.v49;
            l.v353 = 4485090715960753726_i64;
            l.v354 = l.v35;
            return Some(if (l.v39 < 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(138);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.size2 = (l.v39 as i32);
            l.mem6 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            l.v395 = l.v39;
            return Some(if l.mem6.is_empty() { 247 } else { 249 });
        }
        247 => {
            panic!("allocation failed");
        }
        248 => {
            return Some(249);
        }
        249 => {
            // memcpy: memcpy(mem6, (int64_t *)v31, size2);
            l.v32 = (l.v39.wrapping_add(l.v31));
            l.v33 = l.v42;
            l.v34 = (l.mem6.len() as i64);
            l.v36 = (l.v35.wrapping_sub(l.v39));
            l.v37 = l.v39;
            return Some(180);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(if (l.v228 != 0_i64) { 252 } else { 253 });
        }
        252 => {
            // free((int64_t *)v95);
            return Some(253);
        }
        253 => {
            l.v396 = (l.v69.wrapping_add(l.v147));
            // function_351dc0((int64_t *)&v11, v137, v36, (int64_t)"<filter<?xmlGMTjanjullist-itemtable-caption-webkit-boxtable-header-grouptable-foote...
            // function_5f7e90(&v12, (int64_t *)&v11);
            l.v252 = l.v393;
            l.v253 = l.v36;
            l.v254 = ((l.v71 as i64) as i8);
            l.v255 = l.v396;
            l.v267 = l.v137;
            l.v265 = 0_i64;
            l.v256 = 1_i64;
            l.v257 = l.v394;
            l.v261 = 4_i64;
            l.v258 = l.v70;
            l.v370 = 4_i64;
            l.v245 = l.v394;
            l.v246 = 1_i64;
            l.v371 = 0_i64;
            l.v372 = l.v137;
            l.v248 = l.v396;
            l.v249 = ((l.v71 as i64) as i8);
            l.v250 = l.v36;
            l.v251 = l.v393;
            return Some(if (l.v12 != 1_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(128);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(432);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v397 = (l.v360.wrapping_add(l.v356));
            l.v398 = (l.v397.wrapping_add(1_i64));
            return Some(if (l.v397 >= l.v26) { 259 } else { 263 });
        }
        259 => {
            return Some(if (l.v398 > l.v26) { 260 } else { 262 });
        }
        260 => {
            return Some(26);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(271);
        }
        263 => {
            l.v399 = (0_i64 as i8);
            return Some(if (0_i64 != 0_i64) { 264 } else { 270 });
        }
        264 => {
            l.v25 = l.v397;
            l.v16 = l.v398;
            l.v13 = l.v1;
            l.v15 = l.v14;
            l.v17 = l.v398;
            l.v9 = l.v18;
            l.v10 = l.v26;
            return Some(if ((l.v399 as i64) == 62_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(26);
        }
        266 => {
            return Some(269);
        }
        267 => {
            return Some(326);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v355 = l.v398;
            return Some(335);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v400 = (l.v367 as u64);
            l.v401 = l.v368;
            l.v402 = 0_i64;
            l.v403 = 0_i64;
            l.v369 = l.v401;
            return Some(274);
        }
        274 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 275 } else { 279 });
        }
        275 => {
            l.v404 = (l.v401.wrapping_add(16_i64));
            l.v405 = l.v404;
            l.v369 = l.v404;
            return Some(if (l.v404 > (l.v400 as i64)) { 276 } else { 278 });
        }
        276 => {
            return Some(279);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v401 = l.v405;
            l.v402 = 0_i64;
            l.v403 = 0_i64;
            l.v369 = l.v401;
            return Some(274);
        }
        279 => {
            return Some(281);
        }
        _ => None,
    }
}

// split-helper 8/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part7(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v25 = l.v26;
            l.v16 = l.v358;
            return Some(if ((l.v357 as i64) == l.v369) { 282 } else { 284 });
        }
        282 => {
            return Some(26);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v406 = (l.v369.wrapping_add(l.v358));
            l.v407 = ((l.v357 as i64).wrapping_sub(l.v369));
            l.v408 = 0_i64;
            return Some(285);
        }
        285 => {
            return Some(if (0_i64 != 62_i64) { 286 } else { 290 });
        }
        286 => {
            l.v409 = (l.v408.wrapping_add(1_i64));
            l.v25 = l.v26;
            l.v16 = l.v406;
            return Some(if (l.v407 == l.v409) { 287 } else { 289 });
        }
        287 => {
            return Some(26);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v408 = l.v409;
            return Some(285);
        }
        290 => {
            l.v360 = (l.v408.wrapping_add(l.v369));
            return Some(258);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.mem2 = vec![0u8; (15_i64 as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 293 } else { 295 });
        }
        293 => {
            panic!("allocation failed");
            l.v345 = l.v344;
            l.v346 = l.v8;
            return Some(366);
        }
        294 => {
            return Some(325);
        }
        295 => {
            l.v146 = (l.mem2.len() as i64);
            l.v6 = (15_i64 as i8);
            // *(int64_t *)(v146 + 7) = 0x6e616d6f52207765;
            // *mem2 = 0x654e2073656d6954;
            l.mem3 = vec![0u8; (24_i64 as usize).min(65536)];
            return Some(if l.mem3.is_empty() { 296 } else { 298 });
        }
        296 => {
            panic!("allocation failed");
            return Some(370);
        }
        297 => {
            return Some(324);
        }
        298 => {
            l.v347 = (l.mem3.len() as i64);
            l.mem4 = vec![0u8; (2_i64 as usize).min(65536)];
            l.v345 = l.v146;
            l.v346 = l.v347;
            return Some(if l.mem4.is_empty() { 299 } else { 301 });
        }
        299 => {
            return Some(366);
        }
        300 => {
            return Some(323);
        }
        301 => {
            // *(int16_t *)mem4 = (int16_t)&g244;
            // *mem3 = 2;
            // *(int64_t *)(v347 + 8) = (int64_t)mem4;
            // *(int64_t *)(v347 + 16) = 2;
            // __asm_movups(v247, __asm_movaps(g30));
            // function_34ea90((int64_t *)&v11, a2, a3);
            return Some(if ((l.v11 as i64) != 1_i64) { 302 } else { 320 });
        }
        302 => {
            l.v193 = (l.v247 as i64);
            l.v198 = l.a3;
            l.v200 = l.v1;
            l.v202 = 0_i64;
            l.v204 = l.v146;
            l.v206 = l.v347;
            l.v208 = -1_i64;
            l.v209 = l.a2;
            return Some(if (0_i64 == 0_i64) { 303 } else { 305 });
        }
        303 => {
            return Some(383);
        }
        304 => {
            return Some(319);
        }
        305 => {
            l.v348 = (l.v247 as i64);
            l.v349 = l.size;
            l.v350 = l.a3;
            l.v351 = 7_i64;
            l.v352 = 0_i64;
            l.v353 = l.v1;
            l.v354 = l.v347;
            return Some(if (l.size >= 0_i64) { 306 } else { 316 });
        }
        306 => {
            return Some(if (l.size == 0_i64) { 307 } else { 309 });
        }
        307 => {
            return Some(426);
        }
        308 => {
            return Some(315);
        }
        309 => {
            l.mem5 = 0_i64;
            l.v183 = l.size;
            return Some(if (l.mem5 == 0_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(393);
        }
        311 => {
            return Some(314);
        }
        312 => {
            return Some(426);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(318);
        }
        316 => {
            return Some(138);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(322);
        }
        _ => None,
    }
}

// split-helper 9/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part8(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            l.v193 = (l.v247 as i64);
            l.v197 = l.a3;
            l.v198 = l.a3;
            l.v200 = l.v1;
            l.v202 = 0_i64;
            l.v204 = l.v146;
            l.v206 = l.v347;
            l.v208 = -1_i64;
            l.v209 = l.a2;
            return Some(383);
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
            l.v343 = 0_i64;
            l.v333 = l.v13;
            l.v259 = l.v15;
            l.v7 = (1_i64 as i8);
            l.v244 = l.v17;
            l.v344 = l.v9;
            l.v8 = l.v10;
            return Some(if (l.v343 == 0_i64) { 327 } else { 330 });
        }
        327 => {
            l.v333 = l.v13;
            l.v259 = l.v15;
            l.v7 = (0_i64 as i8);
            l.v244 = l.v17;
            l.v344 = l.v9;
            l.v8 = l.v10;
            return Some(if ((l.a4 as i64) != 0_i64) { 328 } else { 329 });
        }
        328 => {
            l.v333 = l.v13;
            l.v259 = l.v15;
            l.v7 = (0_i64 as i8);
            l.v244 = l.v17;
            l.v344 = l.v9;
            l.v8 = l.v10;
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(292);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v26 = ((l.v3 as i64).wrapping_sub(l.v2));
            l.v18 = 0_i64;
            l.v14 = (l.v18.wrapping_add(8_i64));
            l.v355 = 0_i64;
            return Some(333);
        }
        333 => {
            return Some(if true { 334 } else { 364 });
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v356 = l.v355;
            l.v357 = ((l.v26.wrapping_sub(l.v356)) as u64);
            l.v358 = (l.v356.wrapping_add(l.v18));
            return Some(if ((l.v357 as i64) < 16_i64) { 336 } else { 347 });
        }
        336 => {
            l.v25 = l.v26;
            l.v16 = l.v358;
            return Some(if (l.v26 == l.v356) { 337 } else { 339 });
        }
        337 => {
            return Some(364);
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v359 = 0_i64;
            l.v360 = l.v359;
            return Some(340);
        }
        340 => {
            return Some(if (0_i64 != 62_i64) { 341 } else { 345 });
        }
        341 => {
            l.v361 = (l.v359.wrapping_add(1_i64));
            l.v25 = l.v26;
            l.v16 = l.v358;
            return Some(if ((l.v357 as i64) == l.v361) { 342 } else { 344 });
        }
        342 => {
            return Some(26);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v359 = l.v361;
            l.v360 = l.v359;
            return Some(340);
        }
        345 => {
            return Some(258);
        }
        346 => {
            return Some(363);
        }
        347 => {
            l.v362 = 0_i64;
            return Some(if (l.v362 != 0_i64) { 348 } else { 360 });
        }
        348 => {
            l.v363 = 0_i64;
            l.v360 = l.v363;
            return Some(349);
        }
        349 => {
            return Some(if (0_i64 != 62_i64) { 350 } else { 358 });
        }
        350 => {
            l.v364 = (l.v363.wrapping_add(1_i64));
            l.v365 = l.v364;
            return Some(if (l.v362 == l.v364) { 351 } else { 357 });
        }
        351 => {
            l.v366 = ((l.v357 as i64).wrapping_sub(16_i64));
            l.v367 = l.v366;
            l.v368 = l.v362;
            l.v369 = l.v362;
            return Some(if (l.v362 > l.v366) { 352 } else { 354 });
        }
        352 => {
            return Some(281);
        }
        353 => {
            return Some(356);
        }
        354 => {
            return Some(273);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v363 = l.v365;
            l.v360 = l.v363;
            return Some(349);
        }
        358 => {
            return Some(258);
        }
        359 => {
            return Some(362);
        }
        _ => None,
    }
}

// split-helper 10/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part9(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v367 = ((l.v357 as i64).wrapping_sub(16_i64));
            l.v368 = 0_i64;
            return Some(273);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(333);
        }
        364 => {
            return Some(26);
        }
        365 => {
            return Some(366);
        }
        366 => {
            panic!("allocation failed");
            l.v242 = (0_i64 as i32);
            l.v91 = (0_i64 as i128);
            l.v12 = 0_i64;
            l.v94 = 0_i64;
            // function_1724b0(&g53, &v12, &g132, (int64_t *)&v91);
            l.v166 = l.v259;
            l.v168 = l.a3;
            l.v169 = l.v1;
            l.v170 = l.v244;
            l.v171 = l.v345;
            l.v172 = l.v346;
            l.v173 = l.v342;
            return Some(368);
        }
        367 => {
            return Some(368);
        }
        368 => {
            l.v174 = l.v166;
            // function_1726a0(v173, v174, v168, v174, &g122, v170);
            l.v175 = l.v167;
            l.v24 = l.v174;
            l.v23 = l.v168;
            l.v22 = l.v169;
            l.v21 = l.v170;
            l.v19 = l.v171;
            l.v20 = l.v172;
            l.v176 = l.v173;
            return Some(374);
        }
        369 => {
            return Some(370);
        }
        370 => {
            panic!("allocation failed");
            l.v133 = l.v333;
            l.v136 = l.v259;
            l.v132 = l.v334;
            l.v142 = l.v335;
            l.v141 = (l.v247 as i64);
            l.v140 = l.v336;
            l.v138 = l.v337;
            l.v135 = l.v338;
            l.v134 = l.v339;
            l.v139 = l.v340;
            l.v131 = ((l.v341 as i64) as i8);
            l.v128 = l.a3;
            l.v127 = l.v1;
            l.v125 = l.v244;
            l.v122 = l.v8;
            l.v123 = l.v342;
            l.v124 = l.a2;
            return Some(376);
        }
        371 => {
            return Some(372);
        }
        372 => {
            // function_1726a0(v2, v3, v2, v3, &g82, v2);
            l.v9 = 0_i64;
            l.v10 = l.v4;
            return Some(326);
        }
        373 => {
            return Some(374);
        }
        374 => {
            // function_1726a0(v19, v20, 0, v24, &g79, v21);
            l.v177 = l.v175;
            l.v178 = l.v23;
            l.v179 = l.v22;
            l.v180 = l.v21;
            l.v181 = l.v20;
            l.v182 = l.v176;
            return Some(378);
        }
        375 => {
            return Some(376);
        }
        376 => {
            // function_1726a0(v123, v136, v128, v127, &g123, v125);
            l.v321 = l.v133;
            l.v322 = l.v132;
            l.v323 = l.v142;
            l.v324 = l.v141;
            l.v325 = l.v140;
            l.v326 = l.v138;
            l.v327 = l.v135;
            l.v331 = l.v134;
            l.v318 = l.v139;
            l.v328 = ((l.v131 as i64) as i8);
            l.v329 = l.v128;
            l.v319 = l.v127;
            l.v320 = l.v125;
            l.v330 = l.v122;
            l.v332 = l.v124;
            return Some(381);
        }
        377 => {
            return Some(378);
        }
        378 => {
            // function_1726a0(v177, v179, 0, v182, (char (**)[26])&g133, v180);
            l.v47 = l.v182;
            l.v45 = l.v178;
            l.v44 = l.v179;
            l.v43 = l.v180;
            l.v38 = l.v181;
            l.v40 = l.v182;
            return Some(379);
        }
        379 => {
            // function_1726a0(v45, v38, 0, v47, (char (**)[26])&g133, v43);
            l.v183 = l.v44;
            l.v184 = l.v40;
            return Some(393);
        }
        380 => {
            return Some(381);
        }
        381 => {
            // function_1dc630(&v190, v318, v319, 1, 1, v320);
            l.v201 = l.v321;
            l.v205 = l.v322;
            l.v192 = l.v323;
            l.v194 = l.v324;
            l.v196 = l.v325;
            l.v187 = l.v326;
            l.v203 = l.v327;
            l.v211 = ((l.v328 as i64) as i8);
            l.v188 = l.v319;
            l.v199 = l.v329;
            l.v186 = l.v327;
            l.v207 = l.v330;
            l.v185 = l.v331;
            l.v210 = l.v332;
            return Some(395);
        }
        382 => {
            return Some(383);
        }
        383 => {
            l.v212 = l.v208;
            l.v213 = l.v206;
            l.v214 = l.v204;
            l.v215 = l.v202;
            l.v216 = l.v200;
            l.v217 = l.v195;
            l.v218 = l.v193;
            l.v219 = l.v191;
            l.v220 = (0_i64 as u64);
            l.v221 = 0_i64;
            return Some(if ((l.v220 as i64) < 2_i64) { 384 } else { 386 });
        }
        384 => {
            return Some(397);
        }
        385 => {
            return Some(392);
        }
        386 => {
            l.v222 = -9223372036854775776_i64;
            return Some(if (0_i64 == -29921_i64) { 387 } else { 389 });
        }
        387 => {
            return Some(424);
        }
        388 => {
            return Some(391);
        }
        389 => {
            return Some(397);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(393);
        }
        393 => {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        394 => {
            return Some(395);
        }
        395 => {
            // memcpy: memcpy((int64_t *)(v185 + v186), (int64_t *)v187, (int32_t)v188);
            l.v189 = l.v190;
            return Some(418);
        }
        396 => {
            return Some(397);
        }
        397 => {
            // function_34ea90(&v12, v221, v220);
            l.v222 = -9223372036854775777_i64;
            return Some(if (l.v12 != 1_i64) { 398 } else { 415 });
        }
        398 => {
            // function_1a1b99b((int64_t *)&v11, v2, v94, (int64_t *)&v6);
            l.v223 = l.v219;
            return Some(if ((l.v11 as i64) == -1_i64) { 399 } else { 401 });
        }
        399 => {
            return Some(486);
        }
        _ => None,
    }
}

// split-helper 11/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part10(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(414);
        }
        401 => {
            l.v311 = 0_i64;
            // memcpy: memcpy(&v12, &v312, 352);
            l.v313 = 0_i64;
            l.mem = vec![0u8; (408_i64 as usize).min(65536)];
            return Some(if l.mem.is_empty() { 402 } else { 404 });
        }
        402 => {
            return Some(370);
        }
        403 => {
            return Some(413);
        }
        404 => {
            l.v314 = (l.mem.len() as i64);
            // *mem = 1;
            // *(int64_t *)(v314 + 8) = 1;
            // *(int64_t *)(v314 + 16) = (int64_t)v11;
            // __asm_movups(*(int128_t *)(v314 + 24), __asm_movaps((int128_t)v311));
            // *(int64_t *)(v314 + 40) = v218;
            // memcpy: memcpy((int64_t *)(v314 + 48), &v12, 352);
            l.v315 = (0_i64 as i128);
            // __asm_movlps(*(int64_t *)(v314 + 400), v315);
            return Some(if ((l.v7 as i64) != 0_i64) { 405 } else { 406 });
        }
        405 => {
            l.v317 = (0_i64 as i128);
            l.v316 = (0_i64 as i128);
            return Some(407);
        }
        406 => {
            l.v316 = (0_i64 as i128);
            return Some(407);
        }
        407 => {
            // *(int32_t *)v216 = 1;
            // *(int64_t *)(v216 + 8) = v314;
            // *(int32_t *)(v216 + 16) = (int32_t)__asm_movss(v316);
            // *(int32_t *)(v216 + 20) = (int32_t)__asm_movss(__asm_shufps(v315, v315, 85));
            // *(int64_t *)(v216 + 24) = 0;
            return Some(if (l.v212 < -1_i64) { 408 } else { 410 });
        }
        408 => {
            // free((int64_t *)v215);
            return Some(503);
        }
        409 => {
            return Some(412);
        }
        410 => {
            return Some(503);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(417);
        }
        415 => {
            return Some(424);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v191 = l.v192;
            l.v193 = l.v194;
            l.v195 = l.v196;
            l.v197 = (l.v185.wrapping_add(l.v188));
            l.v198 = l.v199;
            l.v200 = l.v201;
            l.v202 = l.v203;
            l.v204 = l.v205;
            l.v206 = l.v207;
            l.v208 = l.v189;
            l.v209 = l.v210;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v211 as i64).wrapping_rem(_d) } }) == 0_i64) { 419 } else { 422 });
        }
        419 => {
            l.v191 = l.v192;
            l.v193 = l.v194;
            l.v195 = l.v196;
            l.v197 = l.v188;
            l.v198 = l.v199;
            l.v200 = l.v201;
            l.v202 = l.v203;
            l.v204 = l.v205;
            l.v206 = l.v207;
            l.v208 = -1_i64;
            l.v209 = l.v210;
            return Some(if (l.v189 != 0_i64) { 420 } else { 421 });
        }
        420 => {
            // free((int64_t *)v203);
            l.v191 = l.v192;
            l.v193 = l.v194;
            l.v195 = l.v196;
            l.v197 = l.v188;
            l.v198 = l.v199;
            l.v200 = l.v201;
            l.v202 = l.v203;
            l.v204 = l.v205;
            l.v206 = l.v207;
            l.v208 = -1_i64;
            l.v209 = l.v210;
            return Some(421);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(383);
        }
        423 => {
            return Some(424);
        }
        424 => {
            l.v11 = (-1_i64 as i32);
            l.v223 = l.v222;
            return Some(486);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v126 = l.mem5;
            l.v190 = l.size;
            // function_351dc0((int64_t *)&v11, v2, size, (int64_t)"<filter<?xmlGMTjanjullist-itemtable-caption-webkit-boxtable-header-grouptable-footer...
            // function_5f7e90(&v12, (int64_t *)&v11);
            l.v245 = l.v126;
            l.v246 = (l.v247 as i64);
            l.v248 = 0_i64;
            l.v249 = (0_i64 as i8);
            l.v250 = l.size;
            l.v251 = l.v244;
            return Some(if (l.v12 != 1_i64) { 427 } else { 429 });
        }
        427 => {
            return Some(128);
        }
        428 => {
            return Some(485);
        }
        429 => {
            l.v54 = 0_i64;
            l.v92 = (0_i64 as i128);
            l.v243 = (0_i64 as i128);
            l.v68 = l.v2;
            l.v252 = l.v244;
            l.v253 = l.size;
            l.v254 = (0_i64 as i8);
            l.v255 = 0_i64;
            l.v256 = (l.v247 as i64);
            l.v257 = l.v126;
            l.v258 = l.v259;
            return Some(430);
        }
        430 => {
            return Some(if true { 431 } else { 483 });
        }
        431 => {
            return Some(432);
        }
        432 => {
            l.v260 = l.v261;
            l.v262 = l.v257;
            l.v263 = l.v256;
            l.v264 = l.v265;
            l.v266 = l.v267;
            l.v268 = l.v255;
            l.v269 = l.v253;
            l.v270 = l.v252;
            l.v271 = l.v266;
            l.v272 = l.v262;
            l.v273 = l.v269;
            return Some(if (l.v2 != 0_i64) { 433 } else { 445 });
        }
        433 => {
            l.v274 = (l.v269.wrapping_sub(l.v2));
            return Some(if (0_i64 == 0_i64) { 434 } else { 438 });
        }
        434 => {
            l.v177 = l.v266;
            l.v178 = l.a3;
            l.v179 = l.v269;
            l.v180 = l.v270;
            l.v181 = l.v274;
            return Some(if (l.v274 != 0_i64) { 435 } else { 437 });
        }
        435 => {
            return Some(483);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(442);
        }
        438 => {
            l.v177 = l.v266;
            l.v178 = l.a3;
            l.v179 = l.v269;
            l.v180 = l.v270;
            l.v181 = l.v274;
            return Some(if (0_i64 <= 191_i64) { 439 } else { 441 });
        }
        439 => {
            return Some(483);
        }
        _ => None,
    }
}

// split-helper 12/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part11(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v275 = l.v262;
            return Some(if (l.v2 > (l.v190.wrapping_sub(l.v268))) { 443 } else { 444 });
        }
        443 => {
            // function_1dc630(&v190, v268, v2, 1, 1, v270);
            l.v275 = l.v126;
            return Some(444);
        }
        444 => {
            l.v272 = l.v275;
            // memcpy: memcpy((int64_t *)(v272 + v268), (int64_t *)v266, (int32_t)v2);
            l.v271 = (l.v266.wrapping_add(l.v2));
            l.v273 = l.v274;
            return Some(445);
        }
        445 => {
            l.v35 = l.v273;
            l.v276 = l.v272;
            l.v31 = l.v271;
            l.v147 = (l.v268.wrapping_add(l.v2));
            l.v277 = 0_i64;
            l.v278 = l.v270;
            return Some(446);
        }
        446 => {
            return Some(if true { 447 } else { 481 });
        }
        447 => {
            return Some(448);
        }
        448 => {
            l.v279 = l.v280;
            l.v281 = l.v278;
            l.v282 = l.v277;
            l.v283 = (l.v35.wrapping_sub(l.v282));
            l.v284 = (l.v282.wrapping_add(l.v31));
            return Some(if (l.v283 < 16_i64) { 449 } else { 460 });
        }
        449 => {
            l.v29 = l.v35;
            l.v50 = l.v35;
            l.v52 = l.v284;
            l.v48 = l.v283;
            l.v27 = l.v281;
            l.v41 = l.v279;
            return Some(if (l.v35 == l.v282) { 450 } else { 452 });
        }
        450 => {
            return Some(481);
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v285 = 0_i64;
            l.v286 = l.v285;
            l.v287 = l.v283;
            l.v288 = l.v281;
            l.v289 = l.v279;
            return Some(453);
        }
        453 => {
            return Some(if (0_i64 != 62_i64) { 454 } else { 458 });
        }
        454 => {
            l.v290 = (l.v285.wrapping_add(1_i64));
            l.v29 = l.v35;
            l.v50 = l.v282;
            l.v52 = l.v284;
            l.v48 = l.v283;
            l.v27 = l.v281;
            l.v41 = l.v279;
            return Some(if (l.v283 == l.v290) { 455 } else { 457 });
        }
        455 => {
            return Some(44);
        }
        456 => {
            return Some(457);
        }
        457 => {
            l.v285 = l.v290;
            l.v286 = l.v285;
            l.v287 = l.v283;
            l.v288 = l.v281;
            l.v289 = l.v279;
            return Some(453);
        }
        458 => {
            return Some(140);
        }
        459 => {
            return Some(480);
        }
        460 => {
            l.v291 = 0_i64;
            l.v292 = 0_i64;
            return Some(if (l.v291 != 0_i64) { 461 } else { 477 });
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(if (0_i64 != 62_i64) { 463 } else { 471 });
        }
        463 => {
            l.v293 = (l.v292.wrapping_add(1_i64));
            l.v292 = l.v293;
            return Some(if (l.v291 == l.v293) { 464 } else { 470 });
        }
        464 => {
            l.v294 = (l.v283.wrapping_sub(16_i64));
            l.v295 = l.v294;
            l.v296 = l.v291;
            l.v297 = l.v291;
            l.v298 = l.v281;
            l.v299 = l.v279;
            return Some(if (l.v291 > l.v294) { 465 } else { 467 });
        }
        465 => {
            return Some(169);
        }
        466 => {
            return Some(469);
        }
        467 => {
            return Some(159);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(462);
        }
        471 => {
            l.v301 = (l.v300.wrapping_add(l.v282));
            l.v302 = (l.v301.wrapping_add(1_i64));
            l.v303 = l.v301;
            l.v304 = l.v302;
            l.v305 = l.v281;
            l.v306 = l.v279;
            l.v307 = l.v302;
            l.v308 = l.v283;
            l.v309 = l.v281;
            l.v310 = l.v279;
            return Some(if (l.v301 < l.v35) { 472 } else { 474 });
        }
        472 => {
            return Some(151);
        }
        473 => {
            return Some(476);
        }
        474 => {
            return Some(146);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(479);
        }
        477 => {
            l.v295 = (l.v283.wrapping_sub(16_i64));
            l.v296 = 0_i64;
            return Some(159);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part12(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(446);
        }
        481 => {
            return Some(44);
        }
        482 => {
            return Some(430);
        }
        483 => {
            return Some(378);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v224 = l.v223;
            l.v225 = (0_i64 as i128);
            // __asm_movaps_98(__asm_movups_97((int128_t)(int64_t)v217));
            l.v94 = 0_i64;
            l.v12 = l.v224;
            l.v91 = (0_i64 as i128);
            l.v226 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v226 != 5_i64) { 487 } else { 489 });
        }
        487 => {
            l.v227 = (0_i64 as u32);
            l._ret = 0_i64;
            return None;
        }
        488 => {
            return Some(489);
        }
        489 => {
            l.v190 = 0_i64;
            l.v228 = 0_i64;
            l.v229 = 0_i64;
            return Some(if (l.v229 != 0_i64) { 490 } else { 492 });
        }
        490 => {
            panic!("runtime panic");
            l.v227 = (0_i64 as u32);
            l._ret = 0_i64;
            return None;
        }
        491 => {
            return Some(492);
        }
        492 => {
            l.v232 = 0_i64;
            l.v233 = l.v12;
            return Some(if (l.v233 <= -9223372036854775778_i64) { 493 } else { 497 });
        }
        493 => {
            return Some(if (0_i64 < -9223372036854775781_i64) { 494 } else { 496 });
        }
        494 => {
            l._ret = 0_i64;
            return None;
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(497);
        }
        497 => {
            // *(int64_t *)(v216 + 24) = 0;
            // __asm_movups(*(int128_t *)(v216 + 8), __asm_movaps((int128_t)v232));
            // *(int32_t *)v216 = -1;
            return Some(if (l.v212 >= -1_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(503);
        }
        499 => {
            return Some(502);
        }
        500 => {
            // free((int64_t *)v215);
            return Some(503);
        }
        501 => {
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            // free((int64_t *)v214);
            l.v234 = l.v213;
            return Some(if (0_i64 != 0_i64) { 504 } else { 505 });
        }
        504 => {
            // free((int64_t *)*(int64_t *)(v213 + 8));
            return Some(505);
        }
        505 => {
            // free(v234);
            l._ret = 0_i64;
            return None;
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(if (l.v145 == l.v69) { 508 } else { 510 });
        }
        508 => {
            return Some(517);
        }
        509 => {
            return Some(516);
        }
        510 => {
            l.v133 = l.v1;
            l.v136 = l.v69;
            l.v132 = l.v146;
            l.v142 = 4_i64;
            l.v141 = 1_i64;
            l.v140 = 0_i64;
            l.v138 = l.v137;
            l.v135 = l.v126;
            l.v134 = l.v147;
            l.v139 = l.v147;
            l.v131 = ((l.v84 as i64) as i8);
            l.v128 = l.v96;
            l.v127 = l.v145;
            l.v125 = l.v121;
            l.v122 = l.v73;
            l.v123 = l.v95;
            l.v124 = l.a2;
            return Some(if (0_i64 < -64_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(376);
        }
        512 => {
            return Some(515);
        }
        513 => {
            return Some(517);
        }
        514 => {
            return Some(515);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(517);
        }
        517 => {
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v121;
            return Some(if ((l.v143 as i64) == 0_i64) { 518 } else { 520 });
        }
        518 => {
            return Some(65);
        }
        519 => {
            return Some(538);
        }
        _ => None,
    }
}

// split-helper 14/14 | addr=0x1164950 | source=crates/kr-ui/src/image.rs:822 | blocks=520..539
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1164950_part13(l: &mut Locals1164950, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v121;
            return Some(if (0_i64 != 37_i64) { 521 } else { 523 });
        }
        521 => {
            return Some(65);
        }
        522 => {
            return Some(537);
        }
        523 => {
            l.v235 = (0_i64 as u64);
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v121;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v235 as i64).wrapping_rem(_d) } }) != 0_i64) { 524 } else { 526 });
        }
        524 => {
            return Some(65);
        }
        525 => {
            return Some(536);
        }
        526 => {
            l.v236 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            // __asm_ucomiss(v236, v237);
            l.v238 = (0_i64 as u64);
            // unsigned char v239 = llvm_ctpop_i8((char)v238);
            l.v240 = (0_i64 as i128);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i32);
            // __asm_ucomiss(v241, v240);
            l.v65 = ((l.v84 as i64) as i8);
            l.v63 = l.v121;
            return Some(if (0_i64 == ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } })) { 527 } else { 529 });
        }
        527 => {
            return Some(65);
        }
        528 => {
            return Some(535);
        }
        529 => {
            l.v91 = ((l.v243 as i64) as i128);
            // function_30d440(&v12, &g45, (int64_t *)&v91, v148);
            // function_10c8480(&v228, v96, v145, v2, v94, &g124);
            l.v65 = (1_i64 as i8);
            l.v63 = 0_i64;
            return Some(if (l.v12 == 0_i64) { 530 } else { 532 });
        }
        530 => {
            return Some(65);
        }
        531 => {
            return Some(534);
        }
        532 => {
            // free(v68);
            l.v65 = (1_i64 as i8);
            l.v63 = 0_i64;
            return Some(65);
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
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1164950 | size=5502B | source=crates/kr-ui/src/image.rs:822
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:799 | confidence=medium (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1164950(a1: i64, a2: i64, a3: i64, a4: u32, a5: i64, a6: i64) -> i64 {
    let mut l = Locals1164950 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        mem4: Vec::new(),
        mem5: 0_i64,
        mem6: Vec::new(),
        size: 0_i64,
        size2: 0_i32,
        v1: 0_i64,
        v10: 0_i64,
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
        v11: 0_i32,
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
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i8,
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
        v143: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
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
        v181: 0_i64,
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
        v211: 0_i8,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i128,
        v226: 0_i64,
        v227: 0_u32,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_u64,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_u64,
        v24: 0_i64,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i32,
        v243: 0_i128,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i128,
        v248: 0_i64,
        v249: 0_i8,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i8,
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
        v3: 0_u64,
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
        v315: 0_i128,
        v316: 0_i128,
        v317: 0_i128,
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
        v328: 0_i8,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i8,
        v342: 0_i64,
        v343: 0_i64,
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
        v357: 0_u64,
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
        v391: 0_i128,
        v392: 0_i128,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i8,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_u64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_u64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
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
        v6: 0_i8,
        v60: 0_i64,
        v61: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i8,
        v66: 0_i8,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i8,
        v70: 0_i64,
        v71: 0_i8,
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
        v83: 0_i8,
        v84: 0_i8,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i32,
        v98: 0_i32,
        v99: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1164950_part0(&mut l, _pc),
            1 => sub_1164950_part1(&mut l, _pc),
            2 => sub_1164950_part2(&mut l, _pc),
            3 => sub_1164950_part3(&mut l, _pc),
            4 => sub_1164950_part4(&mut l, _pc),
            5 => sub_1164950_part5(&mut l, _pc),
            6 => sub_1164950_part6(&mut l, _pc),
            7 => sub_1164950_part7(&mut l, _pc),
            8 => sub_1164950_part8(&mut l, _pc),
            9 => sub_1164950_part9(&mut l, _pc),
            10 => sub_1164950_part10(&mut l, _pc),
            11 => sub_1164950_part11(&mut l, _pc),
            12 => sub_1164950_part12(&mut l, _pc),
            13 => sub_1164950_part13(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xd8de82 | size=39B | source=crates/kr-ui/src/image.rs:895
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d8de82(a1: i64, a2: i64) -> i64 {
    let mut v1: u64 = 0_u64;
    let mut v2: u64 = 0_u64;
    v1 = (0_i64 as u64);
    v2 = (0_i64 as u64);
    if ((v2 as i64) > (v1 as i64)) {
        return 0_i64;
    }
    panic!("index out of bounds");
    0_i64
}

// evidence=native-exact | addr=0x10fa3f0 | size=702B | source=crates/kr-ui/src/image.rs:939 | panic_locs=1
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:939 | confidence=high
pub fn sub_10fa3f0() {
    todo!()
}

// split-locals | addr=0x115c290 | source=crates/kr-ui/src/image.rs:991 | blocks=145 | chunks=4
#[allow(dead_code)]
struct Locals115C290 {
    a1: i64,
    a3: i64,
    a4: i64,
    data: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    result: i64,
    size: i32,
    v1: i128,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: u64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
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
    v55: u64,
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
    v68: u64,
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
    v88: u64,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i128,
    _ret: i64,
}

// split-helper 1/4 | addr=0x115c290 | source=crates/kr-ui/src/image.rs:991 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115c290_part0(l: &mut Locals115C290, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = 0_i64;
            l.v4 = (l.a1.wrapping_add(200_i64));
            l.v5 = 0_i64;
            return Some(if (l.v5 == 0_i64) { 1 } else { 27 });
        }
        1 => {
            return Some(if (l.a3 >= 0_i64) { 2 } else { 24 });
        }
        2 => {
            return Some(if (l.a3 == 0_i64) { 3 } else { 9 });
        }
        3 => {
            l.v18 = 0_i64;
            l.v19 = (l.a1.wrapping_add(16_i64));
            l.v20 = l.v19;
            l.v21 = 0_i64;
            l.v7 = l.v20;
            l.v16 = l.v19;
            l.v14 = 1_i64;
            l.v11 = l.v21;
            l.v6 = l.v20;
            l.v17 = l.v19;
            l.v15 = 1_i64;
            l.v12 = l.v21;
            return Some(if (l.v21 != l.v4) { 4 } else { 6 });
        }
        4 => {
            return Some(90);
        }
        5 => {
            return Some(8);
        }
        6 => {
            return Some(132);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(23);
        }
        9 => {
            l.size = (l.a3 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            return Some(if l.mem.is_empty() { 10 } else { 12 });
        }
        10 => {
            return Some(88);
        }
        11 => {
            return Some(22);
        }
        12 => {
            l.v22 = l.data;
            // memcpy: memcpy(mem, v22, size);
            l.v18 = l.a3;
            l.v23 = (l.a1.wrapping_add(16_i64));
            l.v24 = l.v23;
            l.v25 = 0_i64;
            l.mem2 = vec![0u8; ((l.size as i64) as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 13 } else { 15 });
        }
        13 => {
            return Some(88);
        }
        14 => {
            return Some(21);
        }
        15 => {
            l.v26 = (l.mem2.len() as i64);
            // memcpy: memcpy(mem2, v22, size);
            l.v7 = l.v24;
            l.v16 = l.v23;
            l.v14 = l.v26;
            l.v11 = l.v25;
            l.v6 = l.v24;
            l.v17 = l.v23;
            l.v15 = l.v25;
            l.v12 = l.v25;
            return Some(if (l.v25 == l.v26) { 16 } else { 18 });
        }
        16 => {
            return Some(132);
        }
        17 => {
            return Some(20);
        }
        18 => {
            return Some(90);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(26);
        }
        24 => {
            panic!("capacity overflow");
            return Some(81);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(37);
        }
        27 => {
            l.v27 = 0_i64;
            l.v28 = (0_i64 as u64);
            return Some(if ((l.v28 as i64) > l.v27) { 28 } else { 34 });
        }
        28 => {
            l.v29 = 0_i64;
            l.v30 = (l.v29.wrapping_add(158_i64));
            l.v8 = l.v30;
            l.v9 = l.v27;
            l.v13 = l.v29;
            l.v10 = l.v27;
            return Some(if (0_i64 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(81);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(86);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(36);
        }
        34 => {
            panic!("index out of bounds");
            return Some(88);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            // function_115f570(&v34, v32, v33);
            return Some(39);
        }
        39 => {
            // function_115f980(a1, v35, &v34);
            l._ret = 0_i64;
            return None;
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x115c290 | source=crates/kr-ui/src/image.rs:991 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115c290_part1(l: &mut Locals115C290, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v39 = ((l.v37.wrapping_add(l.v38)) as u64);
            l.v40 = ((l.v39 as i64).wrapping_add(1_i64));
            l.v42 = ((l.v39 as i64).wrapping_add(l.v41));
            l.v43 = l.v40;
            return Some(if (0_i64 == 44_i64) { 42 } else { 60 });
        }
        42 => {
            l.v53 = (l.v52.wrapping_sub(l.v40));
            l.v54 = (l.v40.wrapping_add(l.v41));
            l.v32 = l.v54;
            l.v33 = l.v53;
            return Some(if ((l.v39 as i64) < 7_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(38);
        }
        44 => {
            return Some(59);
        }
        45 => {
            return Some(if (0_i64 != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(38);
        }
        47 => {
            return Some(58);
        }
        48 => {
            // function_115f800(&v34, v54, v53);
            return Some(if (l.v34 != -1_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(39);
        }
        50 => {
            return Some(57);
        }
        51 => {
            l.v55 = (0_i64 as u64);
            l.v48 = 3182967604875373612_i64;
            l.v50 = (l.v55 as i64);
            l.v49 = l.v35;
            l.v45 = l.v44;
            l.v47 = l.v46;
            return Some(if ((l.v55 as i64) > l.v35) { 52 } else { 54 });
        }
        52 => {
            // *(char *)(168 * v35 + 160 + *v51) = 3;
            l._ret = 0_i64;
            return None;
        }
        53 => {
            return Some(56);
        }
        54 => {
            return Some(138);
        }
        55 => {
            return Some(56);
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
            return Some(97);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v68 = (l.v66 as u64);
            l.v69 = l.v65;
            l.v70 = (l.data.wrapping_add((13_i64.wrapping_add((l.v38.wrapping_add(l.v69))))));
            l.v71 = 0_i64;
            l.v72 = 0_i64;
            l.v67 = l.v69;
            return Some(63);
        }
        63 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 64 } else { 68 });
        }
        64 => {
            l.v73 = (l.v69.wrapping_add(16_i64));
            l.v74 = l.v73;
            l.v67 = l.v73;
            return Some(if (l.v73 > (l.v68 as i64)) { 65 } else { 67 });
        }
        65 => {
            return Some(68);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v69 = l.v74;
            l.v70 = (l.data.wrapping_add((13_i64.wrapping_add((l.v38.wrapping_add(l.v69))))));
            l.v71 = 0_i64;
            l.v72 = 0_i64;
            l.v67 = l.v69;
            return Some(63);
        }
        68 => {
            return Some(70);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v32 = 1_i64;
            l.v33 = 0_i64;
            return Some(if (l.v56 == l.v67) { 71 } else { 73 });
        }
        71 => {
            return Some(38);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v75 = (l.v67.wrapping_add(l.v57));
            l.v76 = (l.v52.wrapping_sub((l.v67.wrapping_sub(l.v38))));
            l.v77 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if (0_i64 != 44_i64) { 75 } else { 79 });
        }
        75 => {
            l.v78 = (l.v77.wrapping_add(1_i64));
            l.v32 = 1_i64;
            l.v33 = 0_i64;
            return Some(if (l.v76 == l.v78) { 76 } else { 78 });
        }
        76 => {
            return Some(38);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v77 = l.v78;
            return Some(74);
        }
        79 => {
            l.v44 = l.v75;
            l.v46 = l.v76;
            l.v37 = (l.v77.wrapping_add(l.v67));
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x115c290 | source=crates/kr-ui/src/image.rs:991 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115c290_part2(l: &mut Locals115C290, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v79 = (l.v13.wrapping_add(160_i64));
            return Some(if (0_i64 == 0_i64) { 82 } else { 84 });
        }
        82 => {
            l._ret = 0_i64;
            return None;
        }
        83 => {
            return Some(84);
        }
        84 => {
            // __asm_ucomisd_98(__asm_movsd(v3), *(int64_t *)(v13 + 96));
            // *v79 = 0;
            l.v8 = (l.v13.wrapping_add(158_i64));
            l.v9 = l.v10;
            return Some(86);
        }
        85 => {
            return Some(86);
        }
        86 => {
            // *v8 = 0;
            l.v80 = l.v9;
            return Some(134);
        }
        87 => {
            return Some(88);
        }
        88 => {
            panic!("allocation failed");
            l.v48 = l.a4;
            l.v50 = l.a3;
            l.v49 = 1_i64;
            return Some(138);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v36 = l.v11;
            l.v51 = (l.a1.wrapping_add(8_i64));
            l.v92 = 0_i64;
            // *(int64_t *)v92 = a3;
            // *(int64_t *)(v92 + 8) = v14;
            // *(int64_t *)(v92 + 16) = a3;
            // *(int64_t *)(v92 + 24) = -1;
            // *(int64_t *)(v92 + 48) = -1;
            // *(int64_t *)(v92 + 72) = 0;
            // *(int32_t *)(v92 + 80) = -1;
            l.v93 = (0_i64 as i128);
            // __asm_movupd(*(int128_t *)(v92 + 96), v93);
            // *(int64_t *)(v92 + 112) = 0;
            // *(int64_t *)(v92 + 120) = 0x7ff8000000000000;
            // __asm_movupd(*(int128_t *)(v92 + 128), v93);
            // __asm_movupd(*(int128_t *)(v92 + 144), v93);
            // *(char *)(v92 + 160) = 0;
            // *v7 = v36 + 1;
            l.v35 = 0_i64;
            // function_115c750(v4, &v18, v35);
            return Some(if (l.a3 < 5_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(140);
        }
        92 => {
            return Some(131);
        }
        93 => {
            return Some(if (0_i64 == 0_i64) { 94 } else { 128 });
        }
        94 => {
            l.v52 = (l.a3.wrapping_sub(5_i64));
            l.v41 = (l.data.wrapping_add(5_i64));
            l.v43 = 0_i64;
            return Some(95);
        }
        95 => {
            return Some(if true { 96 } else { 126 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v38 = l.v43;
            l.v56 = (l.v52.wrapping_sub(l.v38));
            l.v57 = (l.v38.wrapping_add(l.v41));
            return Some(if (l.v56 < 16_i64) { 98 } else { 109 });
        }
        98 => {
            l.v32 = 1_i64;
            l.v33 = 0_i64;
            return Some(if (l.v52 == l.v38) { 99 } else { 101 });
        }
        99 => {
            return Some(126);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v58 = 0_i64;
            l.v44 = l.v57;
            l.v46 = l.v56;
            l.v37 = l.v58;
            return Some(102);
        }
        102 => {
            return Some(if (0_i64 != 44_i64) { 103 } else { 107 });
        }
        103 => {
            l.v59 = (l.v58.wrapping_add(1_i64));
            l.v32 = 1_i64;
            l.v33 = 0_i64;
            return Some(if (l.v56 == l.v59) { 104 } else { 106 });
        }
        104 => {
            return Some(38);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v58 = l.v59;
            l.v44 = l.v57;
            l.v46 = l.v56;
            l.v37 = l.v58;
            return Some(102);
        }
        107 => {
            return Some(41);
        }
        108 => {
            return Some(125);
        }
        109 => {
            l.v60 = 0_i64;
            return Some(if (l.v60 != 0_i64) { 110 } else { 122 });
        }
        110 => {
            l.v61 = 0_i64;
            l.v44 = l.v57;
            l.v46 = l.v56;
            l.v37 = l.v61;
            return Some(111);
        }
        111 => {
            return Some(if (0_i64 != 44_i64) { 112 } else { 120 });
        }
        112 => {
            l.v62 = (l.v61.wrapping_add(1_i64));
            l.v63 = l.v62;
            return Some(if (l.v60 == l.v62) { 113 } else { 119 });
        }
        113 => {
            l.v64 = (l.v56.wrapping_sub(16_i64));
            l.v65 = l.v60;
            l.v66 = l.v64;
            l.v67 = l.v60;
            return Some(if (l.v60 > l.v64) { 114 } else { 116 });
        }
        114 => {
            return Some(70);
        }
        115 => {
            return Some(118);
        }
        116 => {
            return Some(62);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v61 = l.v63;
            l.v44 = l.v57;
            l.v46 = l.v56;
            l.v37 = l.v61;
            return Some(111);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x115c290 | source=crates/kr-ui/src/image.rs:991 | blocks=120..145
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115c290_part3(l: &mut Locals115C290, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(41);
        }
        121 => {
            return Some(124);
        }
        122 => {
            l.v65 = 0_i64;
            l.v66 = (l.v56.wrapping_sub(16_i64));
            return Some(62);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(95);
        }
        126 => {
            return Some(38);
        }
        127 => {
            return Some(130);
        }
        128 => {
            return Some(140);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            // function_1deea0(a1);
            l.v7 = l.v6;
            l.v16 = l.v17;
            l.v14 = l.v15;
            l.v11 = l.v12;
            return Some(90);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v81 = (l.a1.wrapping_add(152_i64));
            l.v82 = l.v81;
            l.v83 = 0_i64;
            l.v84 = (l.a1.wrapping_add(176_i64));
            l.v85 = 0_i64;
            l.v86 = l.v85;
            l.v87 = l.v83;
            return Some(if (l.v85 == l.v83) { 135 } else { 136 });
        }
        135 => {
            // function_1def70(v81);
            l.v86 = 0_i64;
            l.v87 = 0_i64;
            return Some(136);
        }
        136 => {
            l.v88 = (l.v87 as u64);
            // *v84 = v86 + 1;
            l.v89 = (0_i64 as u64);
            l.v90 = 0_i64;
            l.v91 = 0_i64;
            // *(int32_t *)(4 * (v89 - v90) + v91) = (int32_t)v80;
            l._ret = 0_i64;
            return None;
        }
        137 => {
            return Some(138);
        }
        138 => {
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v80 = l.v36;
            return Some(if (0_i64 != 0_i64) { 141 } else { 143 });
        }
        141 => {
            l._ret = 0_i64;
            return None;
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(134);
        }
        144 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x115c290 | size=1205B | source=crates/kr-ui/src/image.rs:991
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:991 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_115c290(a1: i64, data: i64, a3: i64, a4: i64) -> i64 {
    let mut l = Locals115C290 {
        a1,
        a3,
        a4,
        data,
        mem: Vec::new(),
        mem2: Vec::new(),
        result: 0_i64,
        size: 0_i32,
        v1: 0_i128,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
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
        v55: 0_u64,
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
        v68: 0_u64,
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
        v88: 0_u64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_115c290_part0(&mut l, _pc),
            1 => sub_115c290_part1(&mut l, _pc),
            2 => sub_115c290_part2(&mut l, _pc),
            3 => sub_115c290_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x12e0990 | size=479B | source=crates/kr-ui/src/image.rs:1035
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12e0990(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12e0b37,
        Lab12e0aba,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                // unsigned char v1 = *(char *)(a3 + 23);
                if (0_i64 == -1_i64) {
                    return 255_i64;
                }
                // unsigned char v2 = v1 + 64;
                v3 = 0_i64;
                v4 = 0_i64;
                v5 = 0_i64;
                if (v5 != 0_i64) {
                    v6 = (0_i64 as u64);
                    v7 = (0_i64 as u64);
                    if ((v7 as i64) <= (v6 as i64)) {
                        panic!("index out of bounds");
                    }
                    result = 0_i64;
                    result2 = 0_i64;
                    if (0_i64 != 3_i64) {
                        return result;
                    }
                    if (0_i64 == 0_i64) {
                        return result2;
                    }
                    // __asm_ucomisd(v9, *(int64_t *)(result2 + 96));
                }
                v10 = (0_i64 as i128);
                v11 = 0_i64;
                if (0_i64 != 0_i64) {
                    panic!("runtime panic");
                    v12 = (a2.wrapping_add(8_i64));
                    v15 = 55_i64;
                    { _block = CfgBlock::Lab12e0b37; continue; }
                } else {
                    v21 = (0_i64 as i128);
                    v22 = (a2.wrapping_add(96_i64));
                    v23 = (0_i64 as u64);
                    if ((v23 as i64) < 5_i64) {
                        v24 = v22;
                        v25 = (v23 as i64);
                        v26 = a2;
                        if ((v23 as i64) == 4_i64) {
                            // function_1e1fc0(a2);
                            v24 = (a2.wrapping_add(8_i64));
                            v25 = 0_i64;
                            v26 = a3;
                        }
                        v27 = v24;
                        v28 = 0_i64;
                        // *(int64_t *)(v28 + 16) = 0;
                        // __asm_movupd(*(int128_t *)v28, __asm_movapd(v21));
                        // *v27 = *v27 + 1;
                        return 0_i64;
                    }
                    v29 = (a2.wrapping_add(8_i64));
                    v30 = 0_i64;
                    v13 = v29;
                    v18 = ((v21 as i64) as i128);
                    v14 = v30;
                    result3 = a3;
                    v16 = 0_i64;
                    v12 = v29;
                    v19 = ((v21 as i64) as i128);
                    v15 = a3;
                    v17 = 0_i64;
                    if (v30 == (v23 as i64)) {
                        { _block = CfgBlock::Lab12e0b37; continue; }
                    } else {
                        { _block = CfgBlock::Lab12e0aba; continue; }
                    }
                }
                _block = CfgBlock::Lab12e0b37;
                continue;
            }
            CfgBlock::Lab12e0b37 => {
                // function_1e1fc0(a2);
                v13 = v12;
                v18 = ((v19 as i64) as i128);
                v14 = 0_i64;
                result3 = v15;
                v16 = v17;
                { _block = CfgBlock::Lab12e0aba; continue; }
                _block = CfgBlock::Lab12e0aba;
                continue;
            }
            CfgBlock::Lab12e0aba => {
                v31 = 0_i64;
                // *(int64_t *)(v31 + 16) = v16;
                // __asm_movupd(*(int128_t *)v31, __asm_movapd(v18));
                // *v13 = v14 + 1;
                return result3;
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=358 | chunks=9
#[allow(dead_code)]
struct LocalsADEA90 {
    a1: i64,
    a2: i64,
    a3: i64,
    data: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    mem: Vec<u8>,
    n: u64,
    n2: i64,
    result: i64,
    size: i32,
    v1: i128,
    v10: u64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: i128,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i128,
    v109: i128,
    v11: i64,
    v110: i128,
    v111: i64,
    v112: i64,
    v113: i128,
    v114: i128,
    v115: i32,
    v116: i128,
    v117: i128,
    v118: i128,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: u64,
    v126: i128,
    v127: i128,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: u32,
    v136: u64,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: i128,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i64,
    v145: i64,
    v146: i128,
    v147: i128,
    v148: i64,
    v149: i128,
    v15: i128,
    v150: i64,
    v151: i8,
    v152: i64,
    v153: i8,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i128,
    v159: i128,
    v16: i128,
    v160: i64,
    v161: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i128,
    v20: i64,
    v21: i128,
    v22: i128,
    v23: i128,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i128,
    v3: i64,
    v30: i128,
    v31: i64,
    v32: i128,
    v33: i64,
    v34: i32,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i128,
    v39: i64,
    v4: i64,
    v40: i128,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: i128,
    v47: i128,
    v48: i32,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i128,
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
    v62: u64,
    v63: i128,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i128,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i32,
    v71: i64,
    v72: i64,
    v73: u64,
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i128,
    v80: i64,
    v81: i128,
    v82: i32,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i128,
    v95: i128,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part0(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = l.data2;
            return Some(if (0_i64 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l.v4 = l.v3;
            l.v6 = l.a1;
            l.v5 = (l.n as i64);
            return Some(40);
        }
        2 => {
            return Some(32);
        }
        3 => {
            return Some(if ((l.n as i64) < 17_i64) { 4 } else { 18 });
        }
        4 => {
            return Some(if ((l.n as i64) < 8_i64) { 5 } else { 15 });
        }
        5 => {
            return Some(if ((l.n as i64) < 4_i64) { 6 } else { 12 });
        }
        6 => {
            l.v3 = 2611923443488327891_i64;
            l.v7 = 1376283091369227076_i64;
            return Some(if ((l.n as i64) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(156);
        }
        8 => {
            return Some(11);
        }
        9 => {
            // unsigned char v8 = *(char *)(n / 2 + data2);
            // unsigned char v9 = *(char *)(n + data2 - 1);
            l.v3 = 2611923443488327680_i64;
            l.v7 = 0_i64;
            return Some(156);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(14);
        }
        12 => {
            l.v3 = 0_i64;
            l.v7 = 0_i64;
            return Some(156);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(17);
        }
        15 => {
            // v3 ^= 0x243f6a8885a308d3;
            l.v7 = 0_i64;
            return Some(156);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(31);
        }
        18 => {
            l.v10 = (((l.n as i64).wrapping_sub(17_i64)) as u64);
            l.v3 = 2611923443488327891_i64;
            return Some(if ((l.v10 as i64) < 16_i64) { 19 } else { 21 });
        }
        19 => {
            l.v3 = 1376283091369227076_i64;
            return Some(108);
        }
        20 => {
            return Some(30);
        }
        21 => {
            l.v3 = 2611923443488327891_i64;
            l.v11 = 0_i64;
            return Some(22);
        }
        22 => {
            return Some(if (l.v11 != 2_i64) { 23 } else { 24 });
        }
        23 => {
            // v11 -= 2;
            return Some(22);
        }
        24 => {
            return Some(if (0_i64 != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(108);
        }
        26 => {
            return Some(29);
        }
        27 => {
            l.v3 = 1376283091369227076_i64;
            return Some(108);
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
            return Some(33);
        }
        33 => {
            l.v13 = l.v12;
            l.v16 = (0_i64 as i128);
            l.v17 = l.v13;
            l.v18 = 1_i64;
            return Some(if (0_i64 != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(149);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(38);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v20 = (l.v19.wrapping_add(16_i64));
            l.v22 = ((l.v21 as i64) as i128);
            l.v23 = ((l.v14 as i64) as i128);
            l.v24 = l.v18;
            l.v26 = (l.v20.wrapping_add(l.v25));
            l.v27 = l.v17;
            l.v19 = l.v20;
            return Some(115);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part1(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.n2 = l.v5;
            l.v50 = ((l.v49 as i64) as i128);
            l.data4 = l.v4;
            l.v51 = ((l.v50 as i64) as i128);
            l.v52 = l.n2;
            l.v54 = l.v53;
            return Some(if (0_i64 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(73);
        }
        42 => {
            return Some(72);
        }
        43 => {
            return Some(if ((l.n as i64) < 17_i64) { 44 } else { 58 });
        }
        44 => {
            return Some(if ((l.n as i64) < 8_i64) { 45 } else { 55 });
        }
        45 => {
            return Some(if ((l.n as i64) < 4_i64) { 46 } else { 52 });
        }
        46 => {
            l.v3 = 2611923443488327891_i64;
            l.v55 = l.v6;
            return Some(if ((l.n as i64) == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(193);
        }
        48 => {
            return Some(51);
        }
        49 => {
            l.v3 = 2611923443488327680_i64;
            l.v55 = l.v6;
            return Some(193);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(54);
        }
        52 => {
            l.v3 = 0_i64;
            l.v55 = l.v6;
            return Some(193);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(57);
        }
        55 => {
            l.v3 = (l.data4 ^ 2611923443488327891_i64);
            l.v55 = l.v6;
            return Some(193);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(71);
        }
        58 => {
            l.v3 = 2611923443488327891_i64;
            return Some(if ((l.n as i64) < 33_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(154);
        }
        60 => {
            return Some(70);
        }
        61 => {
            l.v3 = 2611923443488327891_i64;
            l.v57 = (l.v56.wrapping_sub(2_i64));
            l.v56 = l.v57;
            // v58 += 32;
            return Some(62);
        }
        62 => {
            return Some(if (l.v57 != 0_i64) { 63 } else { 64 });
        }
        63 => {
            l.v59 = l.v58;
            l.v60 = l.v56;
            l.v61 = (l.v59.wrapping_add(32_i64));
            l.v57 = (l.v60.wrapping_sub(2_i64));
            l.v56 = l.v57;
            l.v58 = l.v61;
            return Some(62);
        }
        64 => {
            return Some(if (0_i64 != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(191);
        }
        66 => {
            return Some(69);
        }
        67 => {
            return Some(154);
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
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v63 = ((l.v51 as i64) as i128);
            l.v64 = (l.a3.wrapping_add(48_i64));
            l.v65 = l.v52;
            l.v66 = l.v54;
            return Some(75);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v67 = ((l.v63 as i64) as i128);
            l.v42 = 0_i64;
            return Some(if ((l.n as i64) < 0_i64) { 76 } else { 77 });
        }
        76 => {
            panic!("capacity overflow");
            return Some(77);
        }
        77 => {
            l.v68 = 1_i64;
            l.v69 = l.v66;
            return Some(if ((l.n as i64) == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(110);
        }
        79 => {
            return Some(107);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part2(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.size = ((l.n as i64) as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            return Some(if l.mem.is_empty() { 81 } else { 84 });
        }
        81 => {
            panic!("allocation failed");
            l.v70 = ((l.size as i64) as i32);
            l.v71 = (l.n as i64);
            return Some(82);
        }
        82 => {
            panic!("index out of bounds");
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v72 = (l.mem.len() as i64);
            // memcpy: memcpy(mem, (int64_t *)data2, size);
            return Some(if ((l.n as i64) < 17_i64) { 85 } else { 93 });
        }
        85 => {
            return Some(if ((l.n as i64) < 8_i64) { 86 } else { 90 });
        }
        86 => {
            return Some(if ((l.n as i64) < 4_i64) { 87 } else { 88 });
        }
        87 => {
            l.v68 = l.v72;
            l.v69 = l.v72;
            return Some(89);
        }
        88 => {
            l.v68 = l.v72;
            l.v69 = l.v72;
            return Some(89);
        }
        89 => {
            return Some(91);
        }
        90 => {
            l.v68 = l.v72;
            l.v69 = l.v72;
            return Some(91);
        }
        91 => {
            return Some(110);
        }
        92 => {
            return Some(106);
        }
        93 => {
            l.v3 = -6626703657320631856_i64;
            l.v73 = (((l.n as i64).wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v73 as i64) < 16_i64) { 94 } else { 96 });
        }
        94 => {
            l.v68 = l.v72;
            l.v69 = l.v72;
            return Some(110);
        }
        95 => {
            return Some(105);
        }
        96 => {
            l.v74 = 0_i64;
            return Some(97);
        }
        97 => {
            return Some(if (l.v74 != 2_i64) { 98 } else { 99 });
        }
        98 => {
            // v74 -= 2;
            return Some(97);
        }
        99 => {
            return Some(if (0_i64 == 0_i64) { 100 } else { 102 });
        }
        100 => {
            l.v68 = l.v72;
            l.v69 = l.v72;
            return Some(110);
        }
        101 => {
            return Some(104);
        }
        102 => {
            l.v68 = l.v72;
            l.v69 = l.v72;
            return Some(110);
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
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v3 = 0_i64;
            l.v7 = 0_i64;
            return Some(156);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v148 = (l.a1.wrapping_add(16_i64));
            return Some(if (0_i64 == 0_i64) { 111 } else { 112 });
        }
        111 => {
            // function_1d3930(a1, a1 + 32, 0);
            return Some(112);
        }
        112 => {
            l.v43 = 0_i64;
            l.v33 = 0_i64;
            l.v31 = 0_i64;
            l.v149 = (0_i64 as i128);
            l.data = l.v68;
            l.v22 = (0_i64 as i128);
            l.v23 = (0_i64 as i128);
            l.v24 = 0_i64;
            l.v26 = 0_i64;
            l.v27 = l.v69;
            l.v19 = 0_i64;
            return Some(113);
        }
        113 => {
            return Some(if true { 114 } else { 148 });
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v28 = l.v27;
            l.v29 = ((l.v23 as i64) as i128);
            l.v30 = ((l.v22 as i64) as i128);
            l.v25 = 0_i64;
            l.v32 = (0_i64 as i128);
            l.v34 = (0_i64 as i32);
            l.v21 = ((l.v30 as i64) as i128);
            l.v35 = ((l.v29 as i64) as i128);
            l.v36 = ((l.v32 as i64) as i128);
            return Some(if ((l.v34 as i64) != 0_i64) { 116 } else { 138 });
        }
        116 => {
            l.v37 = (0_i64 as i128);
            l.v38 = (0_i64 as i128);
            l.v39 = (l.v34 as i64);
            l.v40 = ((l.v29 as i64) as i128);
            l.v41 = 0_i64;
            return Some(if (0_i64 == (l.n as i64)) { 117 } else { 125 });
        }
        117 => {
            return Some(if (0_i64 == 0_i64) { 118 } else { 124 });
        }
        118 => {
            // *(int32_t *)(v41 - 8) = (int32_t)v42;
            l.result = l.v43;
            return Some(if ((l.n as i64) == 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(152);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part3(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            // free(data);
            l.result = l.v43;
            return Some(152);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v44 = (l.v39.wrapping_add(4294967295_i64));
            l.v45 = (0_i64 as u64);
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as i128);
            l.v39 = 0_i64;
            l.v21 = ((l.v46 as i64) as i128);
            l.v35 = ((l.v47 as i64) as i128);
            l.v36 = (0_i64 as i128);
            return Some(126);
        }
        126 => {
            return Some(if ((l.v45 as i64) != 0_i64) { 127 } else { 137 });
        }
        127 => {
            l.v40 = ((l.v47 as i64) as i128);
            l.v41 = 0_i64;
            return Some(if (0_i64 == (l.n as i64)) { 128 } else { 136 });
        }
        128 => {
            return Some(if (0_i64 == 0_i64) { 129 } else { 135 });
        }
        129 => {
            // *(int32_t *)(v41 - 8) = (int32_t)v42;
            l.result = l.v43;
            return Some(if ((l.n as i64) == 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(152);
        }
        131 => {
            return Some(134);
        }
        132 => {
            // free(data);
            l.result = l.v43;
            return Some(152);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v44 = (l.v39.wrapping_add(4294967295_i64));
            l.v45 = (0_i64 as u64);
            l.v46 = (0_i64 as i128);
            l.v47 = (0_i64 as i128);
            l.v39 = 0_i64;
            l.v21 = ((l.v46 as i64) as i128);
            l.v35 = ((l.v47 as i64) as i128);
            l.v36 = (0_i64 as i128);
            return Some(126);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v15 = ((l.v36 as i64) as i128);
            l.v14 = ((l.v35 as i64) as i128);
            l.v12 = l.v28;
            return Some(if (l.v24 == 1_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(33);
        }
        140 => {
            return Some(147);
        }
        141 => {
            l.v48 = (0_i64 as i32);
            l.v17 = l.v28;
            l.v18 = 0_i64;
            return Some(if ((l.v48 as i64) == 0_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(38);
        }
        143 => {
            return Some(146);
        }
        144 => {
            l.v12 = 0_i64;
            return Some(33);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(113);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v150 = (l.v13.wrapping_add(l.v33));
            l.v151 = (0_i64 as i8);
            l.v152 = l.v150;
            l.v153 = ((l.v151 as i64) as i8);
            l.v154 = l.v13;
            return Some(if ((l.v151 as i64) >= 0_i64) { 150 } else { 151 });
        }
        150 => {
            l.v155 = 0_i64;
            l.v156 = (l.v33.wrapping_add(l.v155));
            l.v152 = l.v156;
            l.v153 = (0_i64 as i8);
            l.v154 = l.v155;
            return Some(151);
        }
        151 => {
            // *v152 = 0;
            // *(char *)(v33 + 16 + (v154 - 16 & v31)) = 0;
            l.v157 = l.v148;
            l.v158 = (0_i64 as i128);
            l.v159 = (0_i64 as i128);
            // *v157 = (int128_t)__asm_movdqu_104(__asm_psubq(v158, v159));
            l.v160 = 0_i64;
            l.v161 = (l.v33.wrapping_sub(l.v160));
            // *(int64_t *)(v33 - 32 - v160) = n;
            // *(int64_t *)(v161 - 24) = v68;
            // *(int64_t *)(v161 - 16) = n;
            // *(int32_t *)(v161 - 8) = (int32_t)v42;
            l.result = l.v43;
            return Some(152);
        }
        152 => {
            l._ret = l.result;
            return None;
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v3 = 1376283091369227076_i64;
            return Some(191);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v75 = 0_i64;
            l.v76 = (0_i64 as i128);
            l.v3 = 0_i64;
            l.v77 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            l.v79 = ((l.v77 as i64) as i128);
            l.v80 = 0_i64;
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i32);
            l.v83 = ((l.v79 as i64) as i128);
            l.v84 = ((l.v78 as i64) as i128);
            l.v85 = ((l.v81 as i64) as i128);
            l.v86 = l.v7;
            l.v87 = 0_i64;
            return Some(if ((l.v82 as i64) != 0_i64) { 157 } else { 171 });
        }
        157 => {
            l.v92 = 0_i64;
            l.v93 = l.v3;
            l.v94 = (0_i64 as i128);
            l.v95 = (l.v92 as i128);
            l.v88 = (l.v82 as i64);
            l.v102 = ((l.v78 as i64) as i128);
            l.v96 = 0_i64;
            l.v89 = l.v7;
            return Some(if (0_i64 == (l.n as i64)) { 158 } else { 162 });
        }
        158 => {
            l.v89 = l.data2;
            return Some(if (0_i64 == 0_i64) { 159 } else { 161 });
        }
        159 => {
            l.v91 = 0_i64;
            l.v3 = l.v91;
            l.v4 = l.v91;
            l.v49 = ((l.v102 as i64) as i128);
            l.v6 = l.data2;
            l.v5 = 0_i64;
            l.v53 = l.v88;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part4(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v90 = l.v89;
            l.v97 = (l.v88.wrapping_add(4294967295_i64));
            l.v98 = (0_i64 as u64);
            l.v99 = 0_i64;
            l.v100 = (0_i64 as i128);
            l.v3 = l.v93;
            l.v101 = (0_i64 as i128);
            l.v83 = ((l.v100 as i64) as i128);
            l.v84 = ((l.v101 as i64) as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = l.v90;
            l.v87 = l.v99;
            return Some(163);
        }
        163 => {
            return Some(if ((l.v98 as i64) != 0_i64) { 164 } else { 170 });
        }
        164 => {
            l.v88 = l.v99;
            l.v102 = ((l.v101 as i64) as i128);
            l.v96 = 0_i64;
            l.v89 = l.v90;
            return Some(if (0_i64 == (l.n as i64)) { 165 } else { 169 });
        }
        165 => {
            l.v89 = l.data2;
            return Some(if (0_i64 == 0_i64) { 166 } else { 168 });
        }
        166 => {
            l.v91 = 0_i64;
            l.v3 = l.v91;
            l.v4 = l.v91;
            l.v49 = ((l.v102 as i64) as i128);
            l.v6 = l.data2;
            l.v5 = 0_i64;
            l.v53 = l.v88;
            return Some(40);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v90 = l.v89;
            l.v97 = (l.v88.wrapping_add(4294967295_i64));
            l.v98 = (0_i64 as u64);
            l.v99 = 0_i64;
            l.v100 = (0_i64 as i128);
            l.v3 = l.v93;
            l.v101 = (0_i64 as i128);
            l.v83 = ((l.v100 as i64) as i128);
            l.v84 = ((l.v101 as i64) as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = l.v90;
            l.v87 = l.v99;
            return Some(163);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v103 = l.v86;
            l.v104 = ((l.v84 as i64) as i128);
            return Some(172);
        }
        172 => {
            return Some(if (0_i64 == 0_i64) { 173 } else { 189 });
        }
        173 => {
            l.v105 = (l.v3.wrapping_add(16_i64));
            l.v3 = l.v105;
            l.v106 = l.v103;
            l.v78 = ((l.v104 as i64) as i128);
            l.v79 = ((l.v83 as i64) as i128);
            l.v80 = 0_i64;
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i32);
            l.v83 = ((l.v79 as i64) as i128);
            l.v84 = ((l.v78 as i64) as i128);
            l.v85 = ((l.v81 as i64) as i128);
            l.v86 = l.v106;
            l.v87 = 0_i64;
            return Some(if ((l.v82 as i64) != 0_i64) { 174 } else { 188 });
        }
        174 => {
            l.v92 = 0_i64;
            l.v93 = l.v3;
            l.v94 = (0_i64 as i128);
            l.v95 = (l.v92 as i128);
            l.v88 = (l.v82 as i64);
            l.v102 = ((l.v78 as i64) as i128);
            l.v96 = 0_i64;
            l.v89 = l.v106;
            return Some(if (0_i64 == (l.n as i64)) { 175 } else { 179 });
        }
        175 => {
            l.v89 = l.data2;
            return Some(if (0_i64 == 0_i64) { 176 } else { 178 });
        }
        176 => {
            l.v91 = 0_i64;
            l.v3 = l.v91;
            l.v4 = l.v91;
            l.v49 = ((l.v102 as i64) as i128);
            l.v6 = l.data2;
            l.v5 = 0_i64;
            l.v53 = l.v88;
            return Some(40);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v90 = l.v89;
            l.v97 = (l.v88.wrapping_add(4294967295_i64));
            l.v98 = (0_i64 as u64);
            l.v99 = 0_i64;
            l.v100 = (0_i64 as i128);
            l.v3 = l.v93;
            l.v101 = (0_i64 as i128);
            l.v83 = ((l.v100 as i64) as i128);
            l.v84 = ((l.v101 as i64) as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = l.v90;
            l.v87 = l.v99;
            return Some(180);
        }
        180 => {
            return Some(if ((l.v98 as i64) != 0_i64) { 181 } else { 187 });
        }
        181 => {
            l.v88 = l.v99;
            l.v102 = ((l.v101 as i64) as i128);
            l.v96 = 0_i64;
            l.v89 = l.v90;
            return Some(if (0_i64 == (l.n as i64)) { 182 } else { 186 });
        }
        182 => {
            l.v89 = l.data2;
            return Some(if (0_i64 == 0_i64) { 183 } else { 185 });
        }
        183 => {
            l.v91 = 0_i64;
            l.v3 = l.v91;
            l.v4 = l.v91;
            l.v49 = ((l.v102 as i64) as i128);
            l.v6 = l.data2;
            l.v5 = 0_i64;
            l.v53 = l.v88;
            return Some(40);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v90 = l.v89;
            l.v97 = (l.v88.wrapping_add(4294967295_i64));
            l.v98 = (0_i64 as u64);
            l.v99 = 0_i64;
            l.v100 = (0_i64 as i128);
            l.v3 = l.v93;
            l.v101 = (0_i64 as i128);
            l.v83 = ((l.v100 as i64) as i128);
            l.v84 = ((l.v101 as i64) as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = l.v90;
            l.v87 = l.v99;
            return Some(180);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v103 = l.v86;
            l.v104 = ((l.v84 as i64) as i128);
            return Some(172);
        }
        189 => {
            l.v3 = l.data2;
            l.v4 = l.data2;
            l.v49 = ((l.v104 as i64) as i128);
            l.v6 = l.v103;
            l.v5 = (l.n as i64);
            l.v53 = l.v87;
            return Some(40);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v3 = 0_i64;
            l.v55 = 0_i64;
            return Some(193);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v107 = 0_i64;
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v111 = 0_i64;
            l.v112 = 0_i64;
            l.v113 = (0_i64 as i128);
            l.v114 = (0_i64 as i128);
            l.v115 = (0_i64 as i32);
            l.v116 = ((l.v109 as i64) as i128);
            l.v117 = ((l.v110 as i64) as i128);
            l.v118 = ((l.v113 as i64) as i128);
            l.v119 = l.n2;
            return Some(if ((l.v115 as i64) != 0_i64) { 194 } else { 272 });
        }
        194 => {
            l.v140 = 0_i64;
            l.v141 = (0_i64 as i128);
            l.v122 = (l.v115 as i64);
            l.v142 = ((l.v110 as i64) as i128);
            l.v123 = 0_i64;
            l.v120 = l.n2;
            return Some(if (0_i64 == (l.n as i64)) { 195 } else { 231 });
        }
        195 => {
            l.v120 = l.n2;
            return Some(if (0_i64 == 0_i64) { 196 } else { 230 });
        }
        196 => {
            l.v128 = 0_i64;
            l.v129 = (l.a3.wrapping_add(48_i64));
            l.v130 = (l.a3.wrapping_add(64_i64));
            return Some(if (0_i64 > l.v128) { 197 } else { 227 });
        }
        197 => {
            l.v131 = (l.a3.wrapping_add(56_i64));
            l.v132 = 0_i64;
            l.v3 = l.v132;
            l.v133 = 0_i64;
            return Some(if (0_i64 != l.n2) { 198 } else { 200 });
        }
        198 => {
            return Some(356);
        }
        199 => {
            return Some(226);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part5(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.data3 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 201 } else { 223 });
        }
        201 => {
            l.v134 = 0_i64;
            return Some(if (l.v134 == 0_i64) { 202 } else { 204 });
        }
        202 => {
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
        }
        203 => {
            return Some(222);
        }
        204 => {
            l.v135 = (0_i64 as u32);
            l.v136 = ((l.v135 as i64) as u64);
            l.v137 = (0_i64 as u64);
            l.v70 = ((l.v135 as i64) as i32);
            l.v71 = (l.v137 as i64);
            return Some(if ((l.v137 as i64) > (l.v136 as i64)) { 205 } else { 219 });
        }
        205 => {
            l.v138 = 0_i64;
            l.v3 = l.v138;
            l.v139 = 0_i64;
            l.result = l.v128;
            return Some(if (0_i64 != 3_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(152);
        }
        207 => {
            return Some(218);
        }
        208 => {
            l.result = l.v128;
            return Some(if (0_i64 != 1_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(152);
        }
        210 => {
            return Some(217);
        }
        211 => {
            l.result = l.v128;
            return Some(if (0_i64 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(152);
        }
        213 => {
            return Some(216);
        }
        214 => {
            // __asm_ucomisd(v114, *(int64_t *)(v139 + 96));
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(221);
        }
        219 => {
            return Some(82);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(225);
        }
        223 => {
            l.v3 = l.data4;
            l.v63 = ((l.v142 as i64) as i128);
            l.v64 = l.v129;
            l.v65 = l.n2;
            l.v66 = l.v128;
            return Some(75);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(229);
        }
        227 => {
            return Some(356);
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
            l.v121 = l.v120;
            l.v124 = (l.v122.wrapping_add(4294967295_i64));
            l.v125 = (0_i64 as u64);
            l.v126 = (0_i64 as i128);
            l.v127 = (0_i64 as i128);
            l.v122 = 0_i64;
            l.v116 = ((l.v126 as i64) as i128);
            l.v117 = ((l.v127 as i64) as i128);
            l.v118 = (0_i64 as i128);
            l.v119 = l.v121;
            return Some(232);
        }
        232 => {
            return Some(if ((l.v125 as i64) != 0_i64) { 233 } else { 271 });
        }
        233 => {
            l.v142 = ((l.v127 as i64) as i128);
            l.v123 = 0_i64;
            l.v120 = l.v121;
            return Some(if (0_i64 == (l.n as i64)) { 234 } else { 270 });
        }
        234 => {
            l.v120 = l.n2;
            return Some(if (0_i64 == 0_i64) { 235 } else { 269 });
        }
        235 => {
            l.v128 = 0_i64;
            l.v129 = (l.a3.wrapping_add(48_i64));
            l.v130 = (l.a3.wrapping_add(64_i64));
            return Some(if (0_i64 > l.v128) { 236 } else { 266 });
        }
        236 => {
            l.v131 = (l.a3.wrapping_add(56_i64));
            l.v132 = 0_i64;
            l.v3 = l.v132;
            l.v133 = 0_i64;
            return Some(if (0_i64 != l.n2) { 237 } else { 239 });
        }
        237 => {
            return Some(356);
        }
        238 => {
            return Some(265);
        }
        239 => {
            l.data3 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 240 } else { 262 });
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part6(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            l.v134 = 0_i64;
            return Some(if (l.v134 == 0_i64) { 241 } else { 243 });
        }
        241 => {
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
        }
        242 => {
            return Some(261);
        }
        243 => {
            l.v135 = (0_i64 as u32);
            l.v136 = ((l.v135 as i64) as u64);
            l.v137 = (0_i64 as u64);
            l.v70 = ((l.v135 as i64) as i32);
            l.v71 = (l.v137 as i64);
            return Some(if ((l.v137 as i64) > (l.v136 as i64)) { 244 } else { 258 });
        }
        244 => {
            l.v138 = 0_i64;
            l.v3 = l.v138;
            l.v139 = 0_i64;
            l.result = l.v128;
            return Some(if (0_i64 != 3_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(152);
        }
        246 => {
            return Some(257);
        }
        247 => {
            l.result = l.v128;
            return Some(if (0_i64 != 1_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(152);
        }
        249 => {
            return Some(256);
        }
        250 => {
            l.result = l.v128;
            return Some(if (0_i64 == 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(152);
        }
        252 => {
            return Some(255);
        }
        253 => {
            // __asm_ucomisd(v114, *(int64_t *)(v139 + 96));
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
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
            return Some(260);
        }
        258 => {
            return Some(82);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(264);
        }
        262 => {
            l.v3 = l.data4;
            l.v63 = ((l.v142 as i64) as i128);
            l.v64 = l.v129;
            l.v65 = l.n2;
            l.v66 = l.v128;
            return Some(75);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(268);
        }
        266 => {
            return Some(356);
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
            l.v121 = l.v120;
            l.v124 = (l.v122.wrapping_add(4294967295_i64));
            l.v125 = (0_i64 as u64);
            l.v126 = (0_i64 as i128);
            l.v127 = (0_i64 as i128);
            l.v122 = 0_i64;
            l.v116 = ((l.v126 as i64) as i128);
            l.v117 = ((l.v127 as i64) as i128);
            l.v118 = (0_i64 as i128);
            l.v119 = l.v121;
            return Some(232);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v143 = (0_i64 as i128);
            l.v3 = l.data4;
            l.v51 = ((l.v117 as i64) as i128);
            l.v52 = l.v119;
            l.v54 = 0_i64;
            return Some(273);
        }
        273 => {
            return Some(if (0_i64 == 0_i64) { 274 } else { 354 });
        }
        274 => {
            l.v144 = (l.v111.wrapping_add(16_i64));
            l.v111 = l.v144;
            l.v145 = l.v119;
            l.v146 = ((l.v117 as i64) as i128);
            l.v147 = ((l.v116 as i64) as i128);
            l.v112 = 0_i64;
            l.v113 = (0_i64 as i128);
            l.v114 = (0_i64 as i128);
            l.v115 = (0_i64 as i32);
            l.v116 = ((l.v147 as i64) as i128);
            l.v117 = ((l.v146 as i64) as i128);
            l.v118 = ((l.v113 as i64) as i128);
            l.v119 = l.v145;
            return Some(if ((l.v115 as i64) != 0_i64) { 275 } else { 353 });
        }
        275 => {
            l.v140 = 0_i64;
            l.v141 = (0_i64 as i128);
            l.v122 = (l.v115 as i64);
            l.v142 = ((l.v146 as i64) as i128);
            l.v123 = 0_i64;
            l.v120 = l.v145;
            return Some(if (0_i64 == (l.n as i64)) { 276 } else { 312 });
        }
        276 => {
            l.v120 = l.n2;
            return Some(if (0_i64 == 0_i64) { 277 } else { 311 });
        }
        277 => {
            l.v128 = 0_i64;
            l.v129 = (l.a3.wrapping_add(48_i64));
            l.v130 = (l.a3.wrapping_add(64_i64));
            return Some(if (0_i64 > l.v128) { 278 } else { 308 });
        }
        278 => {
            l.v131 = (l.a3.wrapping_add(56_i64));
            l.v132 = 0_i64;
            l.v3 = l.v132;
            l.v133 = 0_i64;
            return Some(if (0_i64 != l.n2) { 279 } else { 281 });
        }
        279 => {
            return Some(356);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part7(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(307);
        }
        281 => {
            l.data3 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 282 } else { 304 });
        }
        282 => {
            l.v134 = 0_i64;
            return Some(if (l.v134 == 0_i64) { 283 } else { 285 });
        }
        283 => {
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
        }
        284 => {
            return Some(303);
        }
        285 => {
            l.v135 = (0_i64 as u32);
            l.v136 = ((l.v135 as i64) as u64);
            l.v137 = (0_i64 as u64);
            l.v70 = ((l.v135 as i64) as i32);
            l.v71 = (l.v137 as i64);
            return Some(if ((l.v137 as i64) > (l.v136 as i64)) { 286 } else { 300 });
        }
        286 => {
            l.v138 = 0_i64;
            l.v3 = l.v138;
            l.v139 = 0_i64;
            l.result = l.v128;
            return Some(if (0_i64 != 3_i64) { 287 } else { 289 });
        }
        287 => {
            return Some(152);
        }
        288 => {
            return Some(299);
        }
        289 => {
            l.result = l.v128;
            return Some(if (0_i64 != 1_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(152);
        }
        291 => {
            return Some(298);
        }
        292 => {
            l.result = l.v128;
            return Some(if (0_i64 == 0_i64) { 293 } else { 295 });
        }
        293 => {
            return Some(152);
        }
        294 => {
            return Some(297);
        }
        295 => {
            // __asm_ucomisd(v114, *(int64_t *)(v139 + 96));
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(302);
        }
        300 => {
            return Some(82);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(306);
        }
        304 => {
            l.v3 = l.data4;
            l.v63 = ((l.v142 as i64) as i128);
            l.v64 = l.v129;
            l.v65 = l.n2;
            l.v66 = l.v128;
            return Some(75);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(310);
        }
        308 => {
            return Some(356);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v121 = l.v120;
            l.v124 = (l.v122.wrapping_add(4294967295_i64));
            l.v125 = (0_i64 as u64);
            l.v126 = (0_i64 as i128);
            l.v127 = (0_i64 as i128);
            l.v122 = 0_i64;
            l.v116 = ((l.v126 as i64) as i128);
            l.v117 = ((l.v127 as i64) as i128);
            l.v118 = (0_i64 as i128);
            l.v119 = l.v121;
            return Some(313);
        }
        313 => {
            return Some(if ((l.v125 as i64) != 0_i64) { 314 } else { 352 });
        }
        314 => {
            l.v142 = ((l.v127 as i64) as i128);
            l.v123 = 0_i64;
            l.v120 = l.v121;
            return Some(if (0_i64 == (l.n as i64)) { 315 } else { 351 });
        }
        315 => {
            l.v120 = l.n2;
            return Some(if (0_i64 == 0_i64) { 316 } else { 350 });
        }
        316 => {
            l.v128 = 0_i64;
            l.v129 = (l.a3.wrapping_add(48_i64));
            l.v130 = (l.a3.wrapping_add(64_i64));
            return Some(if (0_i64 > l.v128) { 317 } else { 347 });
        }
        317 => {
            l.v131 = (l.a3.wrapping_add(56_i64));
            l.v132 = 0_i64;
            l.v3 = l.v132;
            l.v133 = 0_i64;
            return Some(if (0_i64 != l.n2) { 318 } else { 320 });
        }
        318 => {
            return Some(356);
        }
        319 => {
            return Some(346);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0xadea90 | source=crates/kr-ui/src/image.rs:1035 | blocks=320..358
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_adea90_part8(l: &mut LocalsADEA90, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            l.data3 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 321 } else { 343 });
        }
        321 => {
            l.v134 = 0_i64;
            return Some(if (l.v134 == 0_i64) { 322 } else { 324 });
        }
        322 => {
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
        }
        323 => {
            return Some(342);
        }
        324 => {
            l.v135 = (0_i64 as u32);
            l.v136 = ((l.v135 as i64) as u64);
            l.v137 = (0_i64 as u64);
            l.v70 = ((l.v135 as i64) as i32);
            l.v71 = (l.v137 as i64);
            return Some(if ((l.v137 as i64) > (l.v136 as i64)) { 325 } else { 339 });
        }
        325 => {
            l.v138 = 0_i64;
            l.v3 = l.v138;
            l.v139 = 0_i64;
            l.result = l.v128;
            return Some(if (0_i64 != 3_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(152);
        }
        327 => {
            return Some(338);
        }
        328 => {
            l.result = l.v128;
            return Some(if (0_i64 != 1_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(152);
        }
        330 => {
            return Some(337);
        }
        331 => {
            l.result = l.v128;
            return Some(if (0_i64 == 0_i64) { 332 } else { 334 });
        }
        332 => {
            return Some(152);
        }
        333 => {
            return Some(336);
        }
        334 => {
            // __asm_ucomisd(v114, *(int64_t *)(v139 + 96));
            // function_115c290(v129, data4, n2);
            l.result = l.v128;
            return Some(152);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(341);
        }
        339 => {
            return Some(82);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(345);
        }
        343 => {
            l.v3 = l.data4;
            l.v63 = ((l.v142 as i64) as i128);
            l.v64 = l.v129;
            l.v65 = l.n2;
            l.v66 = l.v128;
            return Some(75);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(349);
        }
        347 => {
            return Some(356);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(351);
        }
        351 => {
            l.v121 = l.v120;
            l.v124 = (l.v122.wrapping_add(4294967295_i64));
            l.v125 = (0_i64 as u64);
            l.v126 = (0_i64 as i128);
            l.v127 = (0_i64 as i128);
            l.v122 = 0_i64;
            l.v116 = ((l.v126 as i64) as i128);
            l.v117 = ((l.v127 as i64) as i128);
            l.v118 = (0_i64 as i128);
            l.v119 = l.v121;
            return Some(313);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v143 = (0_i64 as i128);
            l.v3 = l.data4;
            l.v51 = ((l.v117 as i64) as i128);
            l.v52 = l.v119;
            l.v54 = 0_i64;
            return Some(273);
        }
        354 => {
            return Some(73);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v3 = l.data4;
            l.v63 = ((l.v142 as i64) as i128);
            l.v64 = l.v129;
            l.v65 = l.n2;
            l.v66 = l.v128;
            return Some(75);
        }
        357 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xadea90 | size=2322B | source=crates/kr-ui/src/image.rs:1035
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_adea90(a1: i64, a2: i64, a3: i64, data2: i64, n: u64) -> i64 {
    let mut l = LocalsADEA90 {
        a1,
        a2,
        a3,
        data: 0_i64,
        data2,
        data3: 0_i64,
        data4: 0_i64,
        mem: Vec::new(),
        n,
        n2: 0_i64,
        result: 0_i64,
        size: 0_i32,
        v1: 0_i128,
        v10: 0_u64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i128,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i32,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_u64,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u32,
        v136: 0_u64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i128,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i64,
        v149: 0_i128,
        v15: 0_i128,
        v150: 0_i64,
        v151: 0_i8,
        v152: 0_i64,
        v153: 0_i8,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i128,
        v160: 0_i64,
        v161: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i128,
        v23: 0_i128,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
        v3: 0_i64,
        v30: 0_i128,
        v31: 0_i64,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i32,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i32,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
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
        v62: 0_u64,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i32,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_u64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v80: 0_i64,
        v81: 0_i128,
        v82: 0_i32,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_adea90_part0(&mut l, _pc),
            1 => sub_adea90_part1(&mut l, _pc),
            2 => sub_adea90_part2(&mut l, _pc),
            3 => sub_adea90_part3(&mut l, _pc),
            4 => sub_adea90_part4(&mut l, _pc),
            5 => sub_adea90_part5(&mut l, _pc),
            6 => sub_adea90_part6(&mut l, _pc),
            7 => sub_adea90_part7(&mut l, _pc),
            8 => sub_adea90_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=355 | chunks=9
#[allow(dead_code)]
struct Locals1163080 {
    a1: i64,
    a2: i64,
    a3: i64,
    a5: i64,
    data: i64,
    mem: Vec<u8>,
    mem2: i64,
    result: i64,
    result2: i64,
    size: i32,
    size2: i32,
    v1: i128,
    v10: i32,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i32,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: bool,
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
    v129: i64,
    v13: i128,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: bool,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i32,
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
    v172: u64,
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
    v186: i32,
    v187: i32,
    v188: i64,
    v189: i64,
    v19: i8,
    v190: i64,
    v191: i64,
    v192: bool,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i32,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i32,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i32,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i32,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i32,
    v226: i32,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v232: i64,
    v233: i128,
    v234: i128,
    v235: i128,
    v236: i128,
    v237: i128,
    v238: i64,
    v239: i64,
    v24: i128,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i128,
    v245: i64,
    v246: i64,
    v247: i32,
    v248: i128,
    v249: i128,
    v25: i128,
    v250: i32,
    v251: i128,
    v252: i128,
    v253: i64,
    v254: i64,
    v255: i128,
    v256: i128,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i32,
    v260: i128,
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
    v274: i32,
    v275: i64,
    v276: i64,
    v277: i64,
    v279: i64,
    v28: i128,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i128,
    v29: i32,
    v290: i64,
    v291: i32,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i128,
    v296: i128,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i16,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i128,
    v309: u64,
    v31: u16,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: i64,
    v314: i64,
    v315: i32,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: bool,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i8,
    v328: i128,
    v329: i64,
    v33: i32,
    v330: i64,
    v331: i128,
    v332: i128,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i128,
    v337: i128,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i32,
    v349: i64,
    v35: u64,
    v350: i64,
    v351: i128,
    v352: i64,
    v353: u64,
    v354: u64,
    v355: bool,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: u64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i32,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i8,
    v372: i64,
    v373: u32,
    v374: u32,
    v375: u32,
    v376: i64,
    v377: i128,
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
    v387: u64,
    v388: i64,
    v389: i64,
    v39: i64,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: u64,
    v43: i64,
    v44: i64,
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
    v7: i128,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i32,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i128,
    v80: i64,
    v81: i64,
    v83: i64,
    v84: bool,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i128,
    v91: i64,
    v92: i32,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part0(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = 0_i64;
            l.v4 = (0_i64 as u64);
            l.v5 = 0_i64;
            l.v6 = 0_i64;
            l.v7 = (0_i64 as i128);
            l.v8 = (0_i64 as i128);
            l.v9 = (0_i64 as i128);
            l.v10 = (l.a2 as i32);
            l.v11 = 0_i64;
            l.v12 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v14 = (0_i64 as i32);
            l.v15 = 0_i64;
            l.v17 = l.v16;
            return Some(if ((l.v14 as i64) != 0_i64) { 1 } else { 19 });
        }
        1 => {
            l.v18 = (l.v14 as i64);
            l.v20 = 0_i64;
            l.v21 = 0_i64;
            return Some(if (0_i64 == (l.v10 as i64)) { 2 } else { 8 });
        }
        2 => {
            l.v22 = 0_i64;
            l.v23 = (l.v22.wrapping_add(l.v5));
            l.v24 = (0_i64 as i128);
            l.v25 = (0_i64 as i128);
            l.v26 = (0_i64 as i32);
            l.v27 = (l.v20.wrapping_add(l.v5));
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i32);
            l.v30 = ((l.v26 as i64) as i16);
            l.v31 = (0_i64 as u16);
            l.v32 = 0_i64;
            l.v33 = (0_i64 as i32);
            l.v19 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 3 } else { 5 });
        }
        3 => {
            l.v37 = (l.a1.wrapping_add(256_i64));
            // *v37 = *v37 + 1;
            l.v19 = (-1_i64 as i8);
            return Some(293);
        }
        4 => {
            return Some(7);
        }
        5 => {
            return Some(293);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v34 = (l.v18.wrapping_add(4294967295_i64));
            l.v35 = (0_i64 as u64);
            l.v36 = 0_i64;
            l.v15 = l.v36;
            l.v17 = l.v21;
            return Some(9);
        }
        9 => {
            return Some(if ((l.v35 as i64) != 0_i64) { 10 } else { 18 });
        }
        10 => {
            l.v18 = l.v36;
            l.v20 = 0_i64;
            l.v21 = 0_i64;
            return Some(if (0_i64 == (l.v10 as i64)) { 11 } else { 17 });
        }
        11 => {
            l.v22 = 0_i64;
            l.v23 = (l.v22.wrapping_add(l.v5));
            l.v24 = (0_i64 as i128);
            l.v25 = (0_i64 as i128);
            l.v26 = (0_i64 as i32);
            l.v27 = (l.v20.wrapping_add(l.v5));
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i32);
            l.v30 = ((l.v26 as i64) as i16);
            l.v31 = (0_i64 as u16);
            l.v32 = 0_i64;
            l.v33 = (0_i64 as i32);
            l.v19 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 12 } else { 14 });
        }
        12 => {
            l.v37 = (l.a1.wrapping_add(256_i64));
            // *v37 = *v37 + 1;
            l.v19 = (-1_i64 as i8);
            return Some(293);
        }
        13 => {
            return Some(16);
        }
        14 => {
            return Some(293);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v34 = (l.v18.wrapping_add(4294967295_i64));
            l.v35 = (0_i64 as u64);
            l.v36 = 0_i64;
            l.v15 = l.v36;
            l.v17 = l.v21;
            return Some(9);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v38 = l.v17;
            return Some(20);
        }
        20 => {
            return Some(if (0_i64 == 0_i64) { 21 } else { 41 });
        }
        21 => {
            // v11 += 16;
            l.v12 = 0_i64;
            l.v13 = (0_i64 as i128);
            l.v14 = (0_i64 as i32);
            l.v15 = 0_i64;
            l.v17 = l.v38;
            return Some(if ((l.v14 as i64) != 0_i64) { 22 } else { 40 });
        }
        22 => {
            l.v18 = (l.v14 as i64);
            l.v20 = 0_i64;
            l.v21 = 0_i64;
            return Some(if (0_i64 == (l.v10 as i64)) { 23 } else { 29 });
        }
        23 => {
            l.v22 = 0_i64;
            l.v23 = (l.v22.wrapping_add(l.v5));
            l.v24 = (0_i64 as i128);
            l.v25 = (0_i64 as i128);
            l.v26 = (0_i64 as i32);
            l.v27 = (l.v20.wrapping_add(l.v5));
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i32);
            l.v30 = ((l.v26 as i64) as i16);
            l.v31 = (0_i64 as u16);
            l.v32 = 0_i64;
            l.v33 = (0_i64 as i32);
            l.v19 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 24 } else { 26 });
        }
        24 => {
            l.v37 = (l.a1.wrapping_add(256_i64));
            // *v37 = *v37 + 1;
            l.v19 = (-1_i64 as i8);
            return Some(293);
        }
        25 => {
            return Some(28);
        }
        26 => {
            return Some(293);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v34 = (l.v18.wrapping_add(4294967295_i64));
            l.v35 = (0_i64 as u64);
            l.v36 = 0_i64;
            l.v15 = l.v36;
            l.v17 = l.v21;
            return Some(30);
        }
        30 => {
            return Some(if ((l.v35 as i64) != 0_i64) { 31 } else { 39 });
        }
        31 => {
            l.v18 = l.v36;
            l.v20 = 0_i64;
            l.v21 = 0_i64;
            return Some(if (0_i64 == (l.v10 as i64)) { 32 } else { 38 });
        }
        32 => {
            l.v22 = 0_i64;
            l.v23 = (l.v22.wrapping_add(l.v5));
            l.v24 = (0_i64 as i128);
            l.v25 = (0_i64 as i128);
            l.v26 = (0_i64 as i32);
            l.v27 = (l.v20.wrapping_add(l.v5));
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i32);
            l.v30 = ((l.v26 as i64) as i16);
            l.v31 = (0_i64 as u16);
            l.v32 = 0_i64;
            l.v33 = (0_i64 as i32);
            l.v19 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 33 } else { 35 });
        }
        33 => {
            l.v37 = (l.a1.wrapping_add(256_i64));
            // *v37 = *v37 + 1;
            l.v19 = (-1_i64 as i8);
            return Some(293);
        }
        34 => {
            return Some(37);
        }
        35 => {
            return Some(293);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v34 = (l.v18.wrapping_add(4294967295_i64));
            l.v35 = (0_i64 as u64);
            l.v36 = 0_i64;
            l.v15 = l.v36;
            l.v17 = l.v21;
            return Some(30);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part1(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v38 = l.v17;
            return Some(20);
        }
        41 => {
            l.v39 = 0_i64;
            l.v40 = 0_i64;
            l.v41 = l.v39;
            l.v42 = (l.v40 as u64);
            l.v22 = l.v12;
            l.v32 = l.v15;
            l.v21 = l.v38;
            // char (**v82)[26];
            return Some(if (l.v40 > l.v3) { 42 } else { 76 });
        }
        42 => {
            l.v85 = 0_i64;
            l.v86 = 0_i64;
            // *(char *)(v86 + 160) = 3;
            l.v87 = (l.a1.wrapping_add(120_i64));
            l.v88 = 0_i64;
            l.v89 = (l.a1.wrapping_add(104_i64));
            l.v90 = ((l.v8 as i64) as i128);
            return Some(if (l.v88 == 0_i64) { 43 } else { 44 });
        }
        43 => {
            // __asm_movq(v83, v8);
            // function_1dec10(v89, v40, a3, v12);
            l.v90 = (0_i64 as i128);
            return Some(44);
        }
        44 => {
            // *(int32_t *)(*(int64_t *)(a1 + 112) + 4 * v88) = v10;
            // *v87 = v88 + 1;
            return Some(if (0_i64 == 0_i64) { 45 } else { 54 });
        }
        45 => {
            return Some(if (0_i64 < 2_i64) { 46 } else { 48 });
        }
        46 => {
            l._ret = 0_i64;
            return None;
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v78 = 0_i64;
            // function_10c3cb0((int64_t *)&v82, &v78);
            l.v74 = (0_i64 as i32);
            l.v78 = 0_i64;
            l.result = 0_i64;
            return Some(if (0_i64 == 0_i64) { 49 } else { 51 });
        }
        49 => {
            l._ret = l.result;
            return None;
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            // free((int64_t *)v91);
            l._ret = 0_i64;
            return None;
        }
        53 => {
            return Some(54);
        }
        54 => {
            // __asm_movq(v83, v90);
            l.v75 = l.v85;
            l.v79 = l.v39;
            l.v64 = l.v12;
            l.v69 = l.a3;
            l.v61 = l.v3;
            l.v71 = l.v40;
            l.v66 = 0_i64;
            l.v55 = l.v15;
            l.v58 = l.v38;
            l.v43 = 0_i64;
            l.v46 = l.v86;
            l.v49 = l.a1;
            l.v52 = l.v3;
            return Some(if (l.v39 != 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(98);
        }
        56 => {
            return Some(75);
        }
        57 => {
            l.v75 = l.v85;
            l.v79 = l.v39;
            l.v64 = l.v12;
            l.v69 = l.a3;
            l.v61 = l.v3;
            l.v71 = l.v40;
            l.v66 = 0_i64;
            l.v55 = l.v15;
            l.v58 = l.v38;
            l.v43 = 1_i64;
            l.v46 = l.v86;
            l.v49 = l.a1;
            l.v52 = l.v3;
            return Some(if (l.a5 < 5_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(98);
        }
        59 => {
            return Some(74);
        }
        60 => {
            l.v92 = (0_i64 as i32);
            l.v75 = l.v85;
            l.v79 = l.v39;
            l.v64 = l.v12;
            l.v69 = 5_i64;
            l.v61 = l.v3;
            l.v71 = l.data;
            l.v66 = 0_i64;
            l.v55 = l.v15;
            l.v58 = l.v38;
            l.v43 = 1_i64;
            l.v46 = l.v86;
            l.v49 = l.a1;
            l.v52 = l.v3;
            return Some(if ((l.v92 as i64) == 0_i64) { 61 } else { 71 });
        }
        61 => {
            l.v76 = l.v85;
            l.v80 = l.v39;
            l.v84 = (0_i64 != 0_i64);
            l.v65 = l.v12;
            l.v70 = 5_i64;
            l.v62 = l.v3;
            l.v72 = l.data;
            l.v67 = 0_i64;
            l.v56 = l.data;
            l.v59 = l.v38;
            l.v44 = 1_i64;
            l.v47 = l.v86;
            l.v50 = l.a1;
            l.v53 = l.v3;
            return Some(if (l.a5 < 9_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(213);
        }
        63 => {
            return Some(70);
        }
        64 => {
            l.v75 = l.v85;
            l.v79 = l.v39;
            l.v64 = l.v12;
            l.v69 = 5_i64;
            l.v61 = l.v3;
            l.v71 = l.data;
            l.v66 = 0_i64;
            l.v55 = l.data;
            l.v58 = l.v38;
            l.v43 = 1_i64;
            l.v46 = l.v86;
            l.v49 = l.a1;
            l.v52 = l.v3;
            l.v77 = l.v85;
            l.v81 = l.v39;
            l.v63 = l.v3;
            l.v73 = l.data;
            l.v68 = 0_i64;
            l.v57 = l.data;
            l.v60 = l.v38;
            l.v45 = 1_i64;
            l.v48 = l.v86;
            l.v51 = l.a1;
            l.v54 = l.v3;
            return Some(if (0_i64 < -64_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(98);
        }
        66 => {
            return Some(69);
        }
        67 => {
            return Some(221);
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
            return Some(98);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(78);
        }
        76 => {
            return Some(96);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            // memcpy: memcpy((int64_t *)(v93 + v95), (int64_t *)(v96 + v94), (int32_t)v97);
            l.v98 = 0_i64;
            l.v99 = l.v93;
            return Some(81);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part2(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v100 = (l.v95.wrapping_add((l.v97 as i64)));
            return Some(if (l.v104 > (l.v98.wrapping_sub(l.v100))) { 82 } else { 84 });
        }
        82 => {
            // function_1dc630((int64_t *)&v82, v100, v104, 1, 1, v103);
            // memcpy: memcpy((int64_t *)(v100 + v101), v105, v106);
            l.v102 = l.v101;
            return Some(91);
        }
        83 => {
            return Some(90);
        }
        84 => {
            l.v102 = l.v99;
            return Some(if (l.v104 != 0_i64) { 85 } else { 87 });
        }
        85 => {
            // memcpy: memcpy((int64_t *)(v100 + v101), v105, v106);
            l.v102 = l.v101;
            return Some(91);
        }
        86 => {
            return Some(89);
        }
        87 => {
            return Some(91);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v107 = (l.v100.wrapping_add(l.v104));
            // function_5f7e90((int64_t *)&v74, &v78);
            l.v108 = l.v102;
            l.v109 = l.v107;
            l.v110 = l.v107;
            l.v111 = l.v102;
            return Some(if ((l.v74 as i64) != 1_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(148);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(136);
        }
        95 => {
            return Some(96);
        }
        96 => {
            panic!("index out of bounds");
            l.v113 = l.v41;
            l.v114 = (0_i64 != 0_i64);
            l.v115 = l.v22;
            l.v116 = l.v3;
            l.v117 = (l.v42 as i64);
            l.v118 = l.v32;
            l.v119 = l.v21;
            l.v120 = l.a1;
            l.v121 = l.v3;
            return Some(124);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v362 = l.v52;
            l.v363 = l.v49;
            l.v242 = l.v58;
            l.v241 = l.v55;
            l.v364 = l.v71;
            l.v365 = l.v61;
            l.v366 = l.v69;
            l.v214 = l.v64;
            l.v240 = l.v79;
            l.v367 = l.v203;
            l.v239 = l.v75;
            l.v368 = ((l.v202 as i64) as i32);
            l.v369 = l.v201;
            l.v370 = l.v200;
            l.v371 = (l.v43 as i8);
            // *(char *)(v46 + 108) = v371;
            l.v372 = (l.v46.wrapping_add(104_i64));
            l.v373 = (0_i64 as u32);
            l.v374 = (((l.v373 as i64).wrapping_add(1_i64)) as u32);
            // *v372 = v374;
            l.v375 = (0_i64 as u32);
            l.v376 = 0_i64;
            l.v377 = (0_i64 as i128);
            // function_1fa2620(v377);
            l.v244 = (0_i64 as i128);
            l.v378 = 0_i64;
            // *(int64_t *)(v46 + 96) = v378;
            l.v243 = 0_i64;
            l.v315 = (l.v243 as i32);
            l.v238 = 0_i64;
            l.v379 = (l.v374 as i64);
            l.v380 = l.v376;
            return Some(if ((l.v373 as i64) < (l.v315 as i64)) { 99 } else { 102 });
        }
        99 => {
            l.v381 = (l.v363.wrapping_add(144_i64));
            l.v382 = 0_i64;
            l.v383 = (l.v363.wrapping_add(128_i64));
            l.v384 = l.v376;
            return Some(if (l.v382 == 0_i64) { 100 } else { 101 });
        }
        100 => {
            // function_1dec10(v383, v364, v366, v214);
            l.v384 = l.v383;
            return Some(101);
        }
        101 => {
            l.v385 = 0_i64;
            // *(int32_t *)(v385 + 4 * v382) = (int32_t)v365;
            l.v386 = (l.v382.wrapping_add(1_i64));
            // *v381 = v386;
            l.v379 = l.v386;
            l.v380 = l.v384;
            return Some(102);
        }
        102 => {
            l.v245 = (l.v373 as i64);
            l.v387 = (0_i64 as u64);
            l.v123 = l.v238;
            l.v125 = l.v370;
            l.v127 = l.v369;
            l.v129 = l.v245;
            l.v131 = l.v367;
            l.v113 = l.v240;
            l.v114 = (0_i64 != 0_i64);
            l.v115 = l.v214;
            l.v137 = l.v379;
            l.v116 = l.v365;
            l.v117 = (l.v387 as i64);
            l.v118 = l.v241;
            l.v119 = l.v242;
            l.v142 = l.v243;
            l.v120 = l.v363;
            l.v121 = l.v362;
            return Some(if ((l.v387 as i64) > l.v362) { 103 } else { 121 });
        }
        103 => {
            l.v388 = 0_i64;
            l.v210 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 104 } else { 118 });
        }
        104 => {
            l.v389 = 0_i64;
            l.v183 = l.v370;
            l.v185 = l.v369;
            l.v187 = ((l.v368 as i64) as i32);
            l.v188 = l.v239;
            l.v190 = l.v367;
            l.v191 = l.v240;
            l.v192 = (0_i64 != 0_i64);
            l.v181 = l.v214;
            l.v180 = l.v389;
            l.v193 = l.v365;
            l.v179 = 0_i64;
            l.v178 = l.v380;
            l.v194 = l.v241;
            l.v195 = l.v242;
            l.v196 = l.v239;
            l.v197 = l.v243;
            l.v198 = l.v363;
            l.v199 = l.v362;
            return Some(if (l.v210 < 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(162);
        }
        106 => {
            return Some(117);
        }
        107 => {
            return Some(if (l.v210 == 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(219);
        }
        109 => {
            return Some(116);
        }
        110 => {
            l.size2 = (l.v210 as i32);
            l.mem2 = 0_i64;
            return Some(if (l.mem2 == 0_i64) { 111 } else { 113 });
        }
        111 => {
            panic!("allocation failed");
            l.v145 = l.v238;
            l.v146 = l.v370;
            l.v147 = l.v369;
            l.v148 = l.v245;
            l.v149 = l.v367;
            l.v150 = l.v240;
            l.v151 = l.v243;
            l.v152 = 0_i64;
            l.v153 = l.v389;
            l.v154 = l.v210;
            l.v104 = l.v365;
            l.v94 = l.v210;
            l.v103 = l.v242;
            l.v101 = l.v389;
            l.v155 = l.v362;
            return Some(132);
        }
        112 => {
            return Some(115);
        }
        113 => {
            // memcpy: memcpy(mem2, (int64_t *)v389, size2);
            return Some(219);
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
            return Some(120);
        }
        118 => {
            l.v209 = l.v370;
            l.v211 = l.v369;
            l.v212 = ((l.v368 as i64) as i32);
            l.v213 = l.v210;
            l.v215 = (l.v368 as i64);
            l.v216 = l.v369;
            return Some(164);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part3(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            return Some(124);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            panic!("index out of bounds");
            l.v122 = l.v123;
            l.v124 = l.v125;
            l.v126 = l.v127;
            l.v128 = l.v129;
            l.v130 = l.v131;
            l.v132 = l.v113;
            l.v133 = ((l.v114 as i64) != 0_i64);
            l.v134 = l.v115;
            l.v135 = 0_i64;
            l.v136 = l.v137;
            l.v138 = l.v116;
            l.v139 = l.v118;
            l.v140 = l.v119;
            l.v141 = l.v142;
            l.v143 = l.v120;
            l.v144 = l.v121;
            return Some(126);
        }
        125 => {
            return Some(126);
        }
        126 => {
            panic!("allocation failed");
            panic!("allocation failed");
            l.v145 = l.v122;
            l.v146 = l.v124;
            l.v147 = l.v126;
            l.v148 = l.v128;
            l.v149 = l.v130;
            l.v150 = l.v132;
            l.v151 = l.v141;
            l.v152 = 0_i64;
            l.v153 = l.v135;
            l.v154 = l.v136;
            l.v104 = l.v138;
            l.v94 = l.v136;
            l.v103 = l.v140;
            l.v101 = l.v143;
            l.v155 = l.v144;
            l.v156 = l.v144;
            l.v157 = l.v141;
            l.v158 = l.v140;
            l.v159 = l.v139;
            l.v160 = l.v136;
            l.v161 = l.v138;
            l.v162 = l.v136;
            l.v163 = l.v135;
            l.v164 = l.v134;
            l.v165 = l.v132;
            l.v166 = l.v130;
            l.v167 = l.v128;
            l.v168 = l.v126;
            l.v169 = l.v124;
            l.v170 = l.v122;
            return Some(if ((l.v133 as i64) != 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(132);
        }
        128 => {
            return Some(131);
        }
        129 => {
            return Some(158);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            // v82 = (char (**)[26])v152;
            // function_351dc0(&v78, v94, v153, v155, v154, v103);
            // function_5f7e90((int64_t *)&v74, &v78);
            l.v110 = 0_i64;
            l.v111 = l.v101;
            return Some(if ((l.v74 as i64) == 1_i64) { 133 } else { 147 });
        }
        133 => {
            l.v105 = l.v149;
            l.v106 = (l.v104 as i32);
            l.v108 = l.v101;
            l.v109 = 0_i64;
            return Some(134);
        }
        134 => {
            return Some(if true { 135 } else { 146 });
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v95 = l.v109;
            l.v96 = 0_i64;
            l.v97 = ((l.v83.wrapping_sub(l.v96)) as u64);
            l.v112 = 0_i64;
            return Some(if ((l.v97 as i64) > (l.v112.wrapping_sub(l.v95))) { 137 } else { 139 });
        }
        137 => {
            // function_1dc630((int64_t *)&v82, v95, v97, 1, 1, v103);
            l.v93 = l.v101;
            return Some(79);
        }
        138 => {
            return Some(145);
        }
        139 => {
            l.v93 = l.v108;
            l.v98 = l.v112;
            l.v99 = l.v108;
            return Some(if (l.v83 == l.v96) { 140 } else { 142 });
        }
        140 => {
            return Some(81);
        }
        141 => {
            return Some(144);
        }
        142 => {
            return Some(79);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(134);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v171 = 0_i64;
            l.v172 = ((l.v153.wrapping_sub(l.v171)) as u64);
            l.v173 = 0_i64;
            return Some(if ((l.v172 as i64) > (l.v173.wrapping_sub(l.v110))) { 149 } else { 151 });
        }
        149 => {
            // function_1dc630((int64_t *)&v82, v110, v172, 1, 1, v103);
            l.v175 = l.v101;
            return Some(239);
        }
        150 => {
            return Some(157);
        }
        151 => {
            l.v175 = l.v111;
            l.v174 = l.v173;
            return Some(if (l.v153 == l.v171) { 152 } else { 154 });
        }
        152 => {
            return Some(241);
        }
        153 => {
            return Some(156);
        }
        154 => {
            return Some(239);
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
            l.v176 = l.v163;
            l.v177 = 0_i64;
            l.v145 = l.v170;
            l.v146 = l.v169;
            l.v147 = l.v168;
            l.v148 = l.v167;
            l.v149 = l.v166;
            l.v150 = l.v165;
            l.v151 = l.v157;
            l.v152 = l.v176;
            l.v153 = l.v176;
            l.v154 = l.v162;
            l.v104 = l.v161;
            l.v94 = l.v160;
            l.v103 = l.v158;
            l.v101 = l.v177;
            l.v155 = l.v156;
            return Some(if (l.v177 == 0_i64) { 159 } else { 160 });
        }
        159 => {
            panic!("allocation failed");
            l.v145 = l.v170;
            l.v146 = l.v169;
            l.v147 = l.v168;
            l.v148 = l.v167;
            l.v149 = l.v166;
            l.v150 = l.v165;
            l.v151 = l.v157;
            l.v152 = 0_i64;
            l.v153 = l.v176;
            l.v154 = l.v162;
            l.v104 = l.v161;
            l.v94 = l.v160;
            l.v103 = l.v158;
            l.v101 = l.v177;
            l.v155 = l.v156;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part4(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(132);
        }
        161 => {
            return Some(162);
        }
        162 => {
            panic!("capacity overflow");
            l.v182 = l.v183;
            l.v184 = l.v185;
            l.v186 = ((l.v187 as i64) as i32);
            l.v76 = l.v188;
            l.v189 = l.v190;
            l.v80 = l.v191;
            l.v84 = ((l.v192 as i64) != 0_i64);
            l.v65 = l.v181;
            l.v70 = l.v180;
            l.v62 = l.v193;
            l.v72 = l.v179;
            l.v67 = l.v178;
            l.v56 = l.v194;
            l.v59 = l.v195;
            l.v44 = l.v196;
            l.v47 = l.v197;
            l.v50 = l.v198;
            l.v53 = l.v199;
            return Some(213);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v217 = l.v216;
            l.v218 = l.v215;
            l.v219 = l.v213;
            l.v220 = ((l.v212 as i64) as i32);
            l.v221 = l.v211;
            l.v222 = l.v209;
            l.v224 = 0_i64;
            // function_115e8e0(&v223, v217, v218);
            // unsigned char v230;
            // unsigned char v231;
            return Some(if (l.v83 == 0_i64) { 165 } else { 198 });
        }
        165 => {
            l.v237 = (0_i64 as i128);
            l.v183 = l.v222;
            l.v185 = l.v221;
            l.v187 = ((l.v220 as i64) as i32);
            l.v188 = l.v239;
            l.v191 = l.v240;
            l.v192 = (0_i64 != 0_i64);
            l.v181 = l.v219;
            l.v180 = l.a5;
            l.v193 = 1_i64;
            l.v179 = l.data;
            l.v178 = l.v224;
            l.v194 = l.v241;
            l.v195 = l.v242;
            l.v196 = l.v239;
            l.v197 = l.v243;
            l.v198 = l.v224;
            l.v199 = l.v217;
            return Some(if (l.a5 < 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(162);
        }
        167 => {
            return Some(197);
        }
        168 => {
            l.v235 = ((l.v244 as i64) as i128);
            l.v236 = ((l.v237 as i64) as i128);
            l.v229 = 1_i64;
            return Some(if (l.a5 == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(253);
        }
        170 => {
            return Some(196);
        }
        171 => {
            // v230 = *(char *)v217;
            // v231 = *(char *)v83;
            l.v232 = 0_i64;
            l.v122 = l.v238;
            l.v124 = l.v222;
            l.v126 = l.v221;
            l.v128 = l.v245;
            l.v132 = l.v240;
            l.v133 = (1_i64 != 0_i64);
            l.v134 = l.v219;
            l.v135 = l.a5;
            l.v136 = 0_i64;
            l.v138 = 0_i64;
            l.v139 = l.v241;
            l.v140 = l.v242;
            l.v141 = l.v243;
            l.v143 = l.v224;
            l.v144 = l.a5;
            return Some(if (l.v232 == 0_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(126);
        }
        173 => {
            return Some(195);
        }
        174 => {
            l.v233 = (0_i64 as i128);
            l.v234 = ((l.v244 as i64) as i128);
            l.v228 = 0_i64;
            return Some(if (l.a5 >= 8_i64) { 175 } else { 192 });
        }
        175 => {
            return Some(if (l.a5 >= 32_i64) { 176 } else { 189 });
        }
        176 => {
            l.v246 = 0_i64;
            l.v247 = (0_i64 as i32);
            l.v248 = (0_i64 as i128);
            l.v249 = (0_i64 as i128);
            l.v250 = (0_i64 as i32);
            l.v251 = (0_i64 as i128);
            l.v252 = (0_i64 as i128);
            l.v253 = 0_i64;
            l.v254 = (l.v253.wrapping_add(l.data));
            l.v255 = (0_i64 as i128);
            l.v256 = (0_i64 as i128);
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i128);
            l.v261 = 0_i64;
            l.v262 = (l.v253.wrapping_add(l.v232));
            // *(int128_t *)v262 = (int128_t)v261;
            // *(int128_t *)(v262 + 16) = (int128_t)__asm_movdqu_95(v260);
            // v253 += 32;
            return Some(177);
        }
        177 => {
            return Some(if (l.v246 != l.v253) { 178 } else { 179 });
        }
        178 => {
            l.v254 = (l.v253.wrapping_add(l.data));
            l.v255 = (0_i64 as i128);
            l.v256 = (0_i64 as i128);
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i128);
            l.v261 = 0_i64;
            l.v262 = (l.v253.wrapping_add(l.v232));
            // *(int128_t *)v262 = (int128_t)v261;
            // *(int128_t *)(v262 + 16) = (int128_t)__asm_movdqu_95(v260);
            // v253 += 32;
            return Some(177);
        }
        179 => {
            l.v235 = ((l.v249 as i64) as i128);
            l.v236 = ((l.v233 as i64) as i128);
            l.v229 = l.v232;
            return Some(if (l.v246 == l.a5) { 180 } else { 182 });
        }
        180 => {
            return Some(253);
        }
        181 => {
            return Some(188);
        }
        182 => {
            l.v226 = ((l.v250 as i64) as i32);
            l.v225 = ((l.v247 as i64) as i32);
            l.v227 = l.v246;
            l.v234 = ((l.v249 as i64) as i128);
            l.v228 = l.v246;
            return Some(if (0_i64 == 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(280);
        }
        184 => {
            return Some(187);
        }
        185 => {
            return Some(288);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(191);
        }
        189 => {
            l.v226 = (0_i64 as i32);
            l.v225 = (0_i64 as i32);
            l.v227 = 0_i64;
            return Some(288);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(194);
        }
        192 => {
            return Some(280);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(212);
        }
        198 => {
            l.v145 = l.v238;
            l.v146 = l.v222;
            l.v147 = l.v221;
            l.v148 = l.v245;
            l.v150 = l.v240;
            l.v151 = l.v243;
            l.v152 = 0_i64;
            l.v153 = l.a5;
            l.v154 = l.v218;
            l.v94 = l.data;
            l.v103 = l.v242;
            l.v101 = 1_i64;
            l.v155 = l.v217;
            return Some(if (l.v218 > l.v83) { 199 } else { 201 });
        }
        199 => {
            return Some(132);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part5(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(211);
        }
        201 => {
            l.v183 = l.v222;
            l.v185 = l.v221;
            l.v187 = ((l.v220 as i64) as i32);
            l.v188 = l.v239;
            l.v191 = l.v240;
            l.v192 = (0_i64 != 0_i64);
            l.v181 = l.v219;
            l.v180 = l.a5;
            l.v179 = l.data;
            l.v178 = l.v224;
            l.v194 = l.v241;
            l.v195 = l.v242;
            l.v196 = l.v239;
            l.v197 = l.v243;
            l.v198 = 1_i64;
            l.v199 = l.v217;
            return Some(if (l.a5 >= 0_i64) { 202 } else { 208 });
        }
        202 => {
            l.v145 = l.v238;
            l.v146 = l.v222;
            l.v147 = l.v221;
            l.v148 = l.v245;
            l.v150 = l.v240;
            l.v151 = l.v243;
            l.v152 = 0_i64;
            l.v153 = 0_i64;
            l.v154 = l.v218;
            l.v94 = l.data;
            l.v103 = l.v242;
            l.v101 = 1_i64;
            l.v155 = l.v217;
            l.v156 = l.v217;
            l.v157 = l.v243;
            l.v158 = l.v242;
            l.v159 = l.v241;
            l.v160 = l.data;
            l.v162 = l.v218;
            l.v163 = l.a5;
            l.v164 = l.v219;
            l.v165 = l.v240;
            l.v167 = l.v245;
            l.v168 = l.v221;
            l.v169 = l.v222;
            l.v170 = l.v238;
            return Some(if (l.a5 == 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(132);
        }
        204 => {
            return Some(207);
        }
        205 => {
            return Some(158);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(210);
        }
        208 => {
            return Some(162);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v200 = l.v182;
            l.v201 = l.v184;
            l.v202 = ((l.v186 as i64) as i32);
            l.v75 = l.v76;
            l.v203 = l.v189;
            l.v79 = l.v80;
            l.v64 = l.v65;
            l.v69 = l.v70;
            l.v61 = l.v62;
            l.v71 = l.v72;
            l.v66 = l.v67;
            l.v55 = l.v56;
            l.v58 = l.v59;
            l.v43 = l.v44;
            l.v46 = l.v47;
            l.v49 = l.v50;
            l.v52 = l.v53;
            l.v204 = l.v182;
            l.v205 = l.v184;
            l.v206 = ((l.v186 as i64) as i32);
            l.v77 = l.v76;
            l.v207 = l.v189;
            l.v81 = l.v80;
            l.v63 = l.v62;
            l.v73 = l.v72;
            l.v68 = l.v67;
            l.v57 = l.v56;
            l.v60 = l.v59;
            l.v45 = l.v44;
            l.v48 = l.v47;
            l.v51 = l.v50;
            l.v54 = l.v53;
            return Some(if (0_i64 != 0_i64) { 214 } else { 216 });
        }
        214 => {
            return Some(98);
        }
        215 => {
            return Some(218);
        }
        216 => {
            return Some(221);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v208 = l.mem2;
            l.v209 = l.v210;
            l.v211 = l.v208;
            l.v212 = ((l.size2 as i64) as i32);
            l.v213 = l.v214;
            l.v215 = l.v210;
            l.v216 = l.v208;
            return Some(164);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v263 = l.v54;
            l.v264 = l.v51;
            l.v265 = l.v48;
            l.v266 = l.v45;
            l.v267 = l.v60;
            l.v268 = l.v57;
            l.v269 = l.v68;
            l.v270 = l.v63;
            l.v271 = l.v81;
            l.v272 = l.v207;
            l.v273 = l.v77;
            l.v274 = ((l.v206 as i64) as i32);
            l.v275 = l.v205;
            l.v276 = l.v204;
            l.v277 = (l.v268.wrapping_add(5_i64));
            // unsigned char v278 = *(char *)v277;
            l.v279 = 0_i64;
            l.v280 = 0_i64;
            l.v281 = 0_i64;
            l.v282 = 0_i64;
            l.v200 = l.v276;
            l.v201 = l.v275;
            l.v202 = ((l.v274 as i64) as i32);
            l.v75 = l.v273;
            l.v203 = l.v272;
            l.v79 = l.v271;
            l.v64 = l.v282;
            l.v69 = l.v279;
            l.v61 = l.v270;
            l.v71 = l.v73;
            l.v66 = l.v269;
            l.v55 = l.v268;
            l.v58 = l.v267;
            l.v43 = l.v266;
            l.v46 = l.v265;
            l.v49 = l.v264;
            l.v52 = l.v263;
            return Some(if (l.v281 < 10_i64) { 222 } else { 236 });
        }
        222 => {
            l.v285 = (l.v268.wrapping_add(l.v280));
            l.v286 = 0_i64;
            l.v284 = 0_i64;
            l.v200 = l.v276;
            l.v201 = l.v275;
            l.v202 = ((l.v274 as i64) as i32);
            l.v75 = l.v273;
            l.v203 = l.v272;
            l.v79 = l.v271;
            l.v64 = l.v282;
            l.v69 = l.v279;
            l.v61 = l.v270;
            l.v71 = l.v284;
            l.v66 = l.v269;
            l.v55 = l.v268;
            l.v58 = l.v267;
            l.v43 = l.v266;
            l.v46 = l.v265;
            l.v49 = l.v264;
            l.v52 = l.v263;
            return Some(if (l.v286 < 10_i64) { 223 } else { 233 });
        }
        223 => {
            l.v287 = 0_i64;
            l.v283 = l.v287;
            return Some(if (0_i64 == 43_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(266);
        }
        225 => {
            return Some(232);
        }
        226 => {
            l.v200 = l.v276;
            l.v201 = l.v275;
            l.v202 = ((l.v274 as i64) as i32);
            l.v75 = l.v273;
            l.v203 = l.v272;
            l.v79 = l.v271;
            l.v64 = l.v287;
            l.v69 = l.v279;
            l.v61 = l.v270;
            l.v71 = l.v284;
            l.v66 = l.v269;
            l.v55 = l.v268;
            l.v58 = l.v267;
            l.v43 = l.v266;
            l.v46 = l.v265;
            l.v49 = l.v264;
            l.v52 = l.v263;
            return Some(if (0_i64 < 10_i64) { 227 } else { 229 });
        }
        227 => {
            l.v283 = 0_i64;
            return Some(266);
        }
        228 => {
            return Some(231);
        }
        229 => {
            return Some(98);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(235);
        }
        233 => {
            return Some(98);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(238);
        }
        236 => {
            return Some(98);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            // memcpy: memcpy((int64_t *)(v175 + v110), (int64_t *)(v171 + v94), (int32_t)v172);
            l.v174 = 0_i64;
            return Some(241);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part6(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v289 = (0_i64 as i128);
            l.v290 = 0_i64;
            l.v291 = (l.v151 as i32);
            l.v292 = l.v146;
            l.v293 = l.v147;
            l.v294 = l.v101;
            l.v295 = ((l.v289 as i64) as i128);
            l.v296 = (0_i64 as i128);
            l.v297 = l.v150;
            l.v298 = l.v148;
            return Some(243);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v300 = l.v299;
            l.v301 = l.v293;
            l.v302 = l.v292;
            l.v303 = 0_i64;
            l.v304 = l.v303;
            l.v74 = (0_i64 as i32);
            l.v78 = 0_i64;
            l.v305 = 0_i64;
            // function_30d440(&v306, v305, &v78, v303);
            // function_b68380();
            l.v307 = 0_i64;
            l.v308 = (0_i64 as i128);
            l.v309 = (0_i64 as u64);
            // __asm_ucomisd(v295, __asm_xorpd(v308, v308));
            // __asm_ucomisd_93(v295, 0x43efffffffffffff);
            l.v310 = 0_i64;
            l.v311 = 0_i64;
            l.v312 = (0_i64 as u64);
            return Some(if ((l.v312 as i64) == 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(255);
        }
        245 => {
            return Some(252);
        }
        246 => {
            return Some(if (0_i64 >= 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(255);
        }
        248 => {
            return Some(251);
        }
        249 => {
            l.v314 = 0_i64;
            // *v314 = *v314 + 1;
            l.v313 = 0_i64;
            return Some(268);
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
            l.v290 = l.a5;
            l.v291 = ((l.v315 as i64) as i32);
            l.v292 = l.v222;
            l.v293 = l.v221;
            l.v299 = l.v229;
            l.v295 = ((l.v235 as i64) as i128);
            l.v296 = ((l.v236 as i64) as i128);
            l.v297 = l.v240;
            l.v298 = l.v245;
            return Some(243);
        }
        254 => {
            return Some(255);
        }
        255 => {
            // *v311 = v309 + (int64_t)(v309 == 0);
            l.v316 = 0_i64;
            l.v317 = 0_i64;
            // *v316 = 0;
            l.v318 = l.v317;
            l.v313 = 0_i64;
            return Some(if (0_i64 >= 2_i64) { 256 } else { 264 });
        }
        256 => {
            l.v78 = 0_i64;
            // function_30d440(&v319, &g48, &v78, (int64_t)&g163);
            return Some(if (l.v317 == 0_i64) { 257 } else { 258 });
        }
        257 => {
            // v82 = NULL;
            l.v320 = (1_i64 != 0_i64);
            l.v321 = 1_i64;
            return Some(259);
        }
        258 => {
            l.v78 = 0_i64;
            // function_30d440((int64_t *)&v82, &g46, &v78, (int64_t)&g31);
            l.v320 = (0_i64 != 0_i64);
            l.v321 = l.v294;
            return Some(259);
        }
        259 => {
            l.v74 = (0_i64 as i32);
            l.v78 = 0_i64;
            l.v322 = 0_i64;
            l.v323 = l.v322;
            return Some(if (0_i64 != 0_i64) { 260 } else { 261 });
        }
        260 => {
            // free((int64_t *)v321);
            l.v323 = 0_i64;
            return Some(261);
        }
        261 => {
            l.v313 = l.v323;
            return Some(if (l.v319 != 0_i64) { 262 } else { 263 });
        }
        262 => {
            // free((int64_t *)v83);
            l.v313 = 0_i64;
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(268);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v361 = (({ let _d = 65536_i64; if _d == 0 { 0_i64 } else { l.v283.wrapping_rem(_d) } }) as u64);
            l.v200 = l.v276;
            l.v201 = l.v275;
            l.v202 = ((l.v274 as i64) as i32);
            l.v75 = l.v273;
            l.v203 = l.v272;
            l.v79 = l.v271;
            l.v64 = 0_i64;
            l.v69 = 0_i64;
            l.v61 = l.v270;
            l.v71 = l.v284;
            l.v66 = l.v269;
            l.v55 = l.v268;
            l.v58 = l.v267;
            l.v43 = 0_i64;
            l.v46 = l.v265;
            l.v49 = l.v264;
            l.v52 = l.v263;
            return Some(98);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v324 = l.v313;
            return Some(if (l.v306 != 0_i64) { 269 } else { 270 });
        }
        269 => {
            // free((int64_t *)v83);
            l.v324 = 0_i64;
            return Some(270);
        }
        270 => {
            l.v325 = l.v324;
            return Some(if (l.v290 != 0_i64) { 271 } else { 272 });
        }
        271 => {
            // free((int64_t *)v300);
            l.v325 = 0_i64;
            return Some(272);
        }
        272 => {
            l.v326 = l.v325;
            return Some(if (l.v223 != 0_i64) { 273 } else { 274 });
        }
        273 => {
            // free((int64_t *)v83);
            l.v326 = 0_i64;
            return Some(274);
        }
        274 => {
            l.result2 = l.v326;
            return Some(if (l.v302 == 0_i64) { 275 } else { 278 });
        }
        275 => {
            return Some(276);
        }
        276 => {
            l._ret = l.result2;
            return None;
        }
        277 => {
            return Some(278);
        }
        278 => {
            // free((int64_t *)(int64_t)v301);
            l._ret = 0_i64;
            return None;
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part7(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v327 = (0_i64 as i8);
            // *(char *)(v228 + v232) = v327 == v230 ? v231 : v327;
            l.v328 = ((l.v234 as i64) as i128);
            l.v329 = (l.v228.wrapping_add(1_i64));
            return Some(282);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v234 = ((l.v328 as i64) as i128);
            l.v228 = l.v329;
            l.v235 = ((l.v328 as i64) as i128);
            l.v236 = ((l.v233 as i64) as i128);
            l.v229 = l.v232;
            return Some(if (l.v329 != l.a5) { 283 } else { 285 });
        }
        283 => {
            return Some(280);
        }
        284 => {
            return Some(287);
        }
        285 => {
            return Some(253);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v330 = 0_i64;
            l.v331 = (0_i64 as i128);
            l.v332 = (0_i64 as i128);
            l.v333 = (0_i64 as i128);
            l.v334 = (0_i64 as i128);
            l.v335 = (0_i64 as i128);
            l.v336 = (0_i64 as i128);
            l.v337 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v227 + v232), v337);
            l.v338 = (l.v227.wrapping_add(8_i64));
            l.v339 = l.v338;
            l.v328 = ((l.v332 as i64) as i128);
            l.v329 = l.v330;
            return Some(289);
        }
        289 => {
            return Some(if (l.v330 != l.v338) { 290 } else { 291 });
        }
        290 => {
            l.v335 = (0_i64 as i128);
            l.v336 = (0_i64 as i128);
            l.v337 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v339 + v232), v337);
            l.v338 = (l.v339.wrapping_add(8_i64));
            l.v339 = l.v338;
            l.v328 = ((l.v332 as i64) as i128);
            l.v329 = l.v330;
            return Some(289);
        }
        291 => {
            return Some(282);
        }
        292 => {
            return Some(293);
        }
        293 => {
            // *(char *)v27 = v19;
            // *(char *)(v23 + 16) = v19;
            l.v340 = (l.a1.wrapping_add(264_i64));
            // *v340 = *v340 - 1;
            l.v42 = (0_i64 as u64);
            return Some(if ((l.v42 as i64) > l.v3) { 294 } else { 312 });
        }
        294 => {
            return Some(if (0_i64 == 0_i64) { 295 } else { 309 });
        }
        295 => {
            l.v345 = 0_i64;
            l.v346 = 0_i64;
            l.v347 = 0_i64;
            l.v344 = 0_i64;
            l.v192 = (0_i64 != 0_i64);
            l.v181 = l.v345;
            l.v180 = l.v347;
            l.v193 = l.v3;
            l.v179 = 0_i64;
            l.v178 = l.v20;
            l.v194 = l.v32;
            l.v195 = l.v21;
            l.v198 = l.a1;
            l.v199 = l.v344;
            return Some(if (l.v344 < 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(162);
        }
        297 => {
            return Some(308);
        }
        298 => {
            l.v342 = 1_i64;
            return Some(if (l.v344 == 0_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(321);
        }
        300 => {
            return Some(307);
        }
        301 => {
            l.size = (l.v344 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v133 = (1_i64 != 0_i64);
            l.v134 = l.v345;
            l.v135 = l.v347;
            l.v136 = l.v347;
            l.v138 = l.v3;
            l.v139 = l.v32;
            l.v140 = l.v21;
            l.v143 = l.a1;
            l.v144 = l.v344;
            return Some(if l.mem.is_empty() { 302 } else { 304 });
        }
        302 => {
            return Some(126);
        }
        303 => {
            return Some(306);
        }
        304 => {
            // memcpy: memcpy(mem, (int64_t *)v347, size);
            l.v342 = (l.mem.len() as i64);
            return Some(321);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(311);
        }
        309 => {
            l.v341 = l.v78;
            l.v343 = (l.v348 as i64);
            return Some(315);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(314);
        }
        312 => {
            panic!("index out of bounds");
            return Some(96);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            // function_115e8e0(&v306, v349, v343);
            return Some(if (l.v341 == 0_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(323);
        }
        317 => {
            return Some(320);
        }
        318 => {
            // free((int64_t *)v349);
            return Some(323);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x1163080 | source=crates/kr-ui/src/image.rs:1053 | blocks=320..355
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1163080_part8(l: &mut Locals1163080, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v78 = l.v344;
            l.v341 = l.v344;
            l.v349 = l.v342;
            l.v343 = l.v344;
            return Some(315);
        }
        322 => {
            return Some(323);
        }
        323 => {
            // function_b68380();
            l.v350 = 0_i64;
            l.v351 = (0_i64 as i128);
            l.v352 = 0_i64;
            // __asm_ucomisd(v28, __asm_xorpd(v351, v351));
            // __asm_ucomisd_93(v28, 0x43efffffffffffff);
            l.v353 = (0_i64 as u64);
            l.v354 = (0_i64 as u64);
            return Some(if ((l.v353 as i64) == 0_i64) { 324 } else { 334 });
        }
        324 => {
            // g163 = v352 + (int64_t)(v352 == 0);
            l.v358 = 0_i64;
            // g164 = 0;
            l.v290 = l.v358;
            l.v356 = 0_i64;
            return Some(if (0_i64 < 2_i64) { 325 } else { 327 });
        }
        325 => {
            return Some(337);
        }
        326 => {
            return Some(333);
        }
        327 => {
            l.v78 = 0_i64;
            // function_30d440(&v319, &g47, &v78, v354);
            return Some(if (l.v358 == 0_i64) { 328 } else { 330 });
        }
        328 => {
            // v82 = NULL;
            l.v355 = (1_i64 != 0_i64);
            l.v357 = 1_i64;
            return Some(343);
        }
        329 => {
            return Some(332);
        }
        330 => {
            l.v78 = 0_i64;
            // function_30d440((int64_t *)&v82, &g46, &v78, (int64_t)&g31);
            l.v355 = (0_i64 != 0_i64);
            l.v357 = l.v83;
            return Some(343);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(336);
        }
        334 => {
            // g164++;
            l.v356 = l.v352;
            return Some(337);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.result2 = l.v356;
            return Some(if (l.v306 == 0_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(276);
        }
        339 => {
            return Some(342);
        }
        340 => {
            return Some(52);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v74 = (0_i64 as i32);
            l.v78 = 0_i64;
            l.v359 = 0_i64;
            l.v360 = l.v359;
            return Some(if ((l.v355 as i64) != 0_i64) { 344 } else { 346 });
        }
        344 => {
            return Some(349);
        }
        345 => {
            return Some(348);
        }
        346 => {
            // free(v357);
            l.v360 = 0_i64;
            return Some(349);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v356 = l.v360;
            return Some(if (l.v319 == 0_i64) { 350 } else { 352 });
        }
        350 => {
            return Some(337);
        }
        351 => {
            return Some(354);
        }
        352 => {
            // free((int64_t *)v83);
            l.v356 = 0_i64;
            return Some(337);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1163080 | size=4334B | source=crates/kr-ui/src/image.rs:1053
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:1053 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1163080(a1: i64, a2: i64, a3: i64, data: i64, a5: i64) -> i64 {
    let mut l = Locals1163080 {
        a1,
        a2,
        a3,
        a5,
        data,
        mem: Vec::new(),
        mem2: 0_i64,
        result: 0_i64,
        result2: 0_i64,
        size: 0_i32,
        size2: 0_i32,
        v1: 0_i128,
        v10: 0_i32,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i32,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: false,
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
        v129: 0_i64,
        v13: 0_i128,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: false,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i32,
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
        v172: 0_u64,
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
        v186: 0_i32,
        v187: 0_i32,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i8,
        v190: 0_i64,
        v191: 0_i64,
        v192: false,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i32,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i32,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i32,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i32,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i32,
        v226: 0_i32,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v232: 0_i64,
        v233: 0_i128,
        v234: 0_i128,
        v235: 0_i128,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i128,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i128,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i32,
        v248: 0_i128,
        v249: 0_i128,
        v25: 0_i128,
        v250: 0_i32,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i128,
        v256: 0_i128,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i32,
        v260: 0_i128,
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
        v274: 0_i32,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v279: 0_i64,
        v28: 0_i128,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i128,
        v29: 0_i32,
        v290: 0_i64,
        v291: 0_i32,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i128,
        v296: 0_i128,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i16,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i128,
        v309: 0_u64,
        v31: 0_u16,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i32,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: false,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i8,
        v328: 0_i128,
        v329: 0_i64,
        v33: 0_i32,
        v330: 0_i64,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i128,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i32,
        v349: 0_i64,
        v35: 0_u64,
        v350: 0_i64,
        v351: 0_i128,
        v352: 0_i64,
        v353: 0_u64,
        v354: 0_u64,
        v355: false,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_u64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i32,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i8,
        v372: 0_i64,
        v373: 0_u32,
        v374: 0_u32,
        v375: 0_u32,
        v376: 0_i64,
        v377: 0_i128,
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
        v387: 0_u64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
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
        v7: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i32,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v83: 0_i64,
        v84: false,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i128,
        v91: 0_i64,
        v92: 0_i32,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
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
            0 => sub_1163080_part0(&mut l, _pc),
            1 => sub_1163080_part1(&mut l, _pc),
            2 => sub_1163080_part2(&mut l, _pc),
            3 => sub_1163080_part3(&mut l, _pc),
            4 => sub_1163080_part4(&mut l, _pc),
            5 => sub_1163080_part5(&mut l, _pc),
            6 => sub_1163080_part6(&mut l, _pc),
            7 => sub_1163080_part7(&mut l, _pc),
            8 => sub_1163080_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x117b4a0 | source=crates/kr-ui/src/image.rs:1115 | blocks=153 | chunks=4
#[allow(dead_code)]
struct Locals117B4A0 {
    a1: i64,
    a2: u64,
    a3: u64,
    data: i64,
    mem: Vec<u8>,
    size: i32,
    v1: i128,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: u32,
    v18: u64,
    v19: i64,
    v2: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i128,
    v24: i128,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i128,
    v34: i32,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i64,
    v47: i128,
    v48: i128,
    v49: i64,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i32,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i64,
    v57: i128,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: u64,
    v62: i128,
    v63: i128,
    v64: i64,
    v65: i128,
    v66: i128,
    v67: i64,
    v68: i128,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0x117b4a0 | source=crates/kr-ui/src/image.rs:1115 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117b4a0_part0(l: &mut Locals117B4A0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            return Some(if ((l.a3 as i64) < 17_i64) { 1 } else { 15 });
        }
        1 => {
            return Some(if ((l.a3 as i64) < 8_i64) { 2 } else { 12 });
        }
        2 => {
            return Some(if ((l.a3 as i64) < 4_i64) { 3 } else { 9 });
        }
        3 => {
            l.v3 = 2611923443488327891_i64;
            return Some(if ((l.a3 as i64) == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(31);
        }
        5 => {
            return Some(8);
        }
        6 => {
            l.v3 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.a2 as i64).wrapping_rem(_d) } }) ^ 2611923443488327891_i64);
            return Some(31);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(11);
        }
        9 => {
            l.v3 = 0_i64;
            return Some(31);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(14);
        }
        12 => {
            l.v3 = ((l.a2 as i64) ^ 2611923443488327891_i64);
            return Some(31);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(28);
        }
        15 => {
            l.v4 = (((l.a3 as i64).wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v4 as i64) < 16_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(29);
        }
        17 => {
            return Some(27);
        }
        18 => {
            l.v5 = 0_i64;
            return Some(19);
        }
        19 => {
            return Some(if (l.v5 != 2_i64) { 20 } else { 21 });
        }
        20 => {
            // v5 -= 2;
            return Some(19);
        }
        21 => {
            return Some(if (0_i64 != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(29);
        }
        23 => {
            return Some(26);
        }
        24 => {
            return Some(29);
        }
        25 => {
            return Some(26);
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
            l.v3 = 0_i64;
            l.v6 = (l.v4 as i64);
            return Some(31);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v7 = 0_i64;
            l.v8 = 0_i64;
            // function_30d440(&v9, &g49, &v8, v3);
            l.v10 = l.v9;
            l.v11 = (l.size as i64);
            l.v12 = l.v3;
            l.v13 = l.v6;
            return Some(if (0_i64 == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(61);
        }
        33 => {
            return Some(60);
        }
        34 => {
            return Some(if ((l.size as i64) < 17_i64) { 35 } else { 46 });
        }
        35 => {
            return Some(if ((l.size as i64) < 8_i64) { 36 } else { 43 });
        }
        36 => {
            return Some(if ((l.size as i64) < 4_i64) { 37 } else { 40 });
        }
        37 => {
            l.v15 = l.v16;
            return Some(if ((l.v17 as i64) != 0_i64) { 38 } else { 39 });
        }
        38 => {
            l.v15 = l.v16;
            return Some(39);
        }
        39 => {
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x117b4a0 | source=crates/kr-ui/src/image.rs:1115 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117b4a0_part1(l: &mut Locals117B4A0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v15 = l.v6;
            return Some(41);
        }
        41 => {
            return Some(100);
        }
        42 => {
            return Some(45);
        }
        43 => {
            l.v15 = l.v6;
            return Some(100);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(59);
        }
        46 => {
            l.v18 = ((l.v11.wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v18 as i64) < 16_i64) { 47 } else { 49 });
        }
        47 => {
            l.v14 = l.v19;
            return Some(151);
        }
        48 => {
            return Some(58);
        }
        49 => {
            l.v20 = 0_i64;
            l.v22 = (l.v21.wrapping_add(32_i64));
            // v20 -= 2;
            l.v21 = l.v22;
            return Some(50);
        }
        50 => {
            return Some(if (l.v20 != 0_i64) { 51 } else { 52 });
        }
        51 => {
            l.v22 = (l.v21.wrapping_add(32_i64));
            // v20 -= 2;
            l.v21 = l.v22;
            return Some(50);
        }
        52 => {
            l.v14 = l.v22;
            return Some(if (0_i64 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            l.v14 = l.v22;
            return Some(151);
        }
        54 => {
            return Some(57);
        }
        55 => {
            return Some(151);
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
            l.v24 = ((l.v23 as i64) as i128);
            l.v9 = l.v10;
            l.v25 = (l.a1.wrapping_add(16_i64));
            l.v26 = 0_i64;
            return Some(if ((l.size as i64) == 0_i64) { 62 } else { 68 });
        }
        62 => {
            l.v27 = 1_i64;
            l.v28 = 1_i64;
            return Some(if (l.v26 != (l.a1.wrapping_add(200_i64))) { 63 } else { 65 });
        }
        63 => {
            return Some(78);
        }
        64 => {
            return Some(67);
        }
        65 => {
            return Some(96);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(77);
        }
        68 => {
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            return Some(if l.mem.is_empty() { 69 } else { 71 });
        }
        69 => {
            panic!("allocation failed");
            panic!("index out of bounds");
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v30 = (l.mem.len() as i64);
            // memcpy: memcpy(mem, (int64_t *)v29, size);
            l.v27 = l.v30;
            l.v28 = l.v30;
            return Some(if (l.v26 == (l.a1.wrapping_add(200_i64))) { 72 } else { 74 });
        }
        72 => {
            return Some(96);
        }
        73 => {
            return Some(76);
        }
        74 => {
            return Some(78);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v31 = (l.a1.wrapping_add(8_i64));
            l.v32 = 0_i64;
            // *(int64_t *)v32 = v11;
            // *(int64_t *)(v32 + 8) = v27;
            // *(int64_t *)(v32 + 16) = v11;
            // *(int64_t *)(v32 + 24) = -1;
            // *(int64_t *)(v32 + 48) = -1;
            // *(int64_t *)(v32 + 72) = 0;
            // *(int32_t *)(v32 + 80) = -1;
            l.v33 = (0_i64 as i128);
            // *(int128_t *)(v32 + 96) = (int128_t)__asm_movdqu_95(v33);
            // *(int64_t *)(v32 + 112) = 0;
            // *(int64_t *)(v32 + 120) = 0x7ff8000000000000;
            // *(int128_t *)(v32 + 128) = (int128_t)__asm_movdqu_95(v33);
            // *(int128_t *)(v32 + 144) = (int128_t)__asm_movdqu_95(v33);
            // *(char *)(v32 + 160) = 0;
            // *v25 = v26 + 1;
            // function_115c750();
            // function_1164950((int64_t *)&v34, a2, a3, 0, (int64_t)&g291, (int64_t)&g291);
            return Some(if ((l.v34 as i64) != -1_i64) { 79 } else { 88 });
        }
        79 => {
            // __asm_movd((int32_t)(int64_t)v36);
            // __asm_movd(size);
            // function_115d680(a1, v26 & 0xffffffff, (int64_t *)&v34);
            return Some(if (l.v29 == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x117b4a0 | source=crates/kr-ui/src/image.rs:1115 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117b4a0_part2(l: &mut Locals117B4A0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l._ret = 0_i64;
            return None;
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v37 = l.v29;
            l.v38 = 0_i64;
            // *v37 = v38;
            l.v35 = l.v26;
            return Some(if (l.v38 != 0_i64) { 83 } else { 86 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l._ret = 0_i64;
            return None;
        }
        85 => {
            return Some(86);
        }
        86 => {
            // function_115d5f0(v29);
            l._ret = 0_i64;
            return None;
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v39 = 0_i64;
            l.v40 = (0_i64 as u64);
            return Some(if ((l.v40 as i64) <= l.v39) { 89 } else { 91 });
        }
        89 => {
            panic!("index out of bounds");
        }
        90 => {
            return Some(91);
        }
        91 => {
            // *(char *)(168 * v39 + 160 + *v31) = 3;
            return Some(if (l.v29 == 0_i64) { 92 } else { 94 });
        }
        92 => {
            l._ret = 0_i64;
            return None;
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v41 = 0_i64;
            l.v42 = l.v26;
            return Some(98);
        }
        95 => {
            return Some(96);
        }
        96 => {
            // function_1deea0(a1);
            l.v27 = l.v28;
            return Some(78);
        }
        97 => {
            return Some(98);
        }
        98 => {
            // free(v41);
            l._ret = 0_i64;
            return None;
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v43 = 0_i64;
            l.v44 = 0_i64;
            l.v45 = (0_i64 as i128);
            l.data = l.v29;
            l.v46 = 0_i64;
            l.v47 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            l.v49 = 0_i64;
            l.v50 = (0_i64 as i128);
            l.v51 = (0_i64 as i128);
            l.v52 = (0_i64 as i32);
            l.v53 = ((l.v47 as i64) as i128);
            l.v54 = ((l.v48 as i64) as i128);
            l.v55 = ((l.v50 as i64) as i128);
            return Some(if ((l.v52 as i64) != 0_i64) { 101 } else { 123 });
        }
        101 => {
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v56 = (l.v52 as i64);
            l.v65 = ((l.v48 as i64) as i128);
            l.v59 = 0_i64;
            return Some(if (0_i64 == l.v11) { 102 } else { 110 });
        }
        102 => {
            return Some(if (0_i64 == 0_i64) { 103 } else { 109 });
        }
        103 => {
            l.v64 = 0_i64;
            l.v41 = l.data;
            l.v42 = l.v64;
            l.v35 = l.v64;
            return Some(if (l.v10 == 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(84);
        }
        105 => {
            return Some(108);
        }
        106 => {
            return Some(98);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v60 = (l.v56.wrapping_add(4294967295_i64));
            l.v61 = (0_i64 as u64);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v56 = 0_i64;
            l.v53 = ((l.v62 as i64) as i128);
            l.v54 = ((l.v63 as i64) as i128);
            l.v55 = (0_i64 as i128);
            return Some(111);
        }
        111 => {
            return Some(if ((l.v61 as i64) != 0_i64) { 112 } else { 122 });
        }
        112 => {
            l.v65 = ((l.v63 as i64) as i128);
            l.v59 = 0_i64;
            return Some(if (0_i64 == l.v11) { 113 } else { 121 });
        }
        113 => {
            return Some(if (0_i64 == 0_i64) { 114 } else { 120 });
        }
        114 => {
            l.v64 = 0_i64;
            l.v41 = l.data;
            l.v42 = l.v64;
            l.v35 = l.v64;
            return Some(if (l.v10 == 0_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(84);
        }
        116 => {
            return Some(119);
        }
        117 => {
            return Some(98);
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

// split-helper 4/4 | addr=0x117b4a0 | source=crates/kr-ui/src/image.rs:1115 | blocks=120..153
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_117b4a0_part3(l: &mut Locals117B4A0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v60 = (l.v56.wrapping_add(4294967295_i64));
            l.v61 = (0_i64 as u64);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v56 = 0_i64;
            l.v53 = ((l.v62 as i64) as i128);
            l.v54 = ((l.v63 as i64) as i128);
            l.v55 = (0_i64 as i128);
            return Some(111);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v66 = (0_i64 as i128);
            l.v23 = ((l.v51 as i64) as i128);
            l.v12 = l.v44;
            l.v13 = l.v15;
            return Some(124);
        }
        124 => {
            return Some(if (0_i64 == 0_i64) { 125 } else { 149 });
        }
        125 => {
            l.v67 = (l.v46.wrapping_add(16_i64));
            l.v46 = l.v67;
            l.v48 = ((l.v54 as i64) as i128);
            l.v68 = ((l.v53 as i64) as i128);
            l.v49 = 0_i64;
            l.v50 = (0_i64 as i128);
            l.v51 = (0_i64 as i128);
            l.v52 = (0_i64 as i32);
            l.v53 = ((l.v68 as i64) as i128);
            l.v54 = ((l.v48 as i64) as i128);
            l.v55 = ((l.v50 as i64) as i128);
            return Some(if ((l.v52 as i64) != 0_i64) { 126 } else { 148 });
        }
        126 => {
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v56 = (l.v52 as i64);
            l.v65 = ((l.v48 as i64) as i128);
            l.v59 = 0_i64;
            return Some(if (0_i64 == l.v11) { 127 } else { 135 });
        }
        127 => {
            return Some(if (0_i64 == 0_i64) { 128 } else { 134 });
        }
        128 => {
            l.v64 = 0_i64;
            l.v41 = l.data;
            l.v42 = l.v64;
            l.v35 = l.v64;
            return Some(if (l.v10 == 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(84);
        }
        130 => {
            return Some(133);
        }
        131 => {
            return Some(98);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v60 = (l.v56.wrapping_add(4294967295_i64));
            l.v61 = (0_i64 as u64);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v56 = 0_i64;
            l.v53 = ((l.v62 as i64) as i128);
            l.v54 = ((l.v63 as i64) as i128);
            l.v55 = (0_i64 as i128);
            return Some(136);
        }
        136 => {
            return Some(if ((l.v61 as i64) != 0_i64) { 137 } else { 147 });
        }
        137 => {
            l.v65 = ((l.v63 as i64) as i128);
            l.v59 = 0_i64;
            return Some(if (0_i64 == l.v11) { 138 } else { 146 });
        }
        138 => {
            return Some(if (0_i64 == 0_i64) { 139 } else { 145 });
        }
        139 => {
            l.v64 = 0_i64;
            l.v41 = l.data;
            l.v42 = l.v64;
            l.v35 = l.v64;
            return Some(if (l.v10 == 0_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(84);
        }
        141 => {
            return Some(144);
        }
        142 => {
            return Some(98);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v60 = (l.v56.wrapping_add(4294967295_i64));
            l.v61 = (0_i64 as u64);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v56 = 0_i64;
            l.v53 = ((l.v62 as i64) as i128);
            l.v54 = ((l.v63 as i64) as i128);
            l.v55 = (0_i64 as i128);
            return Some(136);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v66 = (0_i64 as i128);
            l.v23 = ((l.v51 as i64) as i128);
            l.v12 = l.v44;
            l.v13 = l.v15;
            return Some(124);
        }
        149 => {
            return Some(61);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v15 = l.v14;
            return Some(100);
        }
        152 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x117b4a0 | size=1422B | source=crates/kr-ui/src/image.rs:1115
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:1115 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_117b4a0(a1: i64, a2: u64, a3: u64) -> i64 {
    let mut l = Locals117B4A0 {
        a1,
        a2,
        a3,
        data: 0_i64,
        mem: Vec::new(),
        size: 0_i32,
        v1: 0_i128,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u32,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_i128,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i32,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i32,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i128,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_117b4a0_part0(&mut l, _pc),
            1 => sub_117b4a0_part1(&mut l, _pc),
            2 => sub_117b4a0_part2(&mut l, _pc),
            3 => sub_117b4a0_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x115f980 | source=crates/kr-ui/src/image.rs:1252 | blocks=136 | chunks=4
#[allow(dead_code)]
struct Locals115F980 {
    a1: i64,
    a2: i64,
    a3: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    result: i64,
    result2: i64,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i128,
    v2: i128,
    v20: i128,
    v21: u64,
    v22: i64,
    v23: i128,
    v24: i128,
    v25: i128,
    v26: i64,
    v27: i64,
    v28: i128,
    v29: i32,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: i32,
    v4: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i128,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: i64,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i128,
    v6: i64,
    v60: i32,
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
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i32,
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
    v99: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0x115f980 | source=crates/kr-ui/src/image.rs:1252 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115f980_part0(l: &mut Locals115F980, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = l.a3;
            l.v4 = (0_i64 as u64);
            l.v5 = l.v3;
            return Some(if (0_i64 != 0_i64) { 1 } else { 43 });
        }
        1 => {
            l.v21 = (0_i64 as u64);
            l.v22 = 0_i64;
            l.v5 = 0_i64;
            l.v23 = (0_i64 as i128);
            l.v24 = (0_i64 as i128);
            l.v25 = (0_i64 as i128);
            l.v26 = 0_i64;
            l.v27 = 0_i64;
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i32);
            l.v31 = l.v30;
            return Some(if ((l.v29 as i64) != 0_i64) { 2 } else { 20 });
        }
        2 => {
            l.v32 = (l.v29 as i64);
            l.v33 = 0_i64;
            return Some(if (0_i64 == l.a2) { 3 } else { 9 });
        }
        3 => {
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) > (l.v4 as i64)) { 4 } else { 6 });
        }
        4 => {
            l.v7 = 0_i64;
            l.v6 = (l.a1.wrapping_add(8_i64));
            l.v20 = ((l.v24 as i64) as i128);
            l.v16 = l.v22;
            l.v18 = l.v5;
            l.v10 = l.v32;
            l.v13 = l.v33;
            return Some(51);
        }
        5 => {
            return Some(8);
        }
        6 => {
            panic!("index out of bounds");
            l.v17 = l.v22;
            l.v11 = l.v32;
            l.v14 = l.v33;
            l.v8 = l.v3;
            return Some(95);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v35 = (l.v32.wrapping_add(4294967295_i64));
            l.v36 = (0_i64 as u64);
            l.v37 = 0_i64;
            l.v31 = l.v37;
            return Some(10);
        }
        10 => {
            return Some(if ((l.v36 as i64) != 0_i64) { 11 } else { 19 });
        }
        11 => {
            l.v32 = l.v37;
            l.v33 = 0_i64;
            return Some(if (0_i64 == l.a2) { 12 } else { 18 });
        }
        12 => {
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) > (l.v4 as i64)) { 13 } else { 15 });
        }
        13 => {
            l.v7 = 0_i64;
            l.v6 = (l.a1.wrapping_add(8_i64));
            l.v20 = ((l.v24 as i64) as i128);
            l.v16 = l.v22;
            l.v18 = l.v5;
            l.v10 = l.v32;
            l.v13 = l.v33;
            return Some(51);
        }
        14 => {
            return Some(17);
        }
        15 => {
            panic!("index out of bounds");
            l.v17 = l.v22;
            l.v11 = l.v32;
            l.v14 = l.v33;
            l.v8 = l.v3;
            return Some(95);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v35 = (l.v32.wrapping_add(4294967295_i64));
            l.v36 = (0_i64 as u64);
            l.v37 = 0_i64;
            l.v31 = l.v37;
            return Some(10);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v38 = l.v31;
            l.v39 = (0_i64 as i32);
            return Some(21);
        }
        21 => {
            return Some(if ((l.v39 as i64) == 0_i64) { 22 } else { 42 });
        }
        22 => {
            // v26 += 16;
            l.v27 = 0_i64;
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i32);
            l.v31 = l.v38;
            return Some(if ((l.v29 as i64) != 0_i64) { 23 } else { 41 });
        }
        23 => {
            l.v32 = (l.v29 as i64);
            l.v33 = 0_i64;
            return Some(if (0_i64 == l.a2) { 24 } else { 30 });
        }
        24 => {
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) > (l.v4 as i64)) { 25 } else { 27 });
        }
        25 => {
            l.v7 = 0_i64;
            l.v6 = (l.a1.wrapping_add(8_i64));
            l.v20 = ((l.v24 as i64) as i128);
            l.v16 = l.v22;
            l.v18 = l.v5;
            l.v10 = l.v32;
            l.v13 = l.v33;
            return Some(51);
        }
        26 => {
            return Some(29);
        }
        27 => {
            panic!("index out of bounds");
            l.v17 = l.v22;
            l.v11 = l.v32;
            l.v14 = l.v33;
            l.v8 = l.v3;
            return Some(95);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v35 = (l.v32.wrapping_add(4294967295_i64));
            l.v36 = (0_i64 as u64);
            l.v37 = 0_i64;
            l.v31 = l.v37;
            return Some(31);
        }
        31 => {
            return Some(if ((l.v36 as i64) != 0_i64) { 32 } else { 40 });
        }
        32 => {
            l.v32 = l.v37;
            l.v33 = 0_i64;
            return Some(if (0_i64 == l.a2) { 33 } else { 39 });
        }
        33 => {
            l.v34 = (0_i64 as u64);
            return Some(if ((l.v34 as i64) > (l.v4 as i64)) { 34 } else { 36 });
        }
        34 => {
            l.v7 = 0_i64;
            l.v6 = (l.a1.wrapping_add(8_i64));
            l.v20 = ((l.v24 as i64) as i128);
            l.v16 = l.v22;
            l.v18 = l.v5;
            l.v10 = l.v32;
            l.v13 = l.v33;
            return Some(51);
        }
        35 => {
            return Some(38);
        }
        36 => {
            panic!("index out of bounds");
            l.v17 = l.v22;
            l.v11 = l.v32;
            l.v14 = l.v33;
            l.v8 = l.v3;
            return Some(95);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v35 = (l.v32.wrapping_add(4294967295_i64));
            l.v36 = (0_i64 as u64);
            l.v37 = 0_i64;
            l.v31 = l.v37;
            return Some(31);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x115f980 | source=crates/kr-ui/src/image.rs:1252 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115f980_part1(l: &mut Locals115F980, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v38 = l.v31;
            l.v39 = (0_i64 as i32);
            return Some(21);
        }
        42 => {
            l.v19 = ((l.v24 as i64) as i128);
            l.v15 = l.v22;
            l.v9 = (l.v39 as i64);
            l.v12 = l.v38;
            return Some(43);
        }
        43 => {
            l.v40 = (0_i64 as u64);
            l.v41 = l.v15;
            l.v42 = (l.v40 as i64);
            l.v43 = (l.v4 as i64);
            l.v44 = l.v9;
            l.v45 = l.v12;
            return Some(if ((l.v40 as i64) > (l.v4 as i64)) { 44 } else { 46 });
        }
        44 => {
            l.v46 = (l.a1.wrapping_add(8_i64));
            l.v47 = 0_i64;
            // *(char *)(v47 + 160 + *v46) = 1;
            l.v7 = l.v47;
            l.v6 = l.v46;
            l.v20 = ((l.v19 as i64) as i128);
            l.v16 = l.v47;
            l.v18 = l.v5;
            l.v10 = l.v9;
            l.v13 = l.v12;
            return Some(51);
        }
        45 => {
            return Some(48);
        }
        46 => {
            return Some(49);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            panic!("index out of bounds");
            panic!("allocation failed");
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v45 = l.v13;
            l.v44 = l.v10;
            l.v41 = l.v16;
            l.v48 = ((l.v20 as i64) as i128);
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            l.v51 = 0_i64;
            // *(int64_t *)(v51 + 128) = v50;
            l.v52 = (0_i64 as u64);
            l.v53 = 0_i64;
            return Some(if ((l.v52 as i64) < 2_i64) { 52 } else { 63 });
        }
        52 => {
            // function_115ff40((int64_t *)&v55, v53, v50, v41, v44, v45, (int64_t)&g231, (int64_t)&g231, (int64_t)&g231);
            l.v57 = l.v56;
            return Some(if ((l.v55 as i64) == -1_i64) { 53 } else { 57 });
        }
        53 => {
            l.v58 = 0_i64;
            // function_1163080(a1, (int32_t)v49, 1, v58, v54);
            return Some(if (l.v54 != 0_i64) { 54 } else { 55 });
        }
        54 => {
            // free((int64_t *)v58);
            return Some(55);
        }
        55 => {
            // free((int64_t *)v53);
            l._ret = 0_i64;
            return None;
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v59 = (0_i64 as i128);
            l.v61 = (0_i64 as i128);
            l.v62 = (l.v51.wrapping_add(112_i64));
            l.v63 = 0_i64;
            return Some(if (l.v63 != 0_i64) { 58 } else { 61 });
        }
        58 => {
            l.v64 = l.v63;
            l.v65 = 0_i64;
            // *v64 = v65;
            return Some(if (l.v65 == 0_i64) { 59 } else { 60 });
        }
        59 => {
            l.v66 = 0_i64;
            l.v67 = 0_i64;
            // function_115d5f0(*v62);
            // __asm_movd((int32_t)v67);
            // __asm_movd((int32_t)v66);
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            // *(int64_t *)(v51 + 120) = 0x7ff8000000000000;
            // function_115d680(a1, v49 & 0xffffffff, (int64_t)&v55, v41, v44, v45);
            // free((int64_t *)v53);
            l._ret = 0_i64;
            return None;
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.mem = vec![0u8; (40_i64 as usize).min(65536)];
            return Some(if l.mem.is_empty() { 64 } else { 66 });
        }
        64 => {
            panic!("allocation failed");
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v68 = (l.mem.len() as i64);
            // *(int64_t *)(v68 + 32) = 0;
            l.v69 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 67 } else { 69 });
        }
        67 => {
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(93);
        }
        68 => {
            return Some(92);
        }
        69 => {
            return Some(if (l.v69 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(93);
        }
        71 => {
            return Some(91);
        }
        72 => {
            // *(int64_t *)v69 = 0;
            // *(int64_t *)(v69 + 128) = 0;
            // *(int32_t *)(v69 + 256) = 0;
            // *(char *)(v69 + 260) = 0;
            // *(int64_t *)(v69 + 264) = 0;
            // *(int64_t *)(v69 + 272) = 8;
            l.v76 = (0_i64 as i128);
            // *(int128_t *)(v69 + 280) = (int128_t)__asm_movdqu_94(v76);
            // *(int64_t *)(v69 + 296) = 8;
            // *(int64_t *)(v69 + 304) = 0;
            // *(char *)(v69 + 312) = 1;
            // *(int32_t *)(v69 + 320) = 0;
            // *(char *)(v69 + 324) = 0;
            // *(int64_t *)(v69 + 328) = 0;
            // *(int64_t *)(v69 + 336) = 8;
            // *(int128_t *)(v69 + 344) = (int128_t)__asm_movdqu_94(v76);
            // *(int64_t *)(v69 + 360) = 8;
            // *(int64_t *)(v69 + 368) = 0;
            // *(char *)(v69 + 376) = 1;
            // *(int64_t *)(v69 + 384) = 1;
            // *(int64_t *)(v69 + 392) = 4;
            // *(int64_t *)(v69 + 400) = 2;
            // *(int64_t *)(v69 + 408) = v68;
            // *(int64_t *)(v69 + 416) = 1;
            // *(int64_t *)(v69 + 512) = 1;
            // *(int64_t *)(v69 + 520) = 1;
            // *(char *)(v69 + 528) = 0;
            l.v75 = l.v49;
            l.v17 = l.v41;
            l.v73 = l.v18;
            l.v11 = l.v44;
            l.v14 = l.v45;
            l.v70 = l.v53;
            l.v8 = l.v69;
            l.v72 = l.v50;
            return Some(if (0_i64 < 2_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(95);
        }
        74 => {
            return Some(90);
        }
        75 => {
            l.result = 0_i64;
            l.v77 = (l.result.wrapping_add(464_i64));
            l.v78 = 0_i64;
            // *v77 = v78;
            return Some(if (l.v78 == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(93);
        }
        77 => {
            return Some(89);
        }
        78 => {
            l.v79 = l.result;
            l.v80 = 0_i64;
            // *v79 = v80;
            return Some(if (l.v80 < 1_i64) { 79 } else { 81 });
        }
        79 => {
            l._ret = l.result;
            return None;
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x115f980 | source=crates/kr-ui/src/image.rs:1252 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115f980_part2(l: &mut Locals115F980, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.mem2 = vec![0u8; (48_i64 as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 82 } else { 84 });
        }
        82 => {
            panic!("allocation failed");
            return Some(93);
        }
        83 => {
            return Some(88);
        }
        84 => {
            l.v81 = (l.mem2.len() as i64);
            // *mem2 = 0;
            // *(int64_t *)(v81 + 8) = v69;
            // *(int64_t *)(v81 + 16) = v18;
            // *(int64_t *)(v81 + 24) = v53;
            // *(int64_t *)(v81 + 32) = v50;
            // *(int64_t *)(v81 + 40) = result;
            // function_153ea10(result + 128, 0x1162e10, v81);
            l.v82 = 0_i64;
            // *v79 = v82;
            l.v83 = 0_i64;
            l.v74 = l.v83;
            l.v71 = l.v69;
            return Some(if (l.v82 == 0_i64) { 85 } else { 86 });
        }
        85 => {
            // function_153bc10(result);
            l.v74 = l.v83;
            l.v71 = l.v69;
            return Some(86);
        }
        86 => {
            return Some(126);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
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
            // function_1724b0((char *)&g65, 61, (char (**)[24])&g147);
            l.v42 = 61_i64;
            l.v43 = 0_i64;
            return Some(49);
        }
        94 => {
            return Some(95);
        }
        95 => {
            // function_115ff40(&v69, v70, v72, v17, v11, v14, (int64_t)&g231, (int64_t)&g231, (int64_t)&g231);
            return Some(if (l.v73 != 0_i64) { 96 } else { 97 });
        }
        96 => {
            // free((int64_t *)v70);
            return Some(97);
        }
        97 => {
            // function_1161f70((int64_t *)&v84, 0, v8, &v69);
            return Some(if ((l.v84 as i64) != -2_i64) { 98 } else { 115 });
        }
        98 => {
            return Some(match (l.v84 as i64) {
                _ => 114, /* unrecovered default arm at 0x115f980 */
            });
        }
        99 => {
            return Some(if (l.v54 != 0_i64) { 100 } else { 101 });
        }
        100 => {
            // free((int64_t *)v54);
            return Some(101);
        }
        101 => {
            return Some(118);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v85 = l.v54;
            l.v86 = 0_i64;
            // *v85 = v86;
            return Some(if (l.v86 == 0_i64) { 104 } else { 105 });
        }
        104 => {
            // function_11397d0(v54);
            return Some(105);
        }
        105 => {
            return Some(130);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(if ((l.v84 as i64) == 0_i64) { 108 } else { 111 });
        }
        108 => {
            l.v87 = l.v54;
            l.v88 = 0_i64;
            // *v87 = v88;
            return Some(if (l.v88 == 0_i64) { 109 } else { 110 });
        }
        109 => {
            // function_fbb760(v54);
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(130);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(117);
        }
        115 => {
            return Some(118);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v89 = 0_i64;
            l.v90 = (l.v8.wrapping_add(512_i64));
            l.v91 = 0_i64;
            // *v90 = v91;
            l.v74 = l.v89;
            l.v71 = l.v8;
            return Some(if (l.v91 == 0_i64) { 119 } else { 124 });
        }
        119 => {
            l.v92 = (l.v8.wrapping_add(128_i64));
            l.v93 = 0_i64;
            l.v94 = (l.v8.wrapping_add(400_i64));
            // *v92 = *v94 | v93;
            return Some(if (0_i64 == 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x115f980 | source=crates/kr-ui/src/image.rs:1252 | blocks=120..136
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_115f980_part3(l: &mut Locals115F980, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            // function_2d2240(v8 + 256);
            // function_2d2240(v8 + 320);
            return Some(121);
        }
        121 => {
            l.v95 = (l.v8.wrapping_add(528_i64));
            // *v95 = 1;
            l.v74 = l.v89;
            l.v71 = l.v8;
            return Some(if (0_i64 != 0_i64) { 122 } else { 123 });
        }
        122 => {
            // function_1162d20(v8);
            l.v74 = l.v89;
            l.v71 = l.v8;
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(126);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v96 = (l.a1.wrapping_add(72_i64));
            l.v97 = 0_i64;
            l.v98 = (l.a1.wrapping_add(56_i64));
            return Some(if (l.v97 == 0_i64) { 127 } else { 128 });
        }
        127 => {
            // function_1dd2b0(v98);
            return Some(128);
        }
        128 => {
            l.result2 = 0_i64;
            l.v99 = 0_i64;
            // *(int32_t *)v99 = (int32_t)v74;
            // *(int64_t *)(v99 + 8) = 0;
            // *(int64_t *)(v99 + 16) = v71;
            // *v96 = v97 + 1;
            l._ret = l.result2;
            return None;
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if (l.v54 != 0_i64) { 131 } else { 134 });
        }
        131 => {
            l.v100 = l.v54;
            l.v101 = 0_i64;
            // *v100 = v101;
            return Some(if (l.v101 == 0_i64) { 132 } else { 133 });
        }
        132 => {
            // function_115d5f0(v54);
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(118);
        }
        135 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x115f980 | size=1464B | source=crates/kr-ui/src/image.rs:1252
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:1250 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_115f980(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = Locals115F980 {
        a1,
        a2,
        a3,
        mem: Vec::new(),
        mem2: Vec::new(),
        result: 0_i64,
        result2: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i128,
        v2: 0_i128,
        v20: 0_i128,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i128,
        v29: 0_i32,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i32,
        v4: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i32,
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
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i32,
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
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_115f980_part0(&mut l, _pc),
            1 => sub_115f980_part1(&mut l, _pc),
            2 => sub_115f980_part2(&mut l, _pc),
            3 => sub_115f980_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x12efbf0 | size=481B | source=crates/kr-ui/src/image.rs:1351
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_12efbf0(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: bool = false;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: bool = false;
    let mut v22: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i32 = 0_i32;
    let mut v5: i64 = 0_i64;
    let mut v6: bool = false;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11abf50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e1080 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = a1;
                v4 = ((a1.wrapping_add(8_i64)) as i32);
                v5 = (v3.wrapping_add(2_i64));
                _pc = if (_InterlockedCompareExchange(&[(v3.wrapping_add(4_i64)), 1_i64, 0_i64]) != 0_i64) { 1 } else { 9 };
            }
            1 => {
                v14 = v3;
                v15 = a2;
                let _ = sub_220730(&[(0_i64.wrapping_add(2_i64))]);
                a2 = v15;
                v3 = v14;
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 2 } else { 8 };
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v6 = (0_i64 != 0_i64);
                _pc = if ((v3.wrapping_add(20_i64)) == 0_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 17;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = ((v22.wrapping_add(0_i64)), v5);
                let _ = ((((v22.wrapping_add(1_i64)) as u8) as i64), (v6 as i64));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                _pc = 13;
            }
            9 => {
                _pc = if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 3;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v16 = v3;
                v17 = a2;
                v18 = (sub_220540(&[]) != 0_i64);
                a2 = v17;
                v3 = v16;
                v6 = ((if (v18 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = if ((v16.wrapping_add(20_i64)) != 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 7;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = (((v22.wrapping_add(6_i64)).wrapping_add(4_i64)), (a2.wrapping_add(6_i64)));
                v7 = (a2 as i128);
                v8 = ((a2.wrapping_add(1_i64)) as i128);
                let _ = (((v22.wrapping_add(4_i64)).wrapping_add(4_i64)), (a2.wrapping_add(2_i64)));
                let _ = (((v22.wrapping_add(2_i64)).wrapping_add(4_i64)), (v8 as i64));
                let _ = ((v22.wrapping_add(4_i64)), (v7 as i64));
                v9 = (v3.wrapping_add(5_i64));
                _pc = if (v9 == (v3.wrapping_add(3_i64))) { 18 } else { 19 };
            }
            18 => {
                v13 = v3;
                let _ = sub_1e1080(&[(0_i64.wrapping_add(3_i64)), a2]);
                v3 = v13;
                _pc = 19;
            }
            19 => {
                v10 = (v3.wrapping_add(4_i64));
                v11 = (v9.wrapping_shl((6_i64 as u32)));
                let _ = ((v10.wrapping_add(v11)), (v4 as i64));
                let _ = qmemcpy(&[(v10.wrapping_add((v11.wrapping_add(4_i64)))), v22, 60_i64]);
                let _ = ((v3.wrapping_add(5_i64)), (v9.wrapping_add(1_i64)));
                _pc = if ((!((v6 as i64) != 0_i64)) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 20 } else { 23 };
            }
            20 => {
                v20 = v3;
                v21 = (sub_220540(&[]) != 0_i64);
                v3 = v20;
                _pc = if (!((v21 as i64) != 0_i64)) { 21 } else { 22 };
            }
            21 => {
                let _ = ((v20.wrapping_add(20_i64)), 1_i64);
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                result = _InterlockedExchange(&[v5, 0_i64]);
                _pc = if (result == 2_i64) { 24 } else { 28 };
            }
            24 => {
                v19 = v3;
                result = syscall(&[0_i64, v5, 129_i64, 1_i64]);
                v3 = v19;
                _pc = if (_InterlockedDecrement64(&[v19]) == 0_i64) { 25 } else { 27 };
            }
            25 => {
                return sub_11abf50(&[0_i64]);
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 32;
            }
            28 => {
                _pc = if (_InterlockedDecrement64(&[v3]) == 0_i64) { 29 } else { 31 };
            }
            29 => {
                return sub_11abf50(&[0_i64]);
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                return result;
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x12ee330 | size=2593B | source=crates/kr-ui/src/image.rs:1357
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12ee330(a1: i64, a2: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut size: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: i64 = 0_i64;
    let mut v104: i128 = 0_i128;
    let mut v105: i128 = 0_i128;
    let mut v106: i128 = 0_i128;
    let mut v107: i64 = 0_i64;
    let mut v108: i64 = 0_i64;
    let mut v109: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v110: i64 = 0_i64;
    let mut v111: u16 = 0_u16;
    let mut v112: bool = false;
    let mut v113: i64 = 0_i64;
    let mut v114: i128 = 0_i128;
    let mut v115: i128 = 0_i128;
    let mut v116: i64 = 0_i64;
    let mut v117: i64 = 0_i64;
    let mut v118: i64 = 0_i64;
    let mut v119: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v120: i64 = 0_i64;
    let mut v121: i64 = 0_i64;
    let mut v122: i64 = 0_i64;
    let mut v123: i64 = 0_i64;
    let mut v124: i64 = 0_i64;
    let mut v125: i64 = 0_i64;
    let mut v126: i64 = 0_i64;
    let mut v127: i64 = 0_i64;
    let mut v128: i64 = 0_i64;
    let mut v129: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v130: i64 = 0_i64;
    let mut v131: i64 = 0_i64;
    let mut v132: i128 = 0_i128;
    let mut v133: i128 = 0_i128;
    let mut v134: i128 = 0_i128;
    let mut v135: i64 = 0_i64;
    let mut v136: i128 = 0_i128;
    let mut v137: i64 = 0_i64;
    let mut v138: i128 = 0_i128;
    let mut v139: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v140: i64 = 0_i64;
    let mut v141: i64 = 0_i64;
    let mut v142: i64 = 0_i64;
    let mut v143: i64 = 0_i64;
    let mut v144: i64 = 0_i64;
    let mut v145: i64 = 0_i64;
    let mut v146: u32 = 0_u32;
    let mut v147: u16 = 0_u16;
    let mut v148: i64 = 0_i64;
    let mut v149: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v150: i64 = 0_i64;
    let mut v151: i64 = 0_i64;
    let mut v152: i64 = 0_i64;
    let mut v153: i64 = 0_i64;
    let mut v154: i64 = 0_i64;
    let mut v155: i64 = 0_i64;
    let mut v156: i32 = 0_i32;
    let mut v157: i128 = 0_i128;
    let mut v158: i64 = 0_i64;
    let mut v159: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v160: i64 = 0_i64;
    let mut v161: i64 = 0_i64;
    let mut v162: i64 = 0_i64;
    let mut v163: i64 = 0_i64;
    let mut v164: i64 = 0_i64;
    let mut v165: i64 = 0_i64;
    let mut v166: i64 = 0_i64;
    let mut v167: i64 = 0_i64;
    let mut v168: i64 = 0_i64;
    let mut v169: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v170: i64 = 0_i64;
    let mut v171: i64 = 0_i64;
    let mut v172: i64 = 0_i64;
    let mut v173: i64 = 0_i64;
    let mut v174: i64 = 0_i64;
    let mut v175: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i8 = 0_i8;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i8 = 0_i8;
    let mut v38: i128 = 0_i128;
    let mut v39: i64 = 0_i64;
    let mut v4: i32 = 0_i32;
    let mut v40: i64 = 0_i64;
    let mut v41: i128 = 0_i128;
    let mut v42: i64 = 0_i64;
    let mut v43: i32 = 0_i32;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i128 = 0_i128;
    let mut v62: i64 = 0_i64;
    let mut v63: i128 = 0_i128;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i128 = 0_i128;
    let mut v68: i64 = 0_i64;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v82: i128 = 0_i128;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i128 = 0_i128;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i128 = 0_i128;
    let mut v98: i128 = 0_i128;
    let mut v99: i128 = 0_i128;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12ee4cd,
        Lab12ee600,
        Lab12ee513,
        Lab12ee687,
        Lab12ee6ac,
        Lab12eea77,
        Lab12ee72f,
        Lab12eea33,
        Lab12eea26,
        Lab12ee8d1,
        Lab12eeaf9,
        Lab12eec92,
        Lab12eecb0,
        Lab12eeb08,
        Lab12eebb5,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = 0_i64;
                v2 = (0_i64 as i8);
                if ((v2 as i64) != 0_i64) {
                    if ((v2 as i64) == 3_i64) {
                        // unsigned char v3 = *(char *)(a1 + 201);
                        v4 = (0_i64 as i32);
                        return 0_i64;
                    }
                    panic!("runtime panic");
                    panic!("allocation failed");
                    panic!("runtime panic");
                }
                v6 = (a1.wrapping_add(8_i64));
                v7 = 0_i64;
                v8 = 0_i64;
                v9 = (a1.wrapping_add(32_i64));
                v10 = 0_i64;
                v11 = (a1.wrapping_add(40_i64));
                v12 = 0_i64;
                // *(int64_t *)(a1 + 88) = v7;
                // *(int64_t *)(a1 + 96) = v8;
                // *(int64_t *)(a1 + 104) = v10;
                // *(int64_t *)(a1 + 112) = v12;
                v13 = (a1.wrapping_add(201_i64));
                // *v13 = 0;
                v14 = (a1.wrapping_add(56_i64));
                v16 = 0_i64;
                v18 = 0_i64;
                v19 = v14;
                // *v19 = v7;
                v20 = (a1.wrapping_add(64_i64));
                // *v20 = v8;
                v21 = (a1.wrapping_add(72_i64));
                // *v21 = v10;
                v22 = (a1.wrapping_add(80_i64));
                // *v22 = v12;
                if (v12 == 0_i64) {
                    v37 = (0_i64 as i8);
                    v36 = (a1.wrapping_add(200_i64));
                    // *v36 = v37;
                    if ((v37 as i64) == 0_i64) {
                        { _block = CfgBlock::Lab12ee4cd; continue; }
                    } else {
                        v38 = (0_i64 as i128);
                        v39 = (a1.wrapping_add(208_i64));
                        // __asm_movups_92(*(int128_t *)v39, v38);
                        // *(char *)(a1 + 224) = 0;
                        // function_5ea650((int64_t *)&v31, v39);
                        v40 = (v31 as i64);
                        if (v40 != -2_i64) {
                            v41 = (v35 as i128);
                            v42 = 0_i64;
                            if (v40 == -1_i64) {
                                { _block = CfgBlock::Lab12ee4cd; continue; }
                            } else {
                                v31 = (v40 as i128);
                                // __asm_movups_92(v41, __asm_movaps_93((int128_t)v42));
                                // function_12eee50(&v30, (int64_t *)&v31);
                                v34 = ({ let _d = 65536_i64; if _d == 0 { 0_i64 } else { (v43 as i64).wrapping_rem(_d) } });
                                v28 = v16;
                                v23 = v30;
                                v24 = v18;
                                v26 = 0_i64;
                                { _block = CfgBlock::Lab12eea33; continue; }
                            }
                        } else {
                            // *v13 = 3;
                            v27 = 0_i64;
                            { _block = CfgBlock::Lab12eea77; continue; }
                        }
                    }
                } else {
                    // *(char *)(a1 + 200) = 0;
                    v44 = 0_i64;
                    v32 = 0_i64;
                    v33 = 0_i64;
                    v25 = v44;
                    if (v44 != 0_i64) {
                        { _block = CfgBlock::Lab12ee600; continue; }
                    } else {
                        { _block = CfgBlock::Lab12ee513; continue; }
                    }
                }
                _block = CfgBlock::Lab12ee4cd;
                continue;
            }
            CfgBlock::Lab12ee4cd => {
                v45 = 0_i64;
                v33 = 0_i64;
                v25 = v45;
                if (v45 != 0_i64) {
                    { _block = CfgBlock::Lab12ee600; continue; }
                } else {
                    v32 = 0_i64;
                    v48 = 0_i64;
                    v47 = 8_i64;
                    v46 = 0_i64;
                    if (0_i64 != 1_i64) {
                        { _block = CfgBlock::Lab12ee513; continue; }
                    } else {
                        { _block = CfgBlock::Lab12ee6ac; continue; }
                    }
                }
                _block = CfgBlock::Lab12ee600;
                continue;
            }
            CfgBlock::Lab12ee600 => {
                v49 = 0_i64;
                size = 0_i64;
                mem = vec![0u8; (size as usize).min(65536)];
                if mem.is_empty() {
                    panic!("allocation failed");
                    panic!("runtime panic");
                }
                v50 = (mem.len() as i64);
                v51 = 0_i64;
                if (v25 != 1_i64) {
                    v52 = (v49.wrapping_add(72_i64));
                    v53 = (v50.wrapping_add(56_i64));
                    v54 = (0_i64 as i128);
                    v55 = (0_i64 as i128);
                    // __asm_movups_92(*(int128_t *)(v53 - 56), v54);
                    // __asm_movups_92(*(int128_t *)(v53 - 40), v55);
                    v56 = (0_i64 as i128);
                    v57 = (0_i64 as i128);
                    // __asm_movups_92(*(int128_t *)(v53 - 24), v56);
                    // __asm_movups_92(*(int128_t *)(v53 - 8), v57);
                    v58 = 2_i64;
                    v59 = v58;
                    // v52 += 80;
                    // v53 += 64;
                    while (0_i64 != v58) {
                        v54 = (0_i64 as i128);
                        v55 = (0_i64 as i128);
                        // __asm_movups_92(*(int128_t *)(v53 - 56), v54);
                        // __asm_movups_92(*(int128_t *)(v53 - 40), v55);
                        v56 = (0_i64 as i128);
                        v57 = (0_i64 as i128);
                        // __asm_movups_92(*(int128_t *)(v53 - 24), v56);
                        // __asm_movups_92(*(int128_t *)(v53 - 8), v57);
                        v58 = (v59.wrapping_add(2_i64));
                        v59 = v58;
                        // v52 += 80;
                        // v53 += 64;
                    }
                    v51 = v58;
                    v48 = v33;
                    v47 = v50;
                    v46 = v25;
                    if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { v25.wrapping_rem(_d) } }) == 0_i64) {
                        { _block = CfgBlock::Lab12ee6ac; continue; }
                    } else {
                        { _block = CfgBlock::Lab12ee687; continue; }
                    }
                } else {
                    { _block = CfgBlock::Lab12ee687; continue; }
                }
                _block = CfgBlock::Lab12ee513;
                continue;
            }
            CfgBlock::Lab12ee513 => {
                if (0_i64 == 0_i64) {
                    v62 = 0_i64;
                    v33 = v32;
                    v25 = v62;
                    v48 = v32;
                    v47 = 8_i64;
                    v46 = 0_i64;
                    if (v62 == 0_i64) {
                        { _block = CfgBlock::Lab12ee6ac; continue; }
                    } else {
                        { _block = CfgBlock::Lab12ee600; continue; }
                    }
                } else {
                    v63 = (0_i64 as i128);
                    // __asm_movups_92(*(int128_t *)(a1 + (int64_t)&g207), v63);
                    // *(char *)(a1 + (int64_t)&g224) = 0;
                    v64 = (a1.wrapping_add(208_i64));
                    v65 = 0_i64;
                    v66 = (v31 as i64);
                    if (v66 != -2_i64) {
                        v67 = (0_i64 as i128);
                        v68 = 0_i64;
                        v69 = (0_i64 as i128);
                        // function_9019a0(v64);
                        if (v66 == -1_i64) {
                            // *(int64_t *)(v16 + 16) = v68;
                            // __asm_movups_92(*(int128_t *)&v15, __asm_movaps_93(v69));
                            v34 = 200_i64;
                            v28 = a2;
                            v23 = -1_i64;
                            v24 = v18;
                            v26 = 0_i64;
                        } else {
                            v70 = (0_i64 as i128);
                            v71 = 0_i64;
                            v31 = (0_i64 as i128);
                            // __asm_movups_92(*(int128_t *)&v15, v70);
                            // *(int64_t *)(v16 + 16) = v71;
                            // __asm_movups_92(*(int128_t *)&v29, __asm_movups(v61));
                            v34 = 200_i64;
                            v28 = a2;
                            v23 = v66;
                            v24 = v18;
                            v26 = 0_i64;
                        }
                        { _block = CfgBlock::Lab12eea33; continue; }
                    } else {
                        v60 = 0_i64;
                        { _block = CfgBlock::Lab12ee72f; continue; }
                    }
                }
                _block = CfgBlock::Lab12ee687;
                continue;
            }
            CfgBlock::Lab12ee687 => {
                v72 = 0_i64;
                v73 = (0_i64 as i128);
                v74 = (0_i64 as i128);
                v75 = 0_i64;
                // __asm_movups_92(*(int128_t *)v75, v73);
                // __asm_movups_92(*(int128_t *)(v75 + 16), v74);
                v48 = v33;
                v47 = v50;
                v46 = v25;
                { _block = CfgBlock::Lab12ee6ac; continue; }
                _block = CfgBlock::Lab12ee6ac;
                continue;
            }
            CfgBlock::Lab12ee6ac => {
                v76 = (a1.wrapping_add(120_i64));
                // *v76 = v46;
                v77 = (a1.wrapping_add(128_i64));
                // *v77 = v47;
                // *(int64_t *)(a1 + 136) = v46;
                v78 = v14;
                v79 = (0_i64 as i128);
                v80 = (a1.wrapping_add(208_i64));
                v81 = v80;
                // *v81 = -1;
                v82 = (0_i64 as i128);
                v83 = (a1.wrapping_add(232_i64));
                // __asm_movups_92(*v83, v82);
                // *(int64_t *)(a1 + 248) = 0x101010101010101;
                v84 = (a1.wrapping_add(256_i64));
                // __asm_movups_92(*(int128_t *)v84, v79);
                // *(int64_t *)(a1 + 272) = v47;
                v85 = (a1.wrapping_add(280_i64));
                // *(int64_t *)v85 = v46;
                // *(char *)(a1 + 312) = 0;
                v60 = 0_i64;
                if ((v86 as i64) != -2_i64) {
                    v95 = (a1.wrapping_add(192_i64));
                    v96 = v95;
                    v97 = (0_i64 as i128);
                    v98 = (0_i64 as i128);
                    v99 = (0_i64 as i128);
                    v94 = (a1.wrapping_add(176_i64));
                    // __asm_movups_92(*v94, v99);
                    v100 = (a1.wrapping_add(160_i64));
                    // __asm_movups_92(*v100, v98);
                    v101 = (a1.wrapping_add(144_i64));
                    v102 = v101;
                    // __asm_movups_92(*v102, v97);
                    // function_132c610(v80);
                    v92 = 0_i64;
                    if (v92 == -1_i64) {
                        v103 = 0_i64;
                        // *(int64_t *)(v16 + 16) = v103;
                        v104 = (0_i64 as i128);
                        v105 = (0_i64 as i128);
                        v106 = (0_i64 as i128);
                        // __asm_movups_92(v106, v105);
                        v107 = 0_i64;
                        v109 = v108;
                        v110 = 0_i64;
                        v91 = v107;
                        v90 = a2;
                        v87 = -1_i64;
                        v88 = v109;
                        v34 = v107;
                        v28 = a2;
                        v23 = -1_i64;
                        v24 = v109;
                        v26 = 0_i64;
                        if (v110 != 0_i64) {
                            { _block = CfgBlock::Lab12eea26; continue; }
                        } else {
                            { _block = CfgBlock::Lab12eea33; continue; }
                        }
                    } else {
                        v111 = (0_i64 as u16);
                        v93 = (v111 as i64);
                        if ((v111 as i64) != 200_i64) {
                            v112 = ((0_i64 | 0_i64) != 0_i64);
                            v89 = 0_i64;
                            if (0_i64 != 0_i64) {
                                v113 = 0_i64;
                                v114 = (0_i64 as i128);
                                v115 = (0_i64 as i128);
                                v116 = 0_i64;
                                // __asm_movaps(v115);
                                v31 = (0_i64 as i128);
                                v117 = 0_i64;
                                v118 = 0_i64;
                                if ((v31 as i64) != 0_i64) {
                                    // free(v35);
                                    v118 = 0_i64;
                                }
                                v119 = v118;
                                if (v120 != 0_i64) {
                                    v121 = (v116.wrapping_add(32_i64));
                                    v122 = v118;
                                    if (0_i64 != 0_i64) {
                                        // free((int64_t *)*(int64_t *)(v121 - 24));
                                        v122 = 0_i64;
                                    }
                                    v123 = v122;
                                    if (0_i64 != 0_i64) {
                                        // free((int64_t *)*(int64_t *)v121);
                                        v123 = 0_i64;
                                    }
                                    v124 = v123;
                                    v126 = (v125.wrapping_sub(1_i64));
                                    v127 = (v121.wrapping_add(48_i64));
                                    v125 = v126;
                                    v119 = v124;
                                    while (v126 != 0_i64) {
                                        v121 = v127;
                                        v122 = v124;
                                        if (0_i64 != 0_i64) {
                                            // free((int64_t *)*(int64_t *)(v121 - 24));
                                            v122 = 0_i64;
                                        }
                                        v123 = v122;
                                        if (0_i64 != 0_i64) {
                                            // free((int64_t *)*(int64_t *)v121);
                                            v123 = 0_i64;
                                        }
                                        v124 = v123;
                                        v126 = (v125.wrapping_sub(1_i64));
                                        v127 = (v121.wrapping_add(48_i64));
                                        v125 = v126;
                                        v119 = v124;
                                    }
                                }
                                v128 = v119;
                                if ((v61 as i64) != 0_i64) {
                                    // free((int64_t *)v116);
                                    v128 = 0_i64;
                                }
                                v129 = 0_i64;
                                v130 = 0_i64;
                                v131 = v48;
                                v91 = v130;
                                v90 = v129;
                                v87 = -1_i64;
                                v88 = v131;
                                v34 = v130;
                                v28 = v129;
                                v23 = -1_i64;
                                v24 = v131;
                                v26 = 0_i64;
                                if (0_i64 == 0_i64) {
                                    { _block = CfgBlock::Lab12eea33; continue; }
                                } else {
                                    { _block = CfgBlock::Lab12eea26; continue; }
                                }
                            } else {
                                { _block = CfgBlock::Lab12ee8d1; continue; }
                            }
                        } else {
                            v89 = v93;
                            if (0_i64 != 1_i64) {
                                { _block = CfgBlock::Lab12ee8d1; continue; }
                            } else {
                                // *(int64_t *)v84 = *v96;
                                v132 = (0_i64 as i128);
                                v133 = (0_i64 as i128);
                                v134 = (0_i64 as i128);
                                v135 = (a1.wrapping_add(240_i64));
                                // __asm_movups_92(*v135, v134);
                                // __asm_movups_92(*(int128_t *)(a1 + 224), v133);
                                // __asm_movups_92(*(int128_t *)v80, v132);
                                v136 = (0_i64 as i128);
                                v137 = (a1.wrapping_add(216_i64));
                                v138 = (0_i64 as i128);
                                v139 = (a1.wrapping_add(264_i64));
                                // __asm_movups_92(*(int128_t *)v139, v136);
                                // __asm_movups_92(*(int128_t *)v85, v138);
                                // *(char *)(a1 + 296) = 0;
                                v140 = v48;
                                // function_12e71c0(v139);
                                v141 = 0_i64;
                                v142 = 0_i64;
                                v31 = (0_i64 as i128);
                                v143 = 0_i64;
                                // __asm_movups_92(*(int128_t *)&v15, __asm_movaps_93(0));
                                // *(int64_t *)(v16 + 16) = v143;
                                // __asm_movups_92(*(int128_t *)&v29, __asm_movups(*v135));
                                v91 = v141;
                                v90 = v93;
                                v87 = v142;
                                v88 = v140;
                                v34 = v141;
                                v28 = v93;
                                v23 = v142;
                                v24 = v140;
                                v26 = 0_i64;
                                if (0_i64 != 0_i64) {
                                    { _block = CfgBlock::Lab12eea26; continue; }
                                } else {
                                    { _block = CfgBlock::Lab12eea33; continue; }
                                }
                            }
                        }
                    }
                } else {
                    { _block = CfgBlock::Lab12ee72f; continue; }
                }
                _block = CfgBlock::Lab12eea77;
                continue;
            }
            CfgBlock::Lab12eea77 => {
                // *v1 = 3;
                return 0_i64;
                _block = CfgBlock::Lab12ee72f;
                continue;
            }
            CfgBlock::Lab12ee72f => {
                // *v13 = (char)v60;
                v27 = v60;
                { _block = CfgBlock::Lab12eea77; continue; }
                _block = CfgBlock::Lab12eea33;
                continue;
            }
            CfgBlock::Lab12eea33 => {
                v144 = 0_i64;
                v145 = 0_i64;
                v146 = (0_i64 as u32);
                v147 = (0_i64 as u16);
                // *v13 = 1;
                v27 = (v147 as i64);
                if (v23 != -2_i64) {
                    v150 = 0_i64;
                    v151 = 0_i64;
                    // function_12ee230(v14);
                    v152 = (a1.wrapping_add(48_i64));
                    v153 = 0_i64;
                    v154 = (v153.wrapping_add(16_i64));
                    v155 = v154;
                    v156 = (0_i64 as i32);
                    // *v155 = v156 == 0 ? 1 : v156;
                    if ((v156 as i64) != 0_i64) {
                        // function_220730(v154, v154);
                        v148 = v154;
                        v149 = v154;
                        if (0_i64 == 0_i64) {
                            { _block = CfgBlock::Lab12eeaf9; continue; }
                        } else {
                            { _block = CfgBlock::Lab12eec92; continue; }
                        }
                    } else {
                        v148 = v14;
                        v149 = v14;
                        if (0_i64 != 0_i64) {
                            { _block = CfgBlock::Lab12eec92; continue; }
                        } else {
                            { _block = CfgBlock::Lab12eeaf9; continue; }
                        }
                    }
                } else {
                    { _block = CfgBlock::Lab12eea77; continue; }
                }
                _block = CfgBlock::Lab12eea26;
                continue;
            }
            CfgBlock::Lab12eea26 => {
                // free((int64_t *)*v77);
                v34 = v91;
                v28 = v90;
                v23 = v87;
                v24 = v88;
                v26 = 0_i64;
                { _block = CfgBlock::Lab12eea33; continue; }
                _block = CfgBlock::Lab12ee8d1;
                continue;
            }
            CfgBlock::Lab12ee8d1 => {
                v157 = (0_i64 as i128);
                v31 = (0_i64 as i128);
                v158 = 0_i64;
                // __asm_movups_92(*(int128_t *)&v15, v157);
                // *(int64_t *)(v16 + 16) = v158;
                // __asm_movups_92(*(int128_t *)&v29, __asm_movups(*v94));
                v159 = v48;
                v91 = v93;
                v90 = v89;
                v87 = v92;
                v88 = v159;
                v34 = v93;
                v28 = v89;
                v23 = v92;
                v24 = v159;
                v26 = 0_i64;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab12eea26; continue; }
                } else {
                    { _block = CfgBlock::Lab12eea33; continue; }
                }
                _block = CfgBlock::Lab12eeaf9;
                continue;
            }
            CfgBlock::Lab12eeaf9 => {
                v160 = 0_i64;
                v161 = v148;
                v162 = 0_i64;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab12eecb0; continue; }
                } else {
                    { _block = CfgBlock::Lab12eeb08; continue; }
                }
                _block = CfgBlock::Lab12eec92;
                continue;
            }
            CfgBlock::Lab12eec92 => {
                v163 = 0_i64;
                v160 = v163;
                v161 = v149;
                v162 = v163;
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab12eeb08; continue; }
                } else {
                    { _block = CfgBlock::Lab12eecb0; continue; }
                }
                _block = CfgBlock::Lab12eecb0;
                continue;
            }
            CfgBlock::Lab12eecb0 => {
                v30 = v154;
                v15 = 0_i64;
                panic!("runtime panic");
                // syscall(SYS_getegid32);
                // free((int64_t *)*v6);
                { _block = CfgBlock::Lab12eebb5; continue; }
                _block = CfgBlock::Lab12eeb08;
                continue;
            }
            CfgBlock::Lab12eeb08 => {
                v171 = (v153.wrapping_add(40_i64));
                v172 = 0_i64;
                v173 = (v153.wrapping_add(24_i64));
                v174 = v161;
                if (v172 == 0_i64) {
                    // function_1e1080(v173, v154);
                    v174 = v173;
                }
                v175 = 0_i64;
                // *(int32_t *)v175 = *(int32_t *)(a1 + (int64_t)&g225);
                // *(int64_t *)(v175 + 8) = v23;
                // *(int64_t *)(v175 + 32) = *(int64_t *)(v16 + 16);
                // __asm_movups_92(*(int128_t *)(v175 + 16), __asm_movaps_93((int128_t)v150));
                // __asm_movups_92(*(int128_t *)(v175 + 40), __asm_movaps_93((int128_t)v151));
                // *(int16_t *)(v175 + 56) = (int16_t)v34;
                // *(int16_t *)(v175 + 62) = v147;
                // *(int32_t *)(v175 + 58) = v146;
                // *v171 = v172 + 1;
                if (v160 == 0_i64) {
                    if (0_i64 != 0_i64) {
                        if (0_i64 == 0_i64) {
                            // *(char *)(v153 + 20) = 1;
                        }
                    }
                }
                // *v155 = 0;
                if (0_i64 == 2_i64) {
                    // syscall(SYS_getegid32);
                    // free((int64_t *)*v6);
                    { _block = CfgBlock::Lab12eebb5; continue; }
                } else {
                    if (v174 == 0_i64) {
                        { _block = CfgBlock::Lab12eebb5; continue; }
                    } else {
                        // free((int64_t *)*v6);
                        { _block = CfgBlock::Lab12eebb5; continue; }
                    }
                }
                _block = CfgBlock::Lab12eebb5;
                continue;
            }
            CfgBlock::Lab12eebb5 => {
                v164 = 0_i64;
                v165 = 0_i64;
                if (v165 != 0_i64) {
                    v166 = v165;
                    v167 = (v164.wrapping_add(24_i64));
                    if (0_i64 != 0_i64) {
                        // free((int64_t *)*(int64_t *)v167);
                    }
                    // v166--;
                    v168 = (v167.wrapping_add(40_i64));
                    while (v166 != 0_i64) {
                        v167 = v168;
                        if (0_i64 != 0_i64) {
                            // free((int64_t *)*(int64_t *)v167);
                        }
                        // v166--;
                        v168 = (v167.wrapping_add(40_i64));
                    }
                }
                if (0_i64 != 0_i64) {
                    // free((int64_t *)v164);
                }
                v169 = 0_i64;
                v170 = 0_i64;
                // *v169 = v170;
                if (v170 == 0_i64) {
                    // function_11abf50(*v152);
                }
                // *v1 = 1;
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}

// evidence=native-exact | addr=0x11cd8b0 | size=16671B | source=crates/kr-ui/src/image.rs:1362 | panic_locs=13
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:292 | confidence=high
pub fn sub_11cd8b0() {
    todo!()
}

// evidence=native-exact | addr=0x1135f40 | size=1938B | source=crates/kr-ui/src/image.rs:1470 | panic_locs=1
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:1470 | confidence=high
pub fn sub_1135f40() {
    todo!()
}

// evidence=native-exact | addr=0x11368a0 | size=179B | source=crates/kr-ui/src/image.rs:1518 | panic_locs=1
pub fn sub_11368a0() {
    todo!()
}

// evidence=ida-hexrays | addr=0x1304840 | size=231B | source=crates/kr-ui/src/image.rs:1518
pub fn sub_1304840(a1: i64) -> i64 {
    #[allow(non_snake_case)]
    let sub_172700 = || -> ! { panic!("RefCell already mutably borrowed") };
    let p = a1 as usize as *mut u64;
    unsafe {
        let v1 = core::ptr::read_unaligned(p.add(35));
        if v1 >= 0x7FFF_FFFF_FFFF_FFFF_u64 {
            sub_172700();
        }
        let v2 = core::ptr::read_unaligned(p.add(22)) as i64;
        let v3 = core::ptr::read_unaligned(p.add(6)) as i64;
        let v4 = core::ptr::read_unaligned(p.add(9)) as i64;
        let v5 = core::ptr::read_unaligned(p.add(50)) as i64;
        core::ptr::write_unaligned(p.add(35), v1.wrapping_add(1));
        let mut v6 = core::ptr::read_unaligned(p.add(36)) as usize as *const u8;
        let mut v7 = core::ptr::read_unaligned(p.add(39)) as i64;
        let mut v8 = v6.add(16);
        let load_mask = |ptr: *const u8| -> u16 {
            let mut m = 0_u16;
            for bit in 0..16_usize {
                if (*ptr.add(bit) & 0x80) != 0 {
                    m |= 1_u16 << bit;
                }
            }
            !m
        };
        let mut r14 = load_mask(v6);
        let mut v10: i64 = 0;
        loop {
            if r14 == 0 {
                if v7 == 0 {
                    break;
                }
                loop {
                    let m = load_mask(v8);
                    v6 = (v6 as *const [u8; 16]).wrapping_sub(32) as *const u8;
                    v8 = v8.add(16);
                    r14 = m;
                    if r14 != 0 {
                        break;
                    }
                }
            }
            let r15 = r14.trailing_zeros() as usize;
            let base_m1 = (v6 as *const [u8; 16]).wrapping_sub(1) as *const u8;
            let val_ptr = base_m1.wrapping_sub(32 * r15) as *const u32;
            if core::ptr::read_unaligned(val_ptr) < 6 {
                v10 = v10.wrapping_add(1);
            }
            v7 = v7.wrapping_sub(1);
            r14 &= r14.wrapping_sub(1);
        }
        core::ptr::write_unaligned(p.add(35), v1);
        v10.wrapping_add(v4)
            .wrapping_add(v5)
            .wrapping_add(v2)
            .wrapping_add(v3)
    }
}

// evidence=native-exact | addr=0x11366e0 | size=445B | source=crates/kr-ui/src/image.rs:1522 | panic_locs=1
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:1522 | confidence=high
pub fn sub_11366e0() {
    todo!()
}

// evidence=native-exact | addr=0x11aba70 | size=1117B | source=crates/kr-ui/src/image.rs:1550 | panic_locs=2
// attributed_module=kr_ui::image | attr_crate=kr-ui | attr_source=crates/kr-ui/src/image.rs:275 | confidence=high
pub fn sub_11aba70() {
    todo!()
}

// evidence=native-neighbor | addr=0x115c750 | size=946B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_115c750() {
    todo!()
}

// evidence=ida-hexrays | addr=0x115d300 | size=101B | source=crates/kr-ui/src/image.rs:?
pub unsafe fn sub_115d300(a1: *mut u64, a2: usize, a3: *const u8) -> *mut u8 {
    use std::alloc::{alloc, handle_alloc_error, Layout};
    const NUDGE_PATH: &[u8; 29] = b"./img/frvr-ui/nudge-image.png";
    if a2 != 0 {
        let cb: unsafe extern "C" fn(*mut u64, usize, *const u8, usize) -> *mut u8 =
            core::ptr::read_unaligned(a3.add(40) as *const _);
        return cb(a1, a2, NUDGE_PATH.as_ptr(), NUDGE_PATH.len());
    }
    let layout = Layout::from_size_align(NUDGE_PATH.len(), 1).expect("capacity overflow");
    let ptr = alloc(layout);
    if ptr.is_null() {
        handle_alloc_error(layout);
    }
    core::ptr::copy_nonoverlapping(NUDGE_PATH.as_ptr(), ptr, NUDGE_PATH.len());
    *a1 = NUDGE_PATH.len() as u64;
    *a1.add(1) = ptr as usize as u64;
    *a1.add(2) = NUDGE_PATH.len() as u64;
    ptr
}

// evidence=ida-hexrays | addr=0x115d370 | size=635B | source=crates/kr-ui/src/image.rs:?
pub unsafe fn sub_115d370(a1: *const u64, a2: *const u8, a3: usize) -> *const u8 {
    extern "C" {
        fn bcmp(
            s1: *const core::ffi::c_void,
            s2: *const core::ffi::c_void,
            n: usize,
        ) -> i32;
    }
    if *a1.add(3) == 0 {
        return core::ptr::null();
    }
    let folded_mul = |x: u64, y: u64| -> u64 {
        let p = (x as u128).wrapping_mul(y as u128);
        (p as u64) ^ ((p >> 64) as u64)
    };
    let v4: u64;
    let v12: u64;
    if a3 > 0x10 {
        let mut v7: u64 = 0x243F6A8885A308D3_u64;
        let mut v5: u64 = 0x13198A2E03707344_u64;
        let mut v9 = a2 as *const u64;
        if (a3 - 17) >> 4 != 0 {
            let mut v8 = (((a3 - 17) >> 4) + 1) & !1_usize;
            while v8 != 0 {
                let w0 = core::ptr::read_unaligned(v9);
                let w1 = core::ptr::read_unaligned(v9.add(1));
                v7 = folded_mul(w0 ^ v7, w1 ^ 0xA4093822299F31D0_u64);
                let w2 = core::ptr::read_unaligned(v9.add(2));
                let w3 = core::ptr::read_unaligned(v9.add(3));
                v9 = v9.add(4);
                v5 = folded_mul(w2 ^ v5, w3 ^ 0xA4093822299F31D0_u64);
                v8 -= 2;
            }
            if ((a3.wrapping_sub(17)) & 0x10) == 0 {
                let w0 = core::ptr::read_unaligned(v9);
                let w1 = core::ptr::read_unaligned(v9.add(1));
                let v13 = folded_mul(w0 ^ v7, w1 ^ 0xA4093822299F31D0_u64);
                v7 = v5;
                v5 = v13;
            }
        } else {
            let w0 = core::ptr::read_unaligned(v9);
            let w1 = core::ptr::read_unaligned(v9.add(1));
            let v13 = folded_mul(w0 ^ v7, w1 ^ 0xA4093822299F31D0_u64);
            v7 = v5;
            v5 = v13;
        }
        v4 = core::ptr::read_unaligned(a2.add(a3 - 16) as *const u64) ^ v7;
        v12 = core::ptr::read_unaligned(a2.add(a3 - 8) as *const u64) ^ v5;
    } else if a3 > 7 {
        v4 = core::ptr::read_unaligned(a2 as *const u64) ^ 0x243F6A8885A308D3_u64;
        v12 = core::ptr::read_unaligned(a2.add(a3 - 8) as *const u64) ^ 0x13198A2E03707344_u64;
    } else if a3 <= 3 {
        if a3 != 0 {
            v4 = (*a2 as u64) ^ 0x243F6A8885A308D3_u64;
            let mid = *a2.add(a3 >> 1) as u64;
            let last = *a2.add(a3 - 1) as u64;
            v12 = (mid | (last << 8)) ^ 0x13198A2E03707344_u64;
        } else {
            v4 = 0x243F6A8885A308D3_u64;
            v12 = 0x13198A2E03707344_u64;
        }
    } else {
        v4 = (core::ptr::read_unaligned(a2 as *const u32) as u64) ^ 0x243F6A8885A308D3_u64;
        v12 = (core::ptr::read_unaligned(a2.add(a3 - 4) as *const u32) as u64)
            ^ 0x13198A2E03707344_u64;
    }
    let mut v14: u64 = (folded_mul(v12, v4) ^ (a3 as u64))
        .wrapping_mul(0x1427BB2D3769B199_u64)
        .wrapping_add(0x44456F4434471B3B_u64)
        .rotate_left(26);
    let h2 = (v14 >> 57) as u8;
    let v16 = *a1 as usize as *const u8;
    let v17 = *a1.add(1);
    let mut i: u64 = 0;
    loop {
        let v22 = (v17 & v14) as usize;
        let mut match_mask: u16 = 0;
        let mut empty_mask: u16 = 0;
        let mut b: usize = 0;
        while b < 16 {
            let ctrl = *v16.add(v22 + b);
            if ctrl == h2 {
                match_mask |= 1_u16 << b;
            }
            if ctrl == 0xFF_u8 {
                empty_mask |= 1_u16 << b;
            }
            b += 1;
        }
        while match_mask != 0 {
            let lane = match_mask.trailing_zeros() as usize;
            let slot = (v17 as usize) & v22.wrapping_add(lane);
            let entry = v16.sub(136 * slot);
            let entry_len = core::ptr::read_unaligned(entry.sub(120) as *const u64) as usize;
            if a3 == entry_len {
                let entry_ptr = core::ptr::read_unaligned(entry.sub(128) as *const *const u8);
                if bcmp(
                    a2 as *const core::ffi::c_void,
                    entry_ptr as *const core::ffi::c_void,
                    a3,
                ) == 0
                {
                    return entry.sub(112);
                }
            }
            match_mask &= match_mask - 1;
        }
        if empty_mask != 0 {
            return core::ptr::null();
        }
        v14 = i.wrapping_add(v22 as u64).wrapping_add(16);
        i = i.wrapping_add(16);
    }
}

// evidence=native-neighbor | addr=0x115d5f0 | size=139B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_115d5f0() {
    todo!()
}

// evidence=native-neighbor | addr=0x115e8e0 | size=347B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_115e8e0() {
    todo!()
}

// evidence=native-neighbor | addr=0x115ea40 | size=1490B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_115ea40() {
    todo!()
}

// evidence=native-neighbor | addr=0x115f020 | size=104B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_115f020() {
    todo!()
}

// evidence=ida-hexrays | addr=0x115f090 | size=915B | source=crates/kr-ui/src/image.rs:?
pub unsafe fn sub_115f090(a1: *mut u8, a2: *mut u64, a3: *const u8, a4: usize) {
    extern "C" {
        fn bcmp(
            s1: *const core::ffi::c_void,
            s2: *const core::ffi::c_void,
            n: usize,
        ) -> i32;
        fn free(ptr: *mut core::ffi::c_void);
    }
    let folded_mul = |x: u64, y: u64| -> u64 {
        let p = (x as u128).wrapping_mul(y as u128);
        (p as u64) ^ ((p >> 64) as u64)
    };
    let v8: u64;
    let v15: u64;
    if a4 > 0x10 {
        let mut v10: u64 = 0x243F6A8885A308D3_u64;
        let mut v9: u64 = 0x13198A2E03707344_u64;
        let mut v12 = a3 as *const u64;
        if (a4 - 17) >> 4 != 0 {
            let mut v11 = (((a4 - 17) >> 4) + 1) & !1_usize;
            while v11 != 0 {
                let w0 = core::ptr::read_unaligned(v12);
                let w1 = core::ptr::read_unaligned(v12.add(1));
                v10 = folded_mul(w0 ^ v10, w1 ^ 0xA4093822299F31D0_u64);
                let w2 = core::ptr::read_unaligned(v12.add(2));
                let w3 = core::ptr::read_unaligned(v12.add(3));
                v12 = v12.add(4);
                v9 = folded_mul(w2 ^ v9, w3 ^ 0xA4093822299F31D0_u64);
                v11 -= 2;
            }
            if ((a4.wrapping_sub(17)) & 0x10) == 0 {
                let w0 = core::ptr::read_unaligned(v12);
                let w1 = core::ptr::read_unaligned(v12.add(1));
                let v16 = folded_mul(w0 ^ v10, w1 ^ 0xA4093822299F31D0_u64);
                v10 = v9;
                v9 = v16;
            }
        } else {
            let w0 = core::ptr::read_unaligned(v12);
            let w1 = core::ptr::read_unaligned(v12.add(1));
            let v16 = folded_mul(w0 ^ v10, w1 ^ 0xA4093822299F31D0_u64);
            v10 = v9;
            v9 = v16;
        }
        v8 = core::ptr::read_unaligned(a3.add(a4 - 16) as *const u64) ^ v10;
        v15 = core::ptr::read_unaligned(a3.add(a4 - 8) as *const u64) ^ v9;
    } else if a4 > 7 {
        v8 = core::ptr::read_unaligned(a3 as *const u64) ^ 0x243F6A8885A308D3_u64;
        v15 = core::ptr::read_unaligned(a3.add(a4 - 8) as *const u64) ^ 0x13198A2E03707344_u64;
    } else if a4 <= 3 {
        if a4 != 0 {
            v8 = (*a3 as u64) ^ 0x243F6A8885A308D3_u64;
            let mid = *a3.add(a4 >> 1) as u64;
            let last = *a3.add(a4 - 1) as u64;
            v15 = (mid | (last << 8)) ^ 0x13198A2E03707344_u64;
        } else {
            v8 = 0x243F6A8885A308D3_u64;
            v15 = 0x13198A2E03707344_u64;
        }
    } else {
        v8 = (core::ptr::read_unaligned(a3 as *const u32) as u64) ^ 0x243F6A8885A308D3_u64;
        v15 = (core::ptr::read_unaligned(a3.add(a4 - 4) as *const u32) as u64)
            ^ 0x13198A2E03707344_u64;
    }
    let mut v17: u64 = (folded_mul(v15, v8) ^ (a4 as u64))
        .wrapping_mul(0x1427BB2D3769B199_u64)
        .wrapping_add(0x44456F4434471B3B_u64)
        .rotate_left(26);
    let h2 = (v17 >> 57) as u8;
    let v18 = *a2 as usize as *mut u8;
    let v19 = *a2.add(1);
    let mut i: u64 = 0;
    let mut found_slot: usize = 0;
    let mut found_entry: *const u8 = core::ptr::null();
    'search: loop {
        let v25 = (v19 & v17) as usize;
        let mut match_mask: u16 = 0;
        let mut empty_mask: u16 = 0;
        let mut b: usize = 0;
        while b < 16 {
            let ctrl = *v18.add(v25 + b);
            if ctrl == h2 {
                match_mask |= 1_u16 << b;
            }
            if ctrl == 0xFF_u8 {
                empty_mask |= 1_u16 << b;
            }
            b += 1;
        }
        while match_mask != 0 {
            let lane = match_mask.trailing_zeros() as usize;
            let slot = (v19 as usize) & v25.wrapping_add(lane);
            let entry = v18.sub(136 * slot);
            let entry_len = core::ptr::read_unaligned(entry.sub(120) as *const u64) as usize;
            if a4 == entry_len {
                let entry_ptr = core::ptr::read_unaligned(entry.sub(128) as *const *const u8);
                if bcmp(
                    a3 as *const core::ffi::c_void,
                    entry_ptr as *const core::ffi::c_void,
                    a4,
                ) == 0
                {
                    found_slot = slot;
                    found_entry = entry;
                    break 'search;
                }
            }
            match_mask &= match_mask - 1;
        }
        if empty_mask != 0 {
            core::ptr::write_unaligned(a1 as *mut i64, -2);
            return;
        }
        v17 = i.wrapping_add(v25 as u64).wrapping_add(16);
        i = i.wrapping_add(16);
    }
    let v33 = (v19 as usize) & found_slot.wrapping_sub(16);
    let mut prev_empty: u16 = 0;
    let mut cur_empty: u32 = 0x10000;
    let mut b: usize = 0;
    while b < 16 {
        if *v18.add(v33 + b) == 0xFF_u8 {
            prev_empty |= 1_u16 << b;
        }
        if *v18.add(found_slot + b) == 0xFF_u8 {
            cur_empty |= 1_u32 << b;
        }
        b += 1;
    }
    let mut v37: u8 = 0x80;
    if prev_empty != 0 {
        let v34 = (15 - prev_empty.leading_zeros()) as u16;
        let esi = cur_empty.trailing_zeros() as u16;
        if ((v34 ^ 0xF).wrapping_add(esi)) <= 0xF_u16 {
            *a2.add(2) = (*a2.add(2)).wrapping_add(1);
            v37 = 0xFF;
        }
    }
    *v18.add(found_slot) = v37;
    *v18.add((v33.wrapping_add(16)) & (v19 as usize)) = v37;
    *a2.add(3) = (*a2.add(3)).wrapping_sub(1);
    let v38 = core::ptr::read_unaligned(found_entry.sub(136) as *const i64);
    if v38 == -1 {
        core::ptr::write_unaligned(a1 as *mut i64, -2);
        return;
    }
    let v39 = core::ptr::read_unaligned(found_entry.sub(128) as *const *mut core::ffi::c_void);
    core::ptr::copy_nonoverlapping(found_entry.sub(112), a1, 112);
    if v38 != 0 {
        free(v39);
    }
}

// evidence=native-neighbor | addr=0x115f430 | size=306B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_115f430() {
    todo!()
}

// evidence=native-neighbor | addr=0x115f800 | size=382B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_115f800() {
    todo!()
}

// evidence=native-neighbor | addr=0x1161f70 | size=3391B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_1161f70() {
    todo!()
}

// evidence=native-neighbor | addr=0x1162cb0 | size=105B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_1162cb0() {
    todo!()
}

// evidence=native-neighbor | addr=0x1162d20 | size=236B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_1162d20() {
    todo!()
}

// evidence=native-neighbor | addr=0x1162e10 | size=621B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_1162e10() {
    todo!()
}

// evidence=native-neighbor | addr=0x1164170 | size=173B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_1164170() {
    todo!()
}

// evidence=native-neighbor | addr=0x1164220 | size=10B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_1164220() {
    todo!()
}

// evidence=native-neighbor | addr=0x1164230 | size=1823B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_1164230() {
    todo!()
}

// evidence=native-neighbor | addr=0x11aaa30 | size=37B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_11aaa30() {
    todo!()
}

// evidence=native-neighbor | addr=0x11aaa60 | size=957B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_11aaa60() {
    todo!()
}

// evidence=native-neighbor | addr=0x11aae20 | size=109B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_11aae20() {
    todo!()
}

// evidence=native-neighbor | addr=0x11aae90 | size=3027B | source=crates/kr-ui/src/image.rs:? | panic_locs=0
pub fn sub_11aae90() {
    todo!()
}

#[cfg(test)]
mod image_lifted_tests {
    use super::*;

    fn hash_key_for_test(key: &[u8]) -> u64 {
        let folded_mul = |x: u64, y: u64| -> u64 {
            let p = (x as u128).wrapping_mul(y as u128);
            (p as u64) ^ ((p >> 64) as u64)
        };
        let a3 = key.len();
        let (v4, v12) = if a3 > 16 {
            let mut v7 = 0x243F6A8885A308D3_u64;
            let mut v5 = 0x13198A2E03707344_u64;
            let mut off = 0_usize;
            if (a3 - 17) >> 4 != 0 {
                let mut v8 = (((a3 - 17) >> 4) + 1) & !1_usize;
                while v8 != 0 {
                    let w0 = u64::from_le_bytes(key[off..off + 8].try_into().unwrap());
                    let w1 = u64::from_le_bytes(key[off + 8..off + 16].try_into().unwrap());
                    v7 = folded_mul(w0 ^ v7, w1 ^ 0xA4093822299F31D0_u64);
                    let w2 = u64::from_le_bytes(key[off + 16..off + 24].try_into().unwrap());
                    let w3 = u64::from_le_bytes(key[off + 24..off + 32].try_into().unwrap());
                    v5 = folded_mul(w2 ^ v5, w3 ^ 0xA4093822299F31D0_u64);
                    off += 32;
                    v8 -= 2;
                }
                if ((a3 - 17) & 0x10) == 0 {
                    let w0 = u64::from_le_bytes(key[off..off + 8].try_into().unwrap());
                    let w1 = u64::from_le_bytes(key[off + 8..off + 16].try_into().unwrap());
                    let v13 = folded_mul(w0 ^ v7, w1 ^ 0xA4093822299F31D0_u64);
                    v7 = v5;
                    v5 = v13;
                }
            } else {
                let w0 = u64::from_le_bytes(key[0..8].try_into().unwrap());
                let w1 = u64::from_le_bytes(key[8..16].try_into().unwrap());
                let v13 = folded_mul(w0 ^ v7, w1 ^ 0xA4093822299F31D0_u64);
                v7 = v5;
                v5 = v13;
            }
            (
                u64::from_le_bytes(key[a3 - 16..a3 - 8].try_into().unwrap()) ^ v7,
                u64::from_le_bytes(key[a3 - 8..a3].try_into().unwrap()) ^ v5,
            )
        } else if a3 > 7 {
            (
                u64::from_le_bytes(key[0..8].try_into().unwrap()) ^ 0x243F6A8885A308D3_u64,
                u64::from_le_bytes(key[a3 - 8..a3].try_into().unwrap()) ^ 0x13198A2E03707344_u64,
            )
        } else if a3 <= 3 {
            if a3 == 0 {
                (0x243F6A8885A308D3_u64, 0x13198A2E03707344_u64)
            } else {
                (
                    (key[0] as u64) ^ 0x243F6A8885A308D3_u64,
                    ((key[a3 >> 1] as u64) | ((key[a3 - 1] as u64) << 8))
                        ^ 0x13198A2E03707344_u64,
                )
            }
        } else {
            (
                (u32::from_le_bytes(key[0..4].try_into().unwrap()) as u64)
                    ^ 0x243F6A8885A308D3_u64,
                (u32::from_le_bytes(key[a3 - 4..a3].try_into().unwrap()) as u64)
                    ^ 0x13198A2E03707344_u64,
            )
        };
        (folded_mul(v12, v4) ^ (a3 as u64))
            .wrapping_mul(0x1427BB2D3769B199_u64)
            .wrapping_add(0x44456F4434471B3B_u64)
            .rotate_left(26)
    }

    #[test]
    fn test_115d370_and_115f090_lookup_and_remove() {
        // Build a 16-bucket SwissTable with 136-byte entries before ctrl_ptr.
        const BUCKETS: usize = 16;
        const MASK: usize = BUCKETS - 1;
        const ENTRY_SIZE: usize = 136;
        const CTRL_OFFSET: usize = BUCKETS * ENTRY_SIZE;
        let mut backing = vec![0xFF_u8; CTRL_OFFSET + BUCKETS + 16];
        let ctrl_ptr = unsafe { backing.as_mut_ptr().add(CTRL_OFFSET) };

        let key = b"ui/icon/play.png";
        let hash = hash_key_for_test(key);
        let h2 = (hash >> 57) as u8;
        let slot = (hash as usize) & MASK;

        let mut table = [ctrl_ptr as usize as u64, MASK as u64, 13, 1];
        unsafe {
            *ctrl_ptr.add(slot) = h2;
            let entry = ctrl_ptr.sub(ENTRY_SIZE * slot);
            // cap = 0 (no free on static key), ptr, len, then 112-byte value
            core::ptr::write_unaligned(entry.sub(136) as *mut i64, 0);
            core::ptr::write_unaligned(entry.sub(128) as *mut *const u8, key.as_ptr());
            core::ptr::write_unaligned(entry.sub(120) as *mut u64, key.len() as u64);
            let val_ptr = entry.sub(112);
            for i in 0..112 {
                *val_ptr.add(i) = (i as u8).wrapping_mul(3).wrapping_add(1);
            }

            let found = sub_115d370(table.as_ptr(), key.as_ptr(), key.len());
            assert_eq!(found, val_ptr);
            assert_eq!(*found.add(5), 16);

            let missing = sub_115d370(table.as_ptr(), b"nope".as_ptr(), 4);
            assert!(missing.is_null());

            let mut out = [0_u8; 112];
            sub_115f090(out.as_mut_ptr(), table.as_mut_ptr(), key.as_ptr(), key.len());
            assert_eq!(out[5], 16);
            assert_eq!(table[3], 0);
            assert_eq!(*ctrl_ptr.add(slot), 0xFF);
            assert!(sub_115d370(table.as_ptr(), key.as_ptr(), key.len()).is_null());

            let mut miss_out = [0_u8; 112];
            sub_115f090(miss_out.as_mut_ptr(), table.as_mut_ptr(), key.as_ptr(), key.len());
            assert_eq!(core::ptr::read_unaligned(miss_out.as_ptr() as *const i64), -2);
        }
    }

    #[test]
    fn test_1304840_counts_entries_and_restores_borrow_flag() {
        let mut state = [0_u64; 52];
        // Base counters: a1[6]=1, a1[9]=2, a1[22]=3, a1[50]=4 => sum = 10
        state[6] = 1;
        state[9] = 2;
        state[22] = 3;
        state[50] = 4;
        state[35] = 7; // initial borrow count
        // Backing buffer: 2 entries of 32 bytes right before ctrl bytes (16 bytes)
        let mut backing = [0_u8; 64 + 32];
        // Ctrl bytes at offset 64: slot 0 & slot 1 occupied (0x00), rest empty (0xFF)
        for b in &mut backing[64..80] {
            *b = 0xFF;
        }
        backing[64] = 0x00; // entry at ctrl - 16 - 32*0 = offset 16 (u32 = 3 < 6 -> +1)
        backing[65] = 0x00; // wait: offset 16 - 32 underflows; use larger backing
        let mut big = [0_u8; 1024];
        let ctrl_off = 512;
        for b in &mut big[ctrl_off..ctrl_off + 32] {
            *b = 0xFF;
        }
        big[ctrl_off] = 0x00; // slot 0 -> ctrl - 16 - 0 = 496
        big[ctrl_off + 1] = 0x00; // slot 1 -> ctrl - 16 - 32 = 464
        unsafe {
            core::ptr::write_unaligned(big.as_mut_ptr().add(496) as *mut u32, 3); // < 6 -> count
            core::ptr::write_unaligned(big.as_mut_ptr().add(464) as *mut u32, 8); // >= 6 -> skip
            state[36] = big.as_ptr().add(ctrl_off) as usize as u64;
        }
        state[39] = 2;
        let _ = backing;
        assert_eq!(sub_1304840(state.as_mut_ptr() as usize as i64), 11);
        assert_eq!(state[35], 7); // borrow count restored
    }

    #[test]
    fn test_115d300_default_path_and_callback() {
        use std::alloc::{dealloc, Layout};
        let mut out = [0_u64; 3];
        unsafe {
            let p = sub_115d300(out.as_mut_ptr(), 0, core::ptr::null());
            assert_eq!(out[0], 29);
            assert_eq!(out[2], 29);
            assert_eq!(core::slice::from_raw_parts(p, 29), b"./img/frvr-ui/nudge-image.png");
            dealloc(p, Layout::from_size_align(29, 1).unwrap());

            unsafe extern "C" fn mock_cb(dst: *mut u64, ctx: usize, s: *const u8, len: usize) -> *mut u8 {
                *dst = ctx as u64;
                *dst.add(1) = s as usize as u64;
                *dst.add(2) = len as u64;
                s as *mut u8
            }
            let mut vtable = [0_u8; 64];
            let fn_ptr: unsafe extern "C" fn(*mut u64, usize, *const u8, usize) -> *mut u8 = mock_cb;
            core::ptr::write_unaligned(vtable.as_mut_ptr().add(40) as *mut _, fn_ptr);
            let res = sub_115d300(out.as_mut_ptr(), 77, vtable.as_ptr());
            assert_eq!(out[0], 77);
            assert_eq!(out[2], 29);
            assert_eq!(core::slice::from_raw_parts(res, 29), b"./img/frvr-ui/nudge-image.png");
        }
    }
}
