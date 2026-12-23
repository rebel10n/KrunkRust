// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/gltf.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1311 | chunks=33
#[allow(dead_code)]
struct Locals976A30 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    i: i64,
    nmemb: u64,
    ptr: i64,
    si128: i128,
    v10: i128,
    v100: i64,
    v101: bool,
    v102: u64,
    v103: u64,
    v104: u64,
    v105: i64,
    v106: i64,
    v107: bool,
    v108: i64,
    v109: u64,
    v11: i128,
    v110: i64,
    v111: u64,
    v112: u64,
    v113: u64,
    v114: u64,
    v115: u64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i128,
    v12: i128,
    v120: i128,
    v121: i128,
    v123: i64,
    v124: i64,
    v125: i32,
    v126: i64,
    v127: i128,
    v128: i128,
    v129: i128,
    v13: i128,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i64,
    v134: i128,
    v135: i128,
    v136: i128,
    v137: i64,
    v138: u64,
    v14: i128,
    v140: i128,
    v141: i128,
    v142: u64,
    v143: i64,
    v144: u64,
    v145: i128,
    v146: i128,
    v147: i128,
    v148: i128,
    v149: i128,
    v15: i128,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: u64,
    v156: u64,
    v157: u64,
    v158: u64,
    v159: u64,
    v16: i128,
    v160: i64,
    v161: u64,
    v162: i64,
    v163: u64,
    v164: i64,
    v165: i64,
    v166: u64,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: i128,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: u64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: u64,
    v18: i128,
    v180: i64,
    v181: u64,
    v182: i64,
    v183: u64,
    v184: i64,
    v185: u64,
    v186: i64,
    v187: u64,
    v188: bool,
    v189: u64,
    v19: i128,
    v190: u64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i128,
    v195: i128,
    v196: i128,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: i128,
    v200: u64,
    v201: u64,
    v202: i64,
    v203: bool,
    v204: u64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: u64,
    v209: i64,
    v21: i128,
    v210: u64,
    v211: i64,
    v212: bool,
    v213: u64,
    v214: u64,
    v215: i64,
    v216: bool,
    v217: u64,
    v218: u64,
    v219: i64,
    v22: i64,
    v220: bool,
    v221: u64,
    v222: u64,
    v223: i64,
    v224: u64,
    v225: i64,
    v226: u64,
    v227: i64,
    v228: u64,
    v229: u64,
    v23: i32,
    v230: i64,
    v231: bool,
    v232: u64,
    v233: u64,
    v234: u64,
    v235: i64,
    v236: u64,
    v237: i64,
    v238: u64,
    v239: u64,
    v24: i32,
    v240: i64,
    v241: bool,
    v242: u64,
    v243: u64,
    v244: u64,
    v245: u64,
    v246: i64,
    v247: u64,
    v248: u64,
    v249: i64,
    v25: i64,
    v250: bool,
    v251: u64,
    v252: u64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: bool,
    v263: u64,
    v264: u64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i128,
    v269: i128,
    v27: i128,
    v270: i64,
    v271: i64,
    v272: i128,
    v273: i64,
    v274: i64,
    v275: bool,
    v276: u64,
    v277: u64,
    v278: i64,
    v279: i64,
    v28: u64,
    v280: i64,
    v281: i64,
    v282: u64,
    v283: i64,
    v284: i64,
    v285: bool,
    v286: u64,
    v287: i64,
    v288: i64,
    v289: bool,
    v29: i64,
    v290: u64,
    v291: i64,
    v292: i64,
    v293: bool,
    v294: i32,
    v295: i32,
    v296: u64,
    v297: bool,
    v298: u64,
    v299: u64,
    v30: i128,
    v300: u64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i128,
    v305: i128,
    v306: i128,
    v307: i64,
    v308: i32,
    v309: i64,
    v31: i64,
    v310: bool,
    v311: u64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: u64,
    v319: i128,
    v32: i128,
    v320: i128,
    v321: i64,
    v322: i64,
    v323: u64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: u64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: u64,
    v332: u64,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i128,
    v337: i128,
    v338: i128,
    v339: u64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: u64,
    v343: i64,
    v344: i64,
    v345: u64,
    v346: i128,
    v347: i64,
    v348: u64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: u64,
    v354: i64,
    v355: i32,
    v356: i128,
    v357: i64,
    v358: u64,
    v359: i128,
    v36: u64,
    v360: i64,
    v361: u64,
    v362: i32,
    v363: i32,
    v364: f64,
    v365: u64,
    v366: u64,
    v367: i128,
    v368: i64,
    v369: i64,
    v37: i128,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: u64,
    v376: i128,
    v377: i64,
    v378: i128,
    v379: i64,
    v38: u64,
    v380: i128,
    v381: i128,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: u64,
    v386: i64,
    v387: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v394: i64,
    v395: i64,
    v396: i32,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: u64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: u64,
    v405: i64,
    v406: i64,
    v407: i128,
    v408: i128,
    v409: i128,
    v41: u64,
    v410: i128,
    v411: i128,
    v412: i128,
    v413: i128,
    v414: i128,
    v415: i128,
    v416: i128,
    v417: i128,
    v418: i128,
    v419: i128,
    v42: u64,
    v420: i64,
    v421: i64,
    v422: i64,
    v43: u64,
    v44: u64,
    v45: u64,
    v46: i64,
    v47: u64,
    v48: u64,
    v49: u64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: bool,
    v53: u64,
    v54: u64,
    v55: u64,
    v56: u64,
    v57: u64,
    v58: u64,
    v59: u64,
    v6: u64,
    v60: i64,
    v61: i64,
    v62: bool,
    v63: u64,
    v64: u64,
    v65: u64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v70: u64,
    v71: u64,
    v72: u64,
    v73: u64,
    v74: i64,
    v75: i64,
    v76: bool,
    v77: i64,
    v78: u64,
    v79: u64,
    v8: i64,
    v80: u64,
    v81: u64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: u64,
    v87: u64,
    v88: u64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: bool,
    v92: i64,
    v93: u64,
    v94: u64,
    v95: u64,
    v96: u64,
    v97: u64,
    v98: u64,
    v99: i64,
}

// split-helper 1/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part0(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44df10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_980190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_980700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_980990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_981970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_981d50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = ((l.a4 as i64) as u64);
            l.v5 = l.a3;
            l.v6 = (l.a2 as u64);
            let _ = ((l.v405.wrapping_add(0_i64)), l.a2);
            let _ = ((l.v405.wrapping_add(1_i64)), l.a3);
            let _ = ((l.v405.wrapping_add(2_i64)), (l.a4 as i64));
            l.v8 = l.a2;
            l.v9 = ((l.a2.wrapping_add(3_i64)) as u64);
            let _ = sub_44df10(&[l.v379, l.a2, (l.v9 as i64), 0_i64]);
            return Some(if ((l.v379 == 0_i64) || ({ let _ = sub_980190(&[l.v369, l.v379, (l.v379.wrapping_add(8_i64)), l.v5, (l.v4 as i64)]); ((l.v369.wrapping_add(0_i64)) == -2_i64) })) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, 2_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v422 = (l.v369.wrapping_add(12_i64));
            let _ = ((l.v421.wrapping_add(10_i64)), (l.v369.wrapping_add(10_i64)));
            let _ = ((l.v421.wrapping_add(8_i64)), (l.v369.wrapping_add(8_i64)));
            l.v10 = (_mm_loadu_si128(&[l.v369]) as i128);
            l.v11 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v12 = (_mm_loadu_si128(&[(l.v369.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v421.wrapping_add(6_i64)), _mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]));
            let _ = ((l.v421.wrapping_add(4_i64)), (l.v12 as i64));
            let _ = ((l.v421.wrapping_add(2_i64)), (l.v11 as i64));
            let _ = (l.v421, (l.v10 as i64));
            let _ = sub_980700(&[l.v402, l.v421]);
            l.v385 = ((l.v404 as i64) as u64);
            let _ = sub_44df10(&[l.v369, l.v8, (l.v9 as i64), 0_i64]);
            return Some(if (((l.v369.wrapping_add(0_i64)) != 0_i64) && ({ let _ = sub_980190(&[l.v379, (l.v369.wrapping_add(0_i64)), (l.v369.wrapping_add(1_i64)), l.v5, (l.v4 as i64)]); (l.v379 != -2_i64) })) { 4 } else { 5 });
        }
        4 => {
            let _ = ((l.v369.wrapping_add(12_i64)), (l.v382.wrapping_add(40_i64)));
            let _ = ((l.v369.wrapping_add(10_i64)), (l.v382.wrapping_add(24_i64)));
            let _ = ((l.v369.wrapping_add(8_i64)), (l.v382.wrapping_add(8_i64)));
            l.v13 = (_mm_loadu_si128(&[l.v379]) as i128);
            l.v14 = (_mm_loadu_si128(&[(l.v379.wrapping_add(16_i64))]) as i128);
            l.v15 = (_mm_loadu_si128(&[((l.v380 as i64).wrapping_add(1_i64))]) as i128);
            let _ = ((l.v369.wrapping_add(6_i64)), _mm_loadu_si128(&[((l.v381 as i64).wrapping_add(1_i64))]));
            let _ = ((l.v369.wrapping_add(4_i64)), (l.v15 as i64));
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v14 as i64));
            let _ = (l.v369, (l.v13 as i64));
            let _ = sub_980700(&[l.v387, l.v369]);
            l.v399 = (l.v387.wrapping_add(8_i64));
            l.v389 = l.v387;
            l.v370 = (l.v387.wrapping_add(16_i64));
            return Some(6);
        }
        5 => {
            l.v389 = -1_i64;
            return Some(6);
        }
        6 => {
            let _ = sub_980990(&[l.v379, l.v405, 0_i64]);
            l.v398 = -1_i64;
            return Some(if (l.v379 == -1_i64) { 7 } else { 8 });
        }
        7 => {
            l.v391 = -1_i64;
            return Some(9);
        }
        8 => {
            let _ = ((l.v369.wrapping_add(12_i64)), (l.v382.wrapping_add(40_i64)));
            let _ = ((l.v369.wrapping_add(10_i64)), (l.v382.wrapping_add(24_i64)));
            let _ = ((l.v369.wrapping_add(8_i64)), (l.v382.wrapping_add(8_i64)));
            l.v16 = (_mm_loadu_si128(&[l.v379]) as i128);
            l.v17 = (_mm_loadu_si128(&[(l.v379.wrapping_add(16_i64))]) as i128);
            l.v18 = (_mm_loadu_si128(&[((l.v380 as i64).wrapping_add(1_i64))]) as i128);
            let _ = ((l.v369.wrapping_add(6_i64)), _mm_loadu_si128(&[((l.v381 as i64).wrapping_add(1_i64))]));
            let _ = ((l.v369.wrapping_add(4_i64)), (l.v18 as i64));
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v17 as i64));
            let _ = (l.v369, (l.v16 as i64));
            let _ = sub_981970(&[l.v387, l.v369]);
            l.v400 = (l.v387.wrapping_add(8_i64));
            l.v391 = l.v387;
            l.v375 = ((l.v387.wrapping_add(16_i64)) as u64);
            return Some(9);
        }
        9 => {
            let _ = (((l.v378 as i64).wrapping_add(0_i64)), (l.v9 as i64));
            let _ = sub_980990(&[l.v379, l.v405, 1_i64]);
            return Some(if (l.v379 != -1_i64) { 10 } else { 11 });
        }
        10 => {
            let _ = ((l.v369.wrapping_add(12_i64)), (l.v382.wrapping_add(40_i64)));
            let _ = ((l.v369.wrapping_add(10_i64)), (l.v382.wrapping_add(24_i64)));
            let _ = ((l.v369.wrapping_add(8_i64)), (l.v382.wrapping_add(8_i64)));
            l.v19 = (_mm_loadu_si128(&[l.v379]) as i128);
            l.v20 = (_mm_loadu_si128(&[(l.v379.wrapping_add(16_i64))]) as i128);
            l.v21 = (_mm_loadu_si128(&[((l.v380 as i64).wrapping_add(1_i64))]) as i128);
            let _ = ((l.v369.wrapping_add(6_i64)), _mm_loadu_si128(&[((l.v381 as i64).wrapping_add(1_i64))]));
            let _ = ((l.v369.wrapping_add(4_i64)), (l.v21 as i64));
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v20 as i64));
            let _ = (l.v369, (l.v19 as i64));
            let _ = sub_981970(&[l.v420, l.v369]);
            l.v398 = (l.v420.wrapping_add(0_i64));
            return Some(11);
        }
        11 => {
            let _ = ((l.v379.wrapping_add(8_i64)), 0_i64);
            let _ = (l.v379, -9223372036854775805_i64);
            let _ = sub_44df10(&[l.v387, l.v8, ((l.v378 as i64).wrapping_add(0_i64)), l.v379]);
            l.v365 = ((l.v4 as i64) as u64);
            l.v371 = l.v5;
            l.nmemb = ((l.v6 as i64) as u64);
            return Some(if (l.v387 == 0_i64) { 12 } else { 14 });
        }
        12 => {
            l.v368 = -1_i64;
            return Some(319);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v22 = (l.v387.wrapping_add(8_i64));
            l.v23 = (((l.v387.wrapping_add(8_i64)).wrapping_add(265_i64)) as i32);
            return Some(if (((l.v387.wrapping_add(8_i64)).wrapping_add(265_i64)) == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(332);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v24 = (((l.v387.wrapping_add(8_i64)).wrapping_add(266_i64)) as i32);
            return Some(if (((l.v387.wrapping_add(8_i64)).wrapping_add(266_i64)) == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(332);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((l.v23 as i64) == 2_i64) { 21 } else { 149 });
        }
        21 => {
            return Some(if ((l.v24 as i64) != 3_i64) { 22 } else { 30 });
        }
        22 => {
            return Some(if ((l.v24 as i64) == 4_i64) { 23 } else { 28 });
        }
        23 => {
            let _ = sub_981d50(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64)), l.v5, (l.v4 as i64)]);
            l.v25 = (l.v369.wrapping_add(0_i64));
            return Some(if ((l.v369.wrapping_add(0_i64)) != -2_i64) { 24 } else { 26 });
        }
        24 => {
            l.v26 = (l.v369.wrapping_add(1_i64));
            l.v27 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v28 = ((l.v369.wrapping_add(5_i64)) as u64);
            l.v29 = (l.v369.wrapping_add(4_i64));
            l.v30 = (_mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]) as i128);
            l.v31 = (l.v369.wrapping_add(8_i64));
            l.v32 = (_mm_loadu_si128(&[(l.v369.wrapping_add(9_i64))]) as i128);
            l.v33 = (l.v369.wrapping_add(11_i64));
            l.v34 = 3_i64;
            return Some(160);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(317);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(166);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if (((l.v387.wrapping_add(8_i64)).wrapping_add(168_i64)) == 2_i64) { 31 } else { 65 });
        }
        31 => {
            let _ = sub_44dd80(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64))]);
            return Some(if ((l.v369.wrapping_add(0_i64)) != 0_i64) { 32 } else { 62 });
        }
        32 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v35 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v35 == 0_i64) { 33 } else { 34 });
        }
        33 => {
            l.v35 = 3_i64;
            return Some(34);
        }
        34 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 35 } else { 36 });
        }
        35 => {
            l.v35 = 3_i64;
            return Some(36);
        }
        36 => {
            return Some(if (l.v22 == 1_i64) { 37 } else { 38 });
        }
        37 => {
            l.v28 = ((l.v22.wrapping_add(8_i64)) as u64);
            return Some(39);
        }
        38 => {
            l.v28 = (0_i64 as u64);
            return Some(39);
        }
        39 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part1(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v53 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(42);
        }
        41 => {
            l.v53 = (0_i64 as u64);
            return Some(42);
        }
        42 => {
            l.v55 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v55 as i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(666);
        }
        44 => {
            return Some(45);
        }
        45 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v56 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v45 = (((l.v56 as i64).wrapping_add((l.v53 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v55 as i64)) { 46 } else { 47 });
        }
        46 => {
            l.v46 = 0_i64;
            l.v33 = 0_i64;
            return Some(48);
        }
        47 => {
            l.v46 = (3_i64.wrapping_mul((l.v55 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v33 = (l.v5.wrapping_add(((24_i64.wrapping_mul((l.v55 as i64))).wrapping_add(8_i64))));
            l.v46 = (((((l.v46 as i64) >> 8) << 8) | (((if ((l.v45 as i64) > (l.v5.wrapping_add(((8_i64.wrapping_mul(l.v46)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(48);
        }
        48 => {
            l.v81 = ((l.v33.wrapping_add((l.v53 as i64))) as u64);
            l.v64 = (0_i64 as u64);
            return Some(if ((l.v46 & 1_i64) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            l.v81 = (0_i64 as u64);
            return Some(50);
        }
        50 => {
            return Some(if ((l.v45 as i64) < (l.v53 as i64)) { 51 } else { 52 });
        }
        51 => {
            l.v81 = (0_i64 as u64);
            return Some(52);
        }
        52 => {
            return Some(if (l.v33 == 0_i64) { 53 } else { 54 });
        }
        53 => {
            l.v81 = (0_i64 as u64);
            return Some(54);
        }
        54 => {
            return Some(if ((l.v81 as i64) != 0_i64) { 55 } else { 59 });
        }
        55 => {
            l.v65 = (((l.v28 as i64).wrapping_add(((l.v35.wrapping_mul(((l.v22.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(3_i64)))) as u64);
            l.v66 = ((l.v35.wrapping_mul(((l.v22.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(3_i64));
            return Some(if (((l.v65 as i64) >= (l.v28 as i64)) && ((l.v65 as i64) <= (l.v56 as i64))) { 56 } else { 58 });
        }
        56 => {
            l.v26 = ((l.v28 as i64).wrapping_add((l.v81 as i64)));
            l.v25 = -1_i64;
            l.v34 = 0_i64;
            return Some(195);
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
            l.v368 = -1_i64;
            l.v4 = ((l.v365 as i64) as u64);
            l.v5 = l.v371;
            return Some(319);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v368 = -1_i64;
            return Some(319);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), l.v387);
            let _ = sub_44dd80(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64))]);
            return Some(if ((l.v369.wrapping_add(0_i64)) != 0_i64) { 66 } else { 95 });
        }
        66 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v6 = (((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v6 as i64) == 0_i64) { 67 } else { 68 });
        }
        67 => {
            l.v6 = (3_i64 as u64);
            return Some(68);
        }
        68 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 69 } else { 70 });
        }
        69 => {
            l.v6 = (3_i64 as u64);
            return Some(70);
        }
        70 => {
            return Some(if (l.v22 == 1_i64) { 71 } else { 72 });
        }
        71 => {
            l.v38 = ((l.v22.wrapping_add(8_i64)) as u64);
            return Some(73);
        }
        72 => {
            l.v38 = (0_i64 as u64);
            return Some(73);
        }
        73 => {
            l.v40 = ((l.v367 as i64).wrapping_add(0_i64));
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 74 } else { 75 });
        }
        74 => {
            l.v54 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(76);
        }
        75 => {
            l.v54 = (0_i64 as u64);
            return Some(76);
        }
        76 => {
            l.v57 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v57 as i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(666);
        }
        78 => {
            return Some(79);
        }
        79 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v58 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v59 = (((l.v58 as i64).wrapping_add((l.v54 as i64))) as u64);
            return Some(if ((l.v4 as i64) <= (l.v57 as i64)) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part2(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v62 = (0_i64 != 0_i64);
            l.v61 = 0_i64;
            return Some(82);
        }
        81 => {
            l.v60 = (3_i64.wrapping_mul((l.v57 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v61 = (l.v5.wrapping_add(((24_i64.wrapping_mul((l.v57 as i64))).wrapping_add(8_i64))));
            l.v62 = ((if ((l.v59 as i64) > (l.v5.wrapping_add(((8_i64.wrapping_mul(l.v60)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(82);
        }
        82 => {
            l.v82 = (l.v61.wrapping_add((l.v54 as i64)));
            return Some(if ((l.v62 as i64) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            l.v82 = 0_i64;
            return Some(84);
        }
        84 => {
            return Some(if ((l.v59 as i64) < (l.v54 as i64)) { 85 } else { 86 });
        }
        85 => {
            l.v82 = 0_i64;
            return Some(86);
        }
        86 => {
            return Some(if (l.v61 == 0_i64) { 87 } else { 88 });
        }
        87 => {
            l.v82 = 0_i64;
            return Some(88);
        }
        88 => {
            return Some(if (l.v82 == 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(63);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v83 = (l.v22.wrapping_add(240_i64));
            return Some(if ((((l.v38 as i64).wrapping_add((((l.v6 as i64).wrapping_mul((l.v83.wrapping_sub(1_i64)))).wrapping_add(3_i64)))) < (l.v38 as i64)) || (((l.v38 as i64).wrapping_add((((l.v6 as i64).wrapping_mul((l.v83.wrapping_sub(1_i64)))).wrapping_add(3_i64)))) > (l.v58 as i64))) { 92 } else { 94 });
        }
        92 => {
            return Some(63);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v366 = ((((l.v6 as i64).wrapping_mul((l.v83.wrapping_sub(1_i64)))).wrapping_add(3_i64)) as u64);
            l.v383 = (l.v22.wrapping_add(240_i64));
            l.v368 = ((l.v38 as i64).wrapping_add(l.v82));
            return Some(96);
        }
        95 => {
            l.v383 = (l.v22.wrapping_add(240_i64));
            l.v368 = 0_i64;
            l.v40 = ((l.v367 as i64).wrapping_add(0_i64));
            return Some(96);
        }
        96 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v374 = (l.v22.wrapping_add(96_i64));
            let _ = sub_44de50(&[l.v369, l.v40, (l.v22.wrapping_add(160_i64))]);
            l.v84 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v22.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v35 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v35 == 0_i64) { 97 } else { 98 });
        }
        97 => {
            l.v35 = l.v84;
            return Some(98);
        }
        98 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 99 } else { 100 });
        }
        99 => {
            l.v35 = l.v84;
            return Some(100);
        }
        100 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 101 } else { 102 });
        }
        101 => {
            l.v85 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(103);
        }
        102 => {
            l.v85 = (0_i64 as u64);
            return Some(103);
        }
        103 => {
            l.v86 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v86 as i64)) { 104 } else { 106 });
        }
        104 => {
            return Some(666);
        }
        105 => {
            return Some(106);
        }
        106 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v87 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v88 = (((l.v87 as i64).wrapping_add((l.v85 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v86 as i64)) { 107 } else { 108 });
        }
        107 => {
            l.v91 = (0_i64 != 0_i64);
            l.v90 = 0_i64;
            return Some(109);
        }
        108 => {
            l.v89 = (3_i64.wrapping_mul((l.v86 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v90 = (l.v5.wrapping_add(((24_i64.wrapping_mul((l.v86 as i64))).wrapping_add(8_i64))));
            l.v91 = ((if ((l.v88 as i64) > (l.v5.wrapping_add(((8_i64.wrapping_mul(l.v89)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(109);
        }
        109 => {
            l.v92 = (l.v90.wrapping_add((l.v85 as i64)));
            return Some(if ((l.v91 as i64) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            l.v92 = 0_i64;
            return Some(111);
        }
        111 => {
            return Some(if ((l.v88 as i64) < (l.v85 as i64)) { 112 } else { 113 });
        }
        112 => {
            l.v92 = 0_i64;
            return Some(113);
        }
        113 => {
            return Some(if (l.v90 == 0_i64) { 114 } else { 115 });
        }
        114 => {
            l.v92 = 0_i64;
            return Some(115);
        }
        115 => {
            return Some(if (l.v92 == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(60);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v93 = ((l.v22.wrapping_add(152_i64)) as u64);
            l.v94 = ((((l.v374.wrapping_sub(1_i64)).wrapping_mul(l.v35)).wrapping_add(((l.v93 as i64).wrapping_add(l.v84)))) as u64);
            return Some(if (((l.v94 as i64) < (l.v93 as i64)) || ((l.v94 as i64) > (l.v87 as i64))) { 119 } else { 121 });
        }
        119 => {
            return Some(60);
        }
        _ => None,
    }
}

// split-helper 4/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part3(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_980190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_982830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v372 = (l.v22.wrapping_add(152_i64));
            l.v374 = (l.v374 as i64).wrapping_sub(1_i64) as i64;
            l.v373 = ((l.v94 as i64).wrapping_sub((l.v93 as i64)));
            l.v384 = (l.v6 as i64);
            l.v25 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v22.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            let _ = sub_44deb0(&[l.v369, ((l.v367 as i64).wrapping_add(0_i64)), (l.v22.wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v65 = (((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v65 as i64) == 0_i64) { 122 } else { 123 });
        }
        122 => {
            l.v65 = (3_i64 as u64);
            return Some(123);
        }
        123 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 124 } else { 125 });
        }
        124 => {
            l.v65 = (3_i64 as u64);
            return Some(125);
        }
        125 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 126 } else { 127 });
        }
        126 => {
            l.v95 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(128);
        }
        127 => {
            l.v95 = (0_i64 as u64);
            return Some(128);
        }
        128 => {
            l.v31 = l.v368;
            l.v102 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v102 as i64)) { 129 } else { 131 });
        }
        129 => {
            return Some(666);
        }
        130 => {
            return Some(131);
        }
        131 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v103 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v104 = (((l.v103 as i64).wrapping_add((l.v95 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v102 as i64)) { 132 } else { 133 });
        }
        132 => {
            l.v107 = (0_i64 != 0_i64);
            l.v106 = 0_i64;
            return Some(134);
        }
        133 => {
            l.v105 = (3_i64.wrapping_mul((l.v102 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v106 = (l.v371.wrapping_add(((24_i64.wrapping_mul((l.v102 as i64))).wrapping_add(8_i64))));
            l.v107 = ((if ((l.v104 as i64) > (l.v371.wrapping_add(((8_i64.wrapping_mul(l.v105)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(134);
        }
        134 => {
            l.v110 = (l.v106.wrapping_add((l.v95 as i64)));
            return Some(if ((l.v107 as i64) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            l.v110 = 0_i64;
            return Some(136);
        }
        136 => {
            return Some(if ((l.v104 as i64) < (l.v95 as i64)) { 137 } else { 138 });
        }
        137 => {
            l.v110 = 0_i64;
            return Some(138);
        }
        138 => {
            return Some(if (l.v106 == 0_i64) { 139 } else { 140 });
        }
        139 => {
            l.v110 = 0_i64;
            return Some(140);
        }
        140 => {
            return Some(if (l.v110 == 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(60);
        }
        142 => {
            return Some(143);
        }
        143 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v111 = ((l.v22.wrapping_add(104_i64)) as u64);
            l.v45 = ((((l.v65 as i64).wrapping_mul(l.v374)).wrapping_add(3_i64)) as u64);
            return Some(if ((((l.v111 as i64).wrapping_add((((l.v65 as i64).wrapping_mul(l.v374)).wrapping_add(3_i64)))) < (l.v111 as i64)) || (((l.v111 as i64).wrapping_add((((l.v65 as i64).wrapping_mul(l.v374)).wrapping_add(3_i64)))) > (l.v103 as i64))) { 144 } else { 146 });
        }
        144 => {
            return Some(60);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v26 = (l.v372.wrapping_add(l.v92));
            l.v28 = (((l.v111 as i64).wrapping_add(l.v110)) as u64);
            l.v34 = 0_i64;
            return Some(147);
        }
        147 => {
            l.v33 = l.v383;
            l.v46 = l.v384;
            l.v64 = ((l.v366 as i64) as u64);
            l.v66 = l.v373;
            return Some(195);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(if ((l.v23 as i64) != 4_i64) { 150 } else { 167 });
        }
        150 => {
            return Some(if ((l.v23 as i64) == 6_i64) { 151 } else { 165 });
        }
        151 => {
            return Some(if ((l.v24 as i64) == 3_i64) { 152 } else { 157 });
        }
        152 => {
            let _ = sub_980190(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64)), l.v5, (l.v4 as i64)]);
            l.v25 = (l.v369.wrapping_add(0_i64));
            return Some(if ((l.v369.wrapping_add(0_i64)) != -2_i64) { 153 } else { 155 });
        }
        153 => {
            l.v26 = (l.v369.wrapping_add(1_i64));
            l.v27 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v28 = ((l.v369.wrapping_add(5_i64)) as u64);
            l.v29 = (l.v369.wrapping_add(4_i64));
            l.v30 = (_mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]) as i128);
            l.v31 = (l.v369.wrapping_add(8_i64));
            l.v32 = (_mm_loadu_si128(&[(l.v369.wrapping_add(9_i64))]) as i128);
            l.v33 = (l.v369.wrapping_add(11_i64));
            l.v34 = 2_i64;
            return Some(160);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(317);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if ((l.v24 as i64) == 4_i64) { 158 } else { 164 });
        }
        158 => {
            let _ = sub_982830(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64)), l.v5, (l.v4 as i64)]);
            l.v25 = (l.v369.wrapping_add(0_i64));
            return Some(if ((l.v369.wrapping_add(0_i64)) != -2_i64) { 159 } else { 162 });
        }
        159 => {
            l.v26 = (l.v369.wrapping_add(1_i64));
            l.v27 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v28 = ((l.v369.wrapping_add(5_i64)) as u64);
            l.v29 = (l.v369.wrapping_add(4_i64));
            l.v30 = (_mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]) as i128);
            l.v31 = (l.v369.wrapping_add(8_i64));
            l.v32 = (_mm_loadu_si128(&[(l.v369.wrapping_add(9_i64))]) as i128);
            l.v33 = (l.v369.wrapping_add(11_i64));
            l.v34 = 5_i64;
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part4(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_982da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9831a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v37 = ((l.v369.wrapping_add(12_i64)) as i128);
            return Some(196);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(317);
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
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(167);
        }
        167 => {
            return Some(if ((l.v24 as i64) == 3_i64) { 168 } else { 310 });
        }
        168 => {
            return Some(if (((l.v387.wrapping_add(8_i64)).wrapping_add(168_i64)) == 2_i64) { 169 } else { 227 });
        }
        169 => {
            let _ = sub_44dd80(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64))]);
            return Some(if ((l.v369.wrapping_add(0_i64)) != 0_i64) { 170 } else { 225 });
        }
        170 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v35 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v35 == 0_i64) { 171 } else { 172 });
        }
        171 => {
            l.v35 = 6_i64;
            return Some(172);
        }
        172 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 173 } else { 174 });
        }
        173 => {
            l.v35 = 6_i64;
            return Some(174);
        }
        174 => {
            return Some(if (l.v22 == 1_i64) { 175 } else { 176 });
        }
        175 => {
            l.v28 = ((l.v22.wrapping_add(8_i64)) as u64);
            return Some(177);
        }
        176 => {
            l.v28 = (0_i64 as u64);
            return Some(177);
        }
        177 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 178 } else { 179 });
        }
        178 => {
            l.v41 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(180);
        }
        179 => {
            l.v41 = (0_i64 as u64);
            return Some(180);
        }
        180 => {
            l.v43 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v43 as i64)) { 181 } else { 183 });
        }
        181 => {
            return Some(666);
        }
        182 => {
            return Some(183);
        }
        183 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v44 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v45 = (((l.v44 as i64).wrapping_add((l.v41 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v43 as i64)) { 184 } else { 185 });
        }
        184 => {
            l.v46 = 0_i64;
            l.v33 = 0_i64;
            return Some(186);
        }
        185 => {
            l.v46 = (3_i64.wrapping_mul((l.v43 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v33 = (l.v5.wrapping_add(((24_i64.wrapping_mul((l.v43 as i64))).wrapping_add(8_i64))));
            l.v46 = (((((l.v46 as i64) >> 8) << 8) | (((if ((l.v45 as i64) > (l.v5.wrapping_add(((8_i64.wrapping_mul(l.v46)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(186);
        }
        186 => {
            l.v63 = ((l.v33.wrapping_add((l.v41 as i64))) as u64);
            l.v64 = (0_i64 as u64);
            return Some(if ((l.v46 & 1_i64) != 0_i64) { 187 } else { 188 });
        }
        187 => {
            l.v63 = (0_i64 as u64);
            return Some(188);
        }
        188 => {
            return Some(if ((l.v45 as i64) < (l.v41 as i64)) { 189 } else { 190 });
        }
        189 => {
            l.v63 = (0_i64 as u64);
            return Some(190);
        }
        190 => {
            return Some(if (l.v33 == 0_i64) { 191 } else { 192 });
        }
        191 => {
            l.v63 = (0_i64 as u64);
            return Some(192);
        }
        192 => {
            return Some(if ((l.v63 as i64) != 0_i64) { 193 } else { 223 });
        }
        193 => {
            l.v65 = (((l.v28 as i64).wrapping_add(((l.v35.wrapping_mul(((l.v22.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(6_i64)))) as u64);
            l.v66 = ((l.v35.wrapping_mul(((l.v22.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(6_i64));
            return Some(if (((l.v65 as i64) >= (l.v28 as i64)) && ((l.v65 as i64) <= (l.v44 as i64))) { 194 } else { 222 });
        }
        194 => {
            l.v26 = ((l.v28 as i64).wrapping_add((l.v63 as i64)));
            l.v34 = 1_i64;
            l.v25 = -1_i64;
            return Some(195);
        }
        195 => {
            l.v27 = (_mm_unpacklo_epi64(&[l.v66, l.v35]) as i128);
            l.v30 = (_mm_unpacklo_epi64(&[(l.v45 as i64), (l.v65 as i64)]) as i128);
            l.v32 = (_mm_unpacklo_epi64(&[(l.v64 as i64), l.v46]) as i128);
            l.v29 = (_mm_cvtsi32_si128(&[2_i64]).wrapping_add(0_i64));
            l.v37 = (0_i64 as i128);
            l.v4 = ((l.v365 as i64) as u64);
            return Some(196);
        }
        196 => {
            let _ = (l.v379, l.v34);
            let _ = ((l.v379.wrapping_add(8_i64)), l.v25);
            let _ = ((l.v379.wrapping_add(16_i64)), l.v26);
            l.v380 = ((l.v27 as i64) as i128);
            let _ = (((l.v381 as i64).wrapping_add(0_i64)), l.v29);
            let _ = (((l.v381 as i64).wrapping_add(1_i64)), (l.v28 as i64));
            let _ = (l.v382, (l.v30 as i64));
            let _ = ((l.v382.wrapping_add(16_i64)), l.v31);
            let _ = ((l.v382.wrapping_add(24_i64)), (l.v32 as i64));
            let _ = ((l.v382.wrapping_add(40_i64)), l.v33);
            let _ = _mm_storel_ps(&[(l.v382.wrapping_add(48_i64)), (l.v37 as i64)]);
            let _ = sub_982da0(&[l.v406, l.v379]);
            return Some(if ((l.v406.wrapping_add(0_i64)) == 1_i64) { 197 } else { 219 });
        }
        197 => {
            l.v394 = l.a1;
            let _ = sub_9831a0(&[l.v369, l.v379]);
            l.v115 = (-1_i64 as u64);
            return Some(if ((l.v369.wrapping_add(0_i64)) != -1_i64) { 198 } else { 199 });
        }
        198 => {
            l.v115 = (((l.v369.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            return Some(199);
        }
        199 => {
            l.v116 = 4_i64;
            return Some(if ((l.v115 as i64) >= 5_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part5(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_982da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9831a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v116 = (l.v115 as i64);
            return Some(201);
        }
        201 => {
            return Some(if (((16_i64.wrapping_mul(l.v116)) > 9223372036854775804_i64) || (((l.v115 as i64).wrapping_shr((60_i64 as u32))) != 0_i64)) { 202 } else { 204 });
        }
        202 => {
            return Some(1085);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v117 = malloc(&[(16_i64.wrapping_mul(l.v116))]);
            return Some(if (l.v117 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            let _ = sub_16c973(&[4_i64, (16_i64.wrapping_mul(l.v116))]);
            return Some(389);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v118 = l.v117;
            let _ = (l.v117, (l.v406.wrapping_add(1_i64)));
            let _ = ((l.v376 as i64), l.v116);
            let _ = (((l.v376 as i64).wrapping_add(1_i64)), l.v117);
            l.v377 = 1_i64;
            let _ = ((l.v369.wrapping_add(12_i64)), (l.v382.wrapping_add(40_i64)));
            let _ = ((l.v369.wrapping_add(10_i64)), (l.v382.wrapping_add(24_i64)));
            let _ = ((l.v369.wrapping_add(8_i64)), (l.v382.wrapping_add(8_i64)));
            l.v119 = (_mm_loadu_si128(&[l.v379]) as i128);
            l.v120 = (_mm_loadu_si128(&[(l.v379.wrapping_add(16_i64))]) as i128);
            l.v121 = (_mm_loadu_si128(&[((l.v380 as i64).wrapping_add(1_i64))]) as i128);
            let _ = ((l.v369.wrapping_add(6_i64)), _mm_loadu_si128(&[((l.v381 as i64).wrapping_add(1_i64))]));
            let _ = ((l.v369.wrapping_add(4_i64)), (l.v121 as i64));
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v120 as i64));
            let _ = (l.v369, (l.v119 as i64));
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), 1_i64);
            l.i = 0_i64;
            return Some(208);
        }
        208 => {
            return Some(if true { 209 } else { 218 });
        }
        209 => {
            let _ = sub_982da0(&[l.v386, l.v369]);
            return Some(if (l.v386 != 1_i64) { 211 } else { 213 });
        }
        210 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(208);
        }
        211 => {
            return Some(218);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v123 = ((l.v367 as i64).wrapping_add(0_i64));
            return Some(if (((l.v367 as i64).wrapping_add(0_i64)) == (l.v376 as i64)) { 214 } else { 217 });
        }
        214 => {
            let _ = sub_9831a0(&[l.v387, l.v369]);
            l.v124 = (l.v387.wrapping_add(1_i64));
            return Some(if (l.v387 == -1_i64) { 215 } else { 216 });
        }
        215 => {
            l.v124 = -1_i64;
            return Some(216);
        }
        216 => {
            let _ = sub_1925a0(&[(l.v376 as i64), ((l.v367 as i64).wrapping_add(0_i64)), l.v124, 4_i64, 16_i64]);
            l.v123 = ((l.v367 as i64).wrapping_add(0_i64));
            l.v118 = ((l.v376 as i64).wrapping_add(1_i64));
            return Some(217);
        }
        217 => {
            let _ = ((l.v118.wrapping_add((l.i.wrapping_add(1_i64)))), _mm_loadu_si128(&[(l.v386.wrapping_add(4_i64))]));
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v123.wrapping_add(1_i64)));
            l.v377 = (l.v123.wrapping_add(1_i64));
            return Some(208);
        }
        218 => {
            l.ptr = ((l.v376 as i64).wrapping_add(1_i64));
            l.v368 = (l.v376 as i64);
            l.a1 = l.v394;
            l.v4 = ((l.v365 as i64) as u64);
            return Some(220);
        }
        219 => {
            l.ptr = 0_i64;
            l.v368 = 0_i64;
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(220);
        }
        220 => {
            return Some(318);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(60);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(63);
        }
        226 => {
            return Some(227);
        }
        227 => {
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), l.v387);
            let _ = sub_44dd80(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64))]);
            return Some(if ((l.v369.wrapping_add(0_i64)) != 0_i64) { 228 } else { 257 });
        }
        228 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v6 = (((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v6 as i64) == 0_i64) { 229 } else { 230 });
        }
        229 => {
            l.v6 = (6_i64 as u64);
            return Some(230);
        }
        230 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 231 } else { 232 });
        }
        231 => {
            l.v6 = (6_i64 as u64);
            return Some(232);
        }
        232 => {
            return Some(if (l.v22 == 1_i64) { 233 } else { 234 });
        }
        233 => {
            l.v36 = ((l.v22.wrapping_add(8_i64)) as u64);
            return Some(235);
        }
        234 => {
            l.v36 = (0_i64 as u64);
            return Some(235);
        }
        235 => {
            l.v39 = ((l.v367 as i64).wrapping_add(0_i64));
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 236 } else { 237 });
        }
        236 => {
            l.v42 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(238);
        }
        237 => {
            l.v42 = (0_i64 as u64);
            return Some(238);
        }
        238 => {
            l.v47 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v47 as i64)) { 239 } else { 241 });
        }
        239 => {
            return Some(666);
        }
        _ => None,
    }
}

// split-helper 7/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part6(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v48 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v49 = (((l.v48 as i64).wrapping_add((l.v42 as i64))) as u64);
            return Some(if ((l.v4 as i64) <= (l.v47 as i64)) { 242 } else { 243 });
        }
        242 => {
            l.v52 = (0_i64 != 0_i64);
            l.v51 = 0_i64;
            return Some(244);
        }
        243 => {
            l.v50 = (3_i64.wrapping_mul((l.v47 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v51 = (l.v5.wrapping_add(((24_i64.wrapping_mul((l.v47 as i64))).wrapping_add(8_i64))));
            l.v52 = ((if ((l.v49 as i64) > (l.v5.wrapping_add(((8_i64.wrapping_mul(l.v50)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(244);
        }
        244 => {
            l.v67 = (l.v51.wrapping_add((l.v42 as i64)));
            return Some(if ((l.v52 as i64) != 0_i64) { 245 } else { 246 });
        }
        245 => {
            l.v67 = 0_i64;
            return Some(246);
        }
        246 => {
            return Some(if ((l.v49 as i64) < (l.v42 as i64)) { 247 } else { 248 });
        }
        247 => {
            l.v67 = 0_i64;
            return Some(248);
        }
        248 => {
            return Some(if (l.v51 == 0_i64) { 249 } else { 250 });
        }
        249 => {
            l.v67 = 0_i64;
            return Some(250);
        }
        250 => {
            return Some(if (l.v67 == 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(63);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v68 = (l.v22.wrapping_add(240_i64));
            return Some(if ((((l.v36 as i64).wrapping_add((((l.v6 as i64).wrapping_mul((l.v68.wrapping_sub(1_i64)))).wrapping_add(6_i64)))) < (l.v36 as i64)) || (((l.v36 as i64).wrapping_add((((l.v6 as i64).wrapping_mul((l.v68.wrapping_sub(1_i64)))).wrapping_add(6_i64)))) > (l.v48 as i64))) { 254 } else { 256 });
        }
        254 => {
            return Some(63);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v366 = ((((l.v6 as i64).wrapping_mul((l.v68.wrapping_sub(1_i64)))).wrapping_add(6_i64)) as u64);
            l.v383 = (l.v22.wrapping_add(240_i64));
            l.v368 = ((l.v36 as i64).wrapping_add(l.v67));
            return Some(258);
        }
        257 => {
            l.v383 = (l.v22.wrapping_add(240_i64));
            l.v368 = 0_i64;
            l.v39 = ((l.v367 as i64).wrapping_add(0_i64));
            return Some(258);
        }
        258 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v374 = (l.v22.wrapping_add(96_i64));
            let _ = sub_44de50(&[l.v369, l.v39, (l.v22.wrapping_add(160_i64))]);
            l.v69 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v22.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v35 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v35 == 0_i64) { 259 } else { 260 });
        }
        259 => {
            l.v35 = l.v69;
            return Some(260);
        }
        260 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 261 } else { 262 });
        }
        261 => {
            l.v35 = l.v69;
            return Some(262);
        }
        262 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 263 } else { 264 });
        }
        263 => {
            l.v70 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(265);
        }
        264 => {
            l.v70 = (0_i64 as u64);
            return Some(265);
        }
        265 => {
            l.v71 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v71 as i64)) { 266 } else { 268 });
        }
        266 => {
            return Some(666);
        }
        267 => {
            return Some(268);
        }
        268 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v72 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v73 = (((l.v72 as i64).wrapping_add((l.v70 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v71 as i64)) { 269 } else { 270 });
        }
        269 => {
            l.v76 = (0_i64 != 0_i64);
            l.v75 = 0_i64;
            return Some(271);
        }
        270 => {
            l.v74 = (3_i64.wrapping_mul((l.v71 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v75 = (l.v5.wrapping_add(((24_i64.wrapping_mul((l.v71 as i64))).wrapping_add(8_i64))));
            l.v76 = ((if ((l.v73 as i64) > (l.v5.wrapping_add(((8_i64.wrapping_mul(l.v74)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(271);
        }
        271 => {
            l.v77 = (l.v75.wrapping_add((l.v70 as i64)));
            return Some(if ((l.v76 as i64) != 0_i64) { 272 } else { 273 });
        }
        272 => {
            l.v77 = 0_i64;
            return Some(273);
        }
        273 => {
            return Some(if ((l.v73 as i64) < (l.v70 as i64)) { 274 } else { 275 });
        }
        274 => {
            l.v77 = 0_i64;
            return Some(275);
        }
        275 => {
            return Some(if (l.v75 == 0_i64) { 276 } else { 277 });
        }
        276 => {
            l.v77 = 0_i64;
            return Some(277);
        }
        277 => {
            return Some(if (l.v77 == 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(60);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part7(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44df10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9822c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v78 = ((l.v22.wrapping_add(152_i64)) as u64);
            l.v79 = ((((l.v374.wrapping_sub(1_i64)).wrapping_mul(l.v35)).wrapping_add(((l.v78 as i64).wrapping_add(l.v69)))) as u64);
            return Some(if (((l.v79 as i64) < (l.v78 as i64)) || ((l.v79 as i64) > (l.v72 as i64))) { 281 } else { 283 });
        }
        281 => {
            return Some(60);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v372 = (l.v22.wrapping_add(152_i64));
            l.v374 = (l.v374 as i64).wrapping_sub(1_i64) as i64;
            l.v373 = ((l.v79 as i64).wrapping_sub((l.v78 as i64)));
            l.v384 = (l.v6 as i64);
            l.v25 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v22.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            let _ = sub_44deb0(&[l.v369, ((l.v367 as i64).wrapping_add(0_i64)), (l.v22.wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v65 = (((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v65 as i64) == 0_i64) { 284 } else { 285 });
        }
        284 => {
            l.v65 = (6_i64 as u64);
            return Some(285);
        }
        285 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 286 } else { 287 });
        }
        286 => {
            l.v65 = (6_i64 as u64);
            return Some(287);
        }
        287 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 288 } else { 289 });
        }
        288 => {
            l.v80 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(290);
        }
        289 => {
            l.v80 = (0_i64 as u64);
            return Some(290);
        }
        290 => {
            l.v31 = l.v368;
            l.v96 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v96 as i64)) { 291 } else { 293 });
        }
        291 => {
            return Some(666);
        }
        292 => {
            return Some(293);
        }
        293 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v97 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v98 = (((l.v97 as i64).wrapping_add((l.v80 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v96 as i64)) { 294 } else { 295 });
        }
        294 => {
            l.v101 = (0_i64 != 0_i64);
            l.v100 = 0_i64;
            return Some(296);
        }
        295 => {
            l.v99 = (3_i64.wrapping_mul((l.v96 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v100 = (l.v371.wrapping_add(((24_i64.wrapping_mul((l.v96 as i64))).wrapping_add(8_i64))));
            l.v101 = ((if ((l.v98 as i64) > (l.v371.wrapping_add(((8_i64.wrapping_mul(l.v99)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(296);
        }
        296 => {
            l.v108 = (l.v100.wrapping_add((l.v80 as i64)));
            return Some(if ((l.v101 as i64) != 0_i64) { 297 } else { 298 });
        }
        297 => {
            l.v108 = 0_i64;
            return Some(298);
        }
        298 => {
            return Some(if ((l.v98 as i64) < (l.v80 as i64)) { 299 } else { 300 });
        }
        299 => {
            l.v108 = 0_i64;
            return Some(300);
        }
        300 => {
            return Some(if (l.v100 == 0_i64) { 301 } else { 302 });
        }
        301 => {
            l.v108 = 0_i64;
            return Some(302);
        }
        302 => {
            return Some(if (l.v108 == 0_i64) { 303 } else { 305 });
        }
        303 => {
            return Some(60);
        }
        304 => {
            return Some(305);
        }
        305 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v109 = ((l.v22.wrapping_add(104_i64)) as u64);
            l.v45 = ((((l.v65 as i64).wrapping_mul(l.v374)).wrapping_add(6_i64)) as u64);
            return Some(if ((((l.v109 as i64).wrapping_add((((l.v65 as i64).wrapping_mul(l.v374)).wrapping_add(6_i64)))) < (l.v109 as i64)) || (((l.v109 as i64).wrapping_add((((l.v65 as i64).wrapping_mul(l.v374)).wrapping_add(6_i64)))) > (l.v97 as i64))) { 306 } else { 308 });
        }
        306 => {
            return Some(60);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v26 = (l.v372.wrapping_add(l.v77));
            l.v28 = (((l.v109 as i64).wrapping_add(l.v108)) as u64);
            l.v34 = 1_i64;
            return Some(147);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(if ((l.v24 as i64) != 4_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(166);
        }
        312 => {
            return Some(313);
        }
        313 => {
            let _ = sub_9822c0(&[l.v369, l.v387, (l.v387.wrapping_add(8_i64)), l.v5, (l.v4 as i64)]);
            l.v25 = (l.v369.wrapping_add(0_i64));
            return Some(if ((l.v369.wrapping_add(0_i64)) != -2_i64) { 314 } else { 316 });
        }
        314 => {
            l.v26 = (l.v369.wrapping_add(1_i64));
            l.v27 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v28 = ((l.v369.wrapping_add(5_i64)) as u64);
            l.v29 = (l.v369.wrapping_add(4_i64));
            l.v30 = (_mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]) as i128);
            l.v31 = (l.v369.wrapping_add(8_i64));
            l.v32 = (_mm_loadu_si128(&[(l.v369.wrapping_add(9_i64))]) as i128);
            l.v33 = (l.v369.wrapping_add(11_i64));
            l.v34 = 4_i64;
            return Some(160);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v368 = -1_i64;
            return Some(318);
        }
        318 => {
            l.v5 = l.v371;
            return Some(319);
        }
        319 => {
            let _ = ((l.v379.wrapping_add(8_i64)), 0_i64);
            let _ = (l.v379, -9223372036854775803_i64);
            let _ = sub_44df10(&[(l.v376 as i64), l.v8, ((l.v378 as i64).wrapping_add(0_i64)), l.v379]);
            return Some(if ((l.v376 as i64) == 0_i64) { 320 } else { 323 });
        }
        _ => None,
    }
}

// split-helper 9/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part8(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97fad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_981d50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9822c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v384 = -1_i64;
            return Some(440);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v125 = ((((l.v376 as i64).wrapping_add(1_i64)).wrapping_add(265_i64)) as i32);
            return Some(if ((l.v125 as i64) != 2_i64) { 324 } else { 333 });
        }
        324 => {
            return Some(if ((l.v125 as i64) == 4_i64) { 325 } else { 329 });
        }
        325 => {
            let _ = sub_9822c0(&[l.v369, (l.v376 as i64), ((l.v376 as i64).wrapping_add(1_i64)), l.v5, (l.v4 as i64)]);
            l.v126 = 2_i64;
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u32) as i64) != -2_i64) { 326 } else { 327 });
        }
        326 => {
            let _ = ((l.v387.wrapping_add(96_i64)), (l.v369.wrapping_add(12_i64)));
            let _ = ((l.v387.wrapping_add(80_i64)), (l.v369.wrapping_add(10_i64)));
            let _ = ((l.v387.wrapping_add(64_i64)), (l.v369.wrapping_add(8_i64)));
            l.v127 = (_mm_loadu_si128(&[l.v369]) as i128);
            l.v128 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v129 = (_mm_loadu_si128(&[(l.v369.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v387.wrapping_add(48_i64)), _mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]));
            let _ = ((l.v387.wrapping_add(32_i64)), (l.v129 as i64));
            let _ = ((l.v387.wrapping_add(16_i64)), (l.v128 as i64));
            let _ = (l.v387, (l.v127 as i64));
            l.v126 = 1_i64;
            return Some(327);
        }
        327 => {
            return Some(336);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(if ((((l.v376 as i64).wrapping_add(1_i64)).wrapping_add(265_i64)) != 0_i64) { 330 } else { 331 });
        }
        330 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            let _ = sub_1724b0(&[0_i64, 71_i64, 0_i64]);
            return Some(333);
        }
        333 => {
            let _ = sub_981d50(&[l.v369, (l.v376 as i64), ((l.v376 as i64).wrapping_add(1_i64)), l.v5, (l.v4 as i64)]);
            l.v126 = 2_i64;
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u32) as i64) != -2_i64) { 334 } else { 335 });
        }
        334 => {
            let _ = ((l.v387.wrapping_add(96_i64)), (l.v369.wrapping_add(12_i64)));
            let _ = ((l.v387.wrapping_add(80_i64)), (l.v369.wrapping_add(10_i64)));
            let _ = ((l.v387.wrapping_add(64_i64)), (l.v369.wrapping_add(8_i64)));
            l.v130 = (_mm_loadu_si128(&[l.v369]) as i128);
            l.v131 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v132 = (_mm_loadu_si128(&[(l.v369.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v387.wrapping_add(48_i64)), _mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]));
            let _ = ((l.v387.wrapping_add(32_i64)), (l.v132 as i64));
            let _ = ((l.v387.wrapping_add(16_i64)), (l.v131 as i64));
            let _ = (l.v387, (l.v130 as i64));
            l.v126 = 0_i64;
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(if (l.v126 == 2_i64) { 337 } else { 339 });
        }
        337 => {
            return Some(321);
        }
        338 => {
            return Some(339);
        }
        339 => {
            let _ = ((l.v382.wrapping_add(48_i64)), (l.v387.wrapping_add(96_i64)));
            let _ = ((l.v382.wrapping_add(32_i64)), (l.v387.wrapping_add(80_i64)));
            let _ = ((l.v382.wrapping_add(16_i64)), (l.v387.wrapping_add(64_i64)));
            l.si128 = (_mm_load_si128(&[l.v387]) as i128);
            l.v140 = (_mm_load_si128(&[(l.v387.wrapping_add(16_i64))]) as i128);
            l.v141 = (_mm_load_si128(&[(l.v387.wrapping_add(32_i64))]) as i128);
            let _ = (l.v382, _mm_load_si128(&[(l.v387.wrapping_add(48_i64))]));
            l.v381 = ((l.v141 as i64) as i128);
            l.v380 = ((l.v140 as i64) as i128);
            let _ = ((l.v379.wrapping_add(8_i64)), (l.si128 as i64));
            let _ = (l.v379, l.v126);
            return Some(if (l.v126 == 1_i64) { 340 } else { 349 });
        }
        340 => {
            let _ = sub_97fad0(&[l.v369, (l.v379.wrapping_add(8_i64))]);
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 341 } else { 346 });
        }
        341 => {
            l.v142 = ((l.v369.wrapping_add(2_i64)) as u64);
            return Some(if (l.v379 != 1_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(354);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(367);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v392 = 2_i64;
            l.v384 = 0_i64;
            l.v383 = 0_i64;
            return Some(440);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v155 = (sub_97f8f0(&[(l.v379.wrapping_add(8_i64))]) as u64);
            return Some(if (((l.v155 as i64) & 1_i64) == 0_i64) { 350 } else { 352 });
        }
        350 => {
            return Some(347);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.v142 = (((((((l.v155 as i64) as u64) >> 8) as u8) as i64) | ((((l.v155 as i64) & 1095216660480_i64).wrapping_shl((16_i64 as u32))) | (((((((l.v155 as i64) as u64) >> 24) as u8) as i64).wrapping_shl((32_i64 as u32))) | ((((l.v155 as i64).wrapping_shr((8_i64 as u32))).wrapping_shl((8_i64 as u32))) & 16711680_i64)))) as u64);
            return Some(if (l.v379 != 1_i64) { 353 } else { 366 });
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) == -1_i64) { 355 } else { 364 });
        }
        355 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) == 0_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(1018);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v143 = l.a1;
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 359 } else { 360 });
        }
        359 => {
            l.v144 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(361);
        }
        _ => None,
    }
}

// split-helper 10/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part9(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_97fad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v144 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            return Some(361);
        }
        361 => {
            l.v188 = ((if ((l.v112 as i64) < 4_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(362);
        }
        362 => {
            l.v156 = (((l.v144 as i64).wrapping_sub(((l.v188 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(380);
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(377);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) == -1_i64) { 368 } else { 376 });
        }
        368 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) == 0_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(1018);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 372 } else { 373 });
        }
        372 => {
            l.v144 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(374);
        }
        373 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v144 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            return Some(374);
        }
        374 => {
            l.v143 = l.a1;
            l.v188 = ((if ((l.v112 as i64) < 8_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(362);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v143 = l.a1;
            l.v112 = ((l.v382.wrapping_add(48_i64)) as u64);
            l.v156 = (0_i64 as u64);
            return Some(if ((l.v382.wrapping_add(40_i64)) >= (l.v382.wrapping_add(48_i64))) { 378 } else { 379 });
        }
        378 => {
            l.v156 = (((l.v382.wrapping_add(40_i64)).wrapping_sub((l.v382.wrapping_add(48_i64)))) as u64);
            return Some(379);
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v189 = (((l.v156 as i64).wrapping_add(1_i64)) as u64);
            l.v190 = (-1_i64 as u64);
            return Some(if ((l.v189 as i64) != 0_i64) { 381 } else { 382 });
        }
        381 => {
            l.v190 = ((l.v189 as i64) as u64);
            return Some(382);
        }
        382 => {
            l.v191 = 4_i64;
            return Some(if ((l.v190 as i64) >= 5_i64) { 383 } else { 384 });
        }
        383 => {
            l.v191 = (l.v190 as i64);
            return Some(384);
        }
        384 => {
            l.v26 = (8_i64.wrapping_mul(l.v191));
            return Some(if (((8_i64.wrapping_mul(l.v191)) > 9223372036854775806_i64) || ((l.v190 as i64) > 2305843009213693951_i64)) { 385 } else { 387 });
        }
        385 => {
            return Some(1085);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v192 = malloc(&[(8_i64.wrapping_mul(l.v191))]);
            return Some(if (l.v192 == 0_i64) { 388 } else { 391 });
        }
        388 => {
            return Some(389);
        }
        389 => {
            let _ = sub_16c973(&[2_i64, l.v26]);
            return Some(1082);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v193 = l.v192;
            let _ = (l.v192, (l.v142 as i64));
            let _ = ((l.v376 as i64), l.v191);
            let _ = (((l.v376 as i64).wrapping_add(1_i64)), l.v192);
            l.v377 = 1_i64;
            let _ = ((l.v369.wrapping_add(12_i64)), (l.v382.wrapping_add(40_i64)));
            let _ = ((l.v369.wrapping_add(10_i64)), (l.v382.wrapping_add(24_i64)));
            let _ = ((l.v369.wrapping_add(8_i64)), (l.v382.wrapping_add(8_i64)));
            l.v194 = (_mm_loadu_si128(&[l.v379]) as i128);
            l.v195 = (_mm_loadu_si128(&[(l.v379.wrapping_add(16_i64))]) as i128);
            l.v196 = (_mm_loadu_si128(&[((l.v380 as i64).wrapping_add(1_i64))]) as i128);
            let _ = ((l.v369.wrapping_add(6_i64)), _mm_loadu_si128(&[((l.v381 as i64).wrapping_add(1_i64))]));
            let _ = ((l.v369.wrapping_add(4_i64)), (l.v196 as i64));
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v195 as i64));
            let _ = (l.v369, (l.v194 as i64));
            l.v197 = 1_i64;
            l.a1 = l.v143;
            l.v4 = ((l.v365 as i64) as u64);
            return Some(392);
        }
        392 => {
            return Some(if true { 393 } else { 404 });
        }
        393 => {
            l.v383 = l.v197;
            return Some(if ((l.v369.wrapping_add(0_i64)) != 1_i64) { 394 } else { 396 });
        }
        394 => {
            return Some(404);
        }
        395 => {
            return Some(396);
        }
        396 => {
            let _ = sub_97fad0(&[l.v386, (l.v369.wrapping_add(1_i64))]);
            return Some(if ((l.v386.wrapping_add(0_i64)) == 0_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(439);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v200 = ((l.v386.wrapping_add(2_i64)) as u64);
            l.v199 = l.v383;
            return Some(if (l.v383 == (l.v376 as i64)) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part10(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(409);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(403);
        }
        403 => {
            let _ = ((l.v193.wrapping_add(l.v199)), (l.v200 as i64));
            l.v197 = (l.v199.wrapping_add(1_i64));
            l.v377 = l.v197;
            return Some(392);
        }
        404 => {
            l.v201 = (sub_97f8f0(&[(l.v369.wrapping_add(1_i64))]) as u64);
            return Some(if (((l.v201 as i64) & 1_i64) != 0_i64) { 405 } else { 438 });
        }
        405 => {
            l.v200 = (((((((l.v201 as i64) as u64) >> 8) as u8) as i64) | ((((l.v201 as i64) & 1095216660480_i64).wrapping_shl((16_i64 as u32))) | (((((((l.v201 as i64) as u64) >> 24) as u8) as i64).wrapping_shl((32_i64 as u32))) | ((((l.v201 as i64).wrapping_shr((8_i64 as u32))).wrapping_shl((8_i64 as u32))) & 16711680_i64)))) as u64);
            l.v199 = l.v383;
            return Some(if (l.v383 != (l.v376 as i64)) { 406 } else { 408 });
        }
        406 => {
            return Some(403);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(if ((l.v369.wrapping_add(0_i64)) == 1_i64) { 410 } else { 424 });
        }
        410 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) == -1_i64) { 411 } else { 423 });
        }
        411 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 412 } else { 414 });
        }
        412 => {
            return Some(1018);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 415 } else { 416 });
        }
        415 => {
            l.v202 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v203 = ((if (({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } }) < 8_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(417);
        }
        416 => {
            l.v202 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            l.v203 = ((if (({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } }) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(417);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v205 = (l.v202.wrapping_sub(((l.v203 as i64).wrapping_sub(1_i64))));
            return Some(419);
        }
        419 => {
            l.v206 = -1_i64;
            l.v207 = (l.v205.wrapping_add(1_i64));
            return Some(if (l.v207 != 0_i64) { 420 } else { 421 });
        }
        420 => {
            l.v206 = l.v207;
            return Some(421);
        }
        421 => {
            l.v198 = l.v383;
            let _ = sub_1925a0(&[(l.v376 as i64), l.v383, l.v206, 2_i64, 8_i64]);
            l.v199 = l.v198;
            l.v193 = ((l.v376 as i64).wrapping_add(1_i64));
            return Some(403);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(434);
        }
        424 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) == -1_i64) { 425 } else { 433 });
        }
        425 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 426 } else { 428 });
        }
        426 => {
            return Some(1018);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 429 } else { 430 });
        }
        429 => {
            l.v202 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v204 = (({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } }) as u64);
            return Some(431);
        }
        430 => {
            l.v204 = (({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } }) as u64);
            l.v202 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            return Some(431);
        }
        431 => {
            l.v203 = ((if ((l.v204 as i64) < 4_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(418);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v205 = 0_i64;
            return Some(if ((l.v369.wrapping_add(12_i64)) >= (((l.v369.wrapping_add(13_i64)) as u32) as i64)) { 435 } else { 436 });
        }
        435 => {
            l.v205 = ((l.v369.wrapping_add(12_i64)).wrapping_sub((((l.v369.wrapping_add(13_i64)) as u32) as i64)));
            return Some(436);
        }
        436 => {
            return Some(419);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v392 = ((l.v376 as i64).wrapping_add(1_i64));
            l.v384 = (l.v376 as i64);
            l.v5 = l.v371;
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part11(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtepi32_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44df10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97fad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_981d50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9822c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_982830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = ((l.v379.wrapping_add(8_i64)), 0_i64);
            let _ = (l.v379, -9223372036854775802_i64);
            let _ = sub_44df10(&[(l.v376 as i64), l.v8, ((l.v378 as i64).wrapping_add(0_i64)), l.v379]);
            return Some(if ((l.v376 as i64) == 0_i64) { 441 } else { 443 });
        }
        441 => {
            l.v137 = -1_i64;
            l.v138 = ((l.v385 as i64) as u64);
            return Some(470);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(match (((l.v376 as i64).wrapping_add(1_i64)).wrapping_add(265_i64)) {
                0_i64 => 445, /* serde enum PrefabGen::CustomAsset */
                2_i64 => 447, /* serde enum PrefabGen::LoadObj */
                4_i64 => 451, /* serde enum PrefabGen::Unknown */
                6_i64 => 455, /* unrecovered variant at 0x976a30 */
                _ => 1309, /* unrecovered default arm at 0x976a30 */
            });
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(332);
        }
        446 => {
            return Some(447);
        }
        447 => {
            let _ = sub_981d50(&[l.v369, (l.v376 as i64), ((l.v376 as i64).wrapping_add(1_i64)), l.v5, (l.v4 as i64)]);
            l.v133 = -1_i64;
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u32) as i64) != -2_i64) { 448 } else { 449 });
        }
        448 => {
            let _ = ((l.v387.wrapping_add(96_i64)), (l.v369.wrapping_add(12_i64)));
            let _ = ((l.v387.wrapping_add(80_i64)), (l.v369.wrapping_add(10_i64)));
            let _ = ((l.v387.wrapping_add(64_i64)), (l.v369.wrapping_add(8_i64)));
            l.v134 = (_mm_loadu_si128(&[l.v369]) as i128);
            l.v135 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v136 = (_mm_loadu_si128(&[(l.v369.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v387.wrapping_add(48_i64)), _mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]));
            let _ = ((l.v387.wrapping_add(32_i64)), (l.v136 as i64));
            let _ = ((l.v387.wrapping_add(16_i64)), (l.v135 as i64));
            let _ = (l.v387, (l.v134 as i64));
            l.v133 = 0_i64;
            return Some(449);
        }
        449 => {
            return Some(458);
        }
        450 => {
            return Some(451);
        }
        451 => {
            let _ = sub_9822c0(&[l.v369, (l.v376 as i64), ((l.v376 as i64).wrapping_add(1_i64)), l.v5, (l.v4 as i64)]);
            l.v133 = -1_i64;
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u32) as i64) != -2_i64) { 452 } else { 453 });
        }
        452 => {
            let _ = ((l.v387.wrapping_add(96_i64)), (l.v369.wrapping_add(12_i64)));
            let _ = ((l.v387.wrapping_add(80_i64)), (l.v369.wrapping_add(10_i64)));
            let _ = ((l.v387.wrapping_add(64_i64)), (l.v369.wrapping_add(8_i64)));
            l.v148 = (_mm_loadu_si128(&[l.v369]) as i128);
            l.v149 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v150 = (_mm_loadu_si128(&[(l.v369.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v387.wrapping_add(48_i64)), _mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]));
            let _ = ((l.v387.wrapping_add(32_i64)), (l.v150 as i64));
            let _ = ((l.v387.wrapping_add(16_i64)), (l.v149 as i64));
            let _ = (l.v387, (l.v148 as i64));
            l.v133 = 1_i64;
            return Some(453);
        }
        453 => {
            return Some(458);
        }
        454 => {
            return Some(455);
        }
        455 => {
            let _ = sub_982830(&[l.v369, (l.v376 as i64), ((l.v376 as i64).wrapping_add(1_i64)), l.v5, (l.v4 as i64)]);
            l.v133 = -1_i64;
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u32) as i64) != -2_i64) { 456 } else { 457 });
        }
        456 => {
            let _ = ((l.v387.wrapping_add(96_i64)), (l.v369.wrapping_add(12_i64)));
            let _ = ((l.v387.wrapping_add(80_i64)), (l.v369.wrapping_add(10_i64)));
            let _ = ((l.v387.wrapping_add(64_i64)), (l.v369.wrapping_add(8_i64)));
            l.v145 = (_mm_loadu_si128(&[l.v369]) as i128);
            l.v146 = (_mm_loadu_si128(&[(l.v369.wrapping_add(2_i64))]) as i128);
            l.v147 = (_mm_loadu_si128(&[(l.v369.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v387.wrapping_add(48_i64)), _mm_loadu_si128(&[(l.v369.wrapping_add(6_i64))]));
            let _ = ((l.v387.wrapping_add(32_i64)), (l.v147 as i64));
            let _ = ((l.v387.wrapping_add(16_i64)), (l.v146 as i64));
            let _ = (l.v387, (l.v145 as i64));
            l.v133 = 2_i64;
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v138 = ((l.v385 as i64) as u64);
            l.v114 = (l.v370 as u64);
            l.v113 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (l.v133 == -1_i64) { 459 } else { 464 });
        }
        459 => {
            l.v137 = -1_i64;
            return Some(if ((l.v385 as i64) < 192153584101141163_i64) { 460 } else { 462 });
        }
        460 => {
            return Some(598);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(1085);
        }
        463 => {
            return Some(464);
        }
        464 => {
            let _ = ((l.v382.wrapping_add(48_i64)), (l.v387.wrapping_add(96_i64)));
            let _ = ((l.v382.wrapping_add(32_i64)), (l.v387.wrapping_add(80_i64)));
            let _ = ((l.v382.wrapping_add(16_i64)), (l.v387.wrapping_add(64_i64)));
            l.v151 = (_mm_load_si128(&[l.v387]) as i128);
            l.v152 = (_mm_load_si128(&[(l.v387.wrapping_add(16_i64))]) as i128);
            l.v153 = (_mm_load_si128(&[(l.v387.wrapping_add(32_i64))]) as i128);
            let _ = (l.v382, _mm_load_si128(&[(l.v387.wrapping_add(48_i64))]));
            l.v381 = ((l.v153 as i64) as i128);
            l.v380 = ((l.v152 as i64) as i128);
            let _ = ((l.v379.wrapping_add(8_i64)), (l.v151 as i64));
            let _ = (l.v379, l.v133);
            return Some(if (l.v133 == 0_i64) { 465 } else { 475 });
        }
        465 => {
            l.v157 = (sub_97f8f0(&[(l.v379.wrapping_add(8_i64))]) as u64);
            return Some(if (((l.v157 as i64) & 1_i64) != 0_i64) { 466 } else { 468 });
        }
        466 => {
            l.v114 = (((((l.v157 as i64) as u64) >> 32) as i64) as u64);
            l.v154 = (_mm_mul_ps(&[_mm_cvtepi32_ps(&[_mm_insert_epi16(&[_mm_insert_epi16(&[_mm_insert_epi16(&[_mm_cvtsi32_si128(&[(((((l.v157 as i64) as u64) >> 8) as u8) as i64)]), (((((l.v157 as i64) as u64) >> 16) as u8) as i64), 2_i64]), (((((l.v157 as i64) as u64) >> 24) as u8) as i64), 4_i64]), (((((l.v157 as i64) as u64) >> 32) as u8) as i64), 6_i64])]), 0_i64]) as i128);
            return Some(485);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(469);
        }
        469 => {
            l.v390 = 4_i64;
            l.v137 = 0_i64;
            l.v374 = 0_i64;
            return Some(470);
        }
        470 => {
            l.v114 = (l.v370 as u64);
            l.v113 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v138 as i64) < 192153584101141163_i64) { 471 } else { 473 });
        }
        471 => {
            return Some(598);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(1085);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(if (l.v133 == 1_i64) { 476 } else { 481 });
        }
        476 => {
            let _ = sub_97fad0(&[l.v369, (l.v379.wrapping_add(8_i64))]);
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 477 } else { 479 });
        }
        477 => {
            l.v154 = (_mm_mul_ps(&[_mm_cvtepi32_ps(&[_mm_unpacklo_epi16(&[_mm_loadl_epi64(&[(l.v369.wrapping_add(2_i64))]), 0_i64])]), 0_i64]) as i128);
            return Some(485);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(469);
        }
        _ => None,
    }
}

// split-helper 13/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part12(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_97fbb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            let _ = sub_97fbb0(&[l.v369, (l.v379.wrapping_add(8_i64))]);
            return Some(if ((((l.v369.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 482 } else { 484 });
        }
        482 => {
            return Some(469);
        }
        483 => {
            return Some(484);
        }
        484 => {
            l.v154 = ((l.v369.wrapping_add(4_i64)) as i128);
            return Some(485);
        }
        485 => {
            return Some(if (l.v379 == 2_i64) { 486 } else { 500 });
        }
        486 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) == -1_i64) { 487 } else { 495 });
        }
        487 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) == 0_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(1018);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v180 = l.a1;
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 491 } else { 492 });
        }
        491 => {
            l.v158 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(493);
        }
        492 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v158 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            return Some(493);
        }
        493 => {
            l.v262 = ((if ((l.v112 as i64) < 16_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(522);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(496);
        }
        496 => {
            l.v180 = l.a1;
            l.v112 = ((l.v382.wrapping_add(48_i64)) as u64);
            l.v181 = (0_i64 as u64);
            return Some(if ((l.v382.wrapping_add(40_i64)) >= (l.v382.wrapping_add(48_i64))) { 497 } else { 498 });
        }
        497 => {
            l.v181 = (((l.v382.wrapping_add(40_i64)).wrapping_sub((l.v382.wrapping_add(48_i64)))) as u64);
            return Some(498);
        }
        498 => {
            return Some(523);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(if (l.v379 != 1_i64) { 501 } else { 512 });
        }
        501 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) == -1_i64) { 502 } else { 510 });
        }
        502 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) == 0_i64) { 503 } else { 505 });
        }
        503 => {
            return Some(1018);
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v180 = l.a1;
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 506 } else { 507 });
        }
        506 => {
            l.v158 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(508);
        }
        507 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v158 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            return Some(508);
        }
        508 => {
            l.v262 = ((if ((l.v112 as i64) < 4_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(522);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(496);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) != -1_i64) { 513 } else { 515 });
        }
        513 => {
            return Some(496);
        }
        514 => {
            return Some(515);
        }
        515 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) == 0_i64) { 516 } else { 518 });
        }
        516 => {
            return Some(1018);
        }
        517 => {
            return Some(518);
        }
        518 => {
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 519 } else { 520 });
        }
        519 => {
            l.v158 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(521);
        }
        _ => None,
    }
}

// split-helper 14/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part13(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtepi32_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97fad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v158 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            return Some(521);
        }
        521 => {
            l.v180 = l.a1;
            l.v262 = ((if ((l.v112 as i64) < 8_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(522);
        }
        522 => {
            l.v181 = (((l.v158 as i64).wrapping_sub(((l.v262 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(523);
        }
        523 => {
            l.v263 = (((l.v181 as i64).wrapping_add(1_i64)) as u64);
            l.v264 = (-1_i64 as u64);
            return Some(if ((l.v263 as i64) != 0_i64) { 524 } else { 525 });
        }
        524 => {
            l.v264 = ((l.v263 as i64) as u64);
            return Some(525);
        }
        525 => {
            l.v265 = 4_i64;
            return Some(if ((l.v264 as i64) >= 5_i64) { 526 } else { 527 });
        }
        526 => {
            l.v265 = (l.v264 as i64);
            return Some(527);
        }
        527 => {
            l.v159 = ((16_i64.wrapping_mul(l.v265)) as u64);
            return Some(if (((16_i64.wrapping_mul(l.v265)) > 9223372036854775804_i64) || (((l.v264 as i64).wrapping_shr((60_i64 as u32))) != 0_i64)) { 528 } else { 530 });
        }
        528 => {
            return Some(1085);
        }
        529 => {
            return Some(530);
        }
        530 => {
            l.v378 = ((l.v154 as i64) as i128);
            l.v266 = malloc(&[(16_i64.wrapping_mul(l.v265))]);
            return Some(if (l.v266 == 0_i64) { 531 } else { 533 });
        }
        531 => {
            return Some(1253);
        }
        532 => {
            return Some(533);
        }
        533 => {
            l.v267 = l.v266;
            let _ = (l.v266, (l.v378 as i64));
            let _ = ((l.v376 as i64), l.v265);
            let _ = (((l.v376 as i64).wrapping_add(1_i64)), l.v266);
            l.v377 = 1_i64;
            let _ = ((l.v369.wrapping_add(12_i64)), (l.v382.wrapping_add(40_i64)));
            let _ = ((l.v369.wrapping_add(10_i64)), (l.v382.wrapping_add(24_i64)));
            let _ = ((l.v369.wrapping_add(8_i64)), (l.v382.wrapping_add(8_i64)));
            l.v268 = (_mm_loadu_si128(&[(l.v379.wrapping_add(16_i64))]) as i128);
            l.v269 = (_mm_loadu_si128(&[((l.v380 as i64).wrapping_add(1_i64))]) as i128);
            let _ = ((l.v369.wrapping_add(6_i64)), _mm_loadu_si128(&[((l.v381 as i64).wrapping_add(1_i64))]));
            let _ = ((l.v369.wrapping_add(4_i64)), (l.v269 as i64));
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v268 as i64));
            let _ = (l.v369, l.v379);
            l.v374 = 1_i64;
            l.v270 = 0_i64;
            return Some(534);
        }
        534 => {
            return Some(if ((l.v369.wrapping_add(0_i64)) != 2_i64) { 535 } else { 589 });
        }
        535 => {
            return Some(if ((l.v369.wrapping_add(0_i64)) == 1_i64) { 536 } else { 540 });
        }
        536 => {
            let _ = sub_97fad0(&[l.v386, (l.v369.wrapping_add(1_i64))]);
            return Some(if ((l.v386.wrapping_add(0_i64)) == 0_i64) { 537 } else { 539 });
        }
        537 => {
            return Some(593);
        }
        538 => {
            return Some(539);
        }
        539 => {
            l.v272 = (_mm_mul_ps(&[_mm_cvtepi32_ps(&[_mm_unpacklo_epi16(&[_mm_loadl_epi64(&[(l.v386.wrapping_add(2_i64))]), 0_i64])]), 0_i64]) as i128);
            return Some(544);
        }
        540 => {
            l.v273 = sub_97f8f0(&[(l.v369.wrapping_add(1_i64))]);
            l.v113 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v273 & 1_i64) == 0_i64) { 541 } else { 543 });
        }
        541 => {
            return Some(594);
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v272 = (_mm_mul_ps(&[_mm_cvtepi32_ps(&[_mm_insert_epi16(&[_mm_insert_epi16(&[_mm_insert_epi16(&[_mm_cvtsi32_si128(&[((((l.v273 as u64) >> 8) as u8) as i64)]), ((((l.v273 as u64) >> 16) as u8) as i64), 2_i64]), ((((l.v273 as u64) >> 24) as u8) as i64), 4_i64]), ((((l.v273 as u64) >> 32) as u8) as i64), 6_i64])]), 0_i64]) as i128);
            return Some(544);
        }
        544 => {
            return Some(545);
        }
        545 => {
            l.v271 = l.v374;
            return Some(if (l.v374 != (l.v376 as i64)) { 546 } else { 548 });
        }
        546 => {
            return Some(588);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(if ((l.v369.wrapping_add(0_i64)) == 2_i64) { 549 } else { 559 });
        }
        549 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) != -1_i64) { 550 } else { 552 });
        }
        550 => {
            return Some(572);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 553 } else { 555 });
        }
        553 => {
            return Some(1018);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 556 } else { 557 });
        }
        556 => {
            l.v274 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v276 = (({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } }) as u64);
            return Some(558);
        }
        557 => {
            l.v276 = (({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } }) as u64);
            l.v274 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            return Some(558);
        }
        558 => {
            l.v275 = ((if ((l.v276 as i64) < 16_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(584);
        }
        559 => {
            return Some(if ((l.v369.wrapping_add(0_i64)) == 1_i64) { 560 } else { 570 });
        }
        _ => None,
    }
}

// split-helper 15/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part14(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97fbb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) != -1_i64) { 561 } else { 563 });
        }
        561 => {
            return Some(572);
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 564 } else { 566 });
        }
        564 => {
            return Some(1018);
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 567 } else { 568 });
        }
        567 => {
            l.v274 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v275 = ((if (({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } }) < 8_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(569);
        }
        568 => {
            l.v274 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            l.v275 = ((if (({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } }) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(569);
        }
        569 => {
            return Some(583);
        }
        570 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) != -1_i64) { 571 } else { 576 });
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v278 = 0_i64;
            return Some(if ((l.v369.wrapping_add(12_i64)) >= (((l.v369.wrapping_add(13_i64)) as u32) as i64)) { 573 } else { 574 });
        }
        573 => {
            l.v278 = ((l.v369.wrapping_add(12_i64)).wrapping_sub((((l.v369.wrapping_add(13_i64)) as u32) as i64)));
            return Some(574);
        }
        574 => {
            return Some(585);
        }
        575 => {
            return Some(576);
        }
        576 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 577 } else { 579 });
        }
        577 => {
            return Some(1018);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 580 } else { 581 });
        }
        580 => {
            l.v274 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v277 = (({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } }) as u64);
            return Some(582);
        }
        581 => {
            l.v277 = (({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } }) as u64);
            l.v274 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            return Some(582);
        }
        582 => {
            l.v275 = ((if ((l.v277 as i64) < 4_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(583);
        }
        583 => {
            return Some(584);
        }
        584 => {
            l.v278 = (l.v274.wrapping_sub(((l.v275 as i64).wrapping_sub(1_i64))));
            return Some(585);
        }
        585 => {
            l.v378 = ((l.v272 as i64) as i128);
            l.v279 = -1_i64;
            l.v280 = (l.v278.wrapping_add(1_i64));
            return Some(if (l.v280 != 0_i64) { 586 } else { 587 });
        }
        586 => {
            l.v279 = l.v280;
            return Some(587);
        }
        587 => {
            l.v281 = l.v374;
            let _ = sub_1925a0(&[(l.v376 as i64), l.v374, l.v279, 4_i64, 16_i64]);
            l.v271 = l.v281;
            l.v267 = ((l.v376 as i64).wrapping_add(1_i64));
            l.v272 = ((l.v378 as i64) as i128);
            return Some(588);
        }
        588 => {
            let _ = ((l.v267.wrapping_add((l.v270.wrapping_add(1_i64)))), (l.v272 as i64));
            l.v374 = (l.v271.wrapping_add(1_i64));
            l.v377 = (l.v271.wrapping_add(1_i64));
            l.v270 = (l.v270 as i64).wrapping_add(1_i64) as i64;
            return Some(534);
        }
        589 => {
            let _ = sub_97fbb0(&[l.v386, (l.v369.wrapping_add(1_i64))]);
            return Some(if ((l.v386.wrapping_add(0_i64)) != 0_i64) { 590 } else { 592 });
        }
        590 => {
            l.v272 = ((l.v386.wrapping_add(4_i64)) as i128);
            return Some(545);
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(593);
        }
        593 => {
            l.v113 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(594);
        }
        594 => {
            l.v390 = ((l.v376 as i64).wrapping_add(1_i64));
            l.v137 = (l.v376 as i64);
            l.a1 = l.v180;
            l.v114 = (l.v370 as u64);
            return Some(if ((l.v138 as i64) >= 192153584101141163_i64) { 595 } else { 597 });
        }
        595 => {
            return Some(1085);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v394 = l.a1;
            l.v159 = ((48_i64.wrapping_mul((l.v138 as i64))) as u64);
            l.v397 = l.v137;
            return Some(if ((48_i64.wrapping_mul((l.v138 as i64))) != 0_i64) { 599 } else { 603 });
        }
        599 => {
            l.v160 = malloc(&[(48_i64.wrapping_mul((l.v138 as i64)))]);
            return Some(if (l.v160 == 0_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part15(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(1253);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v161 = ((l.v138 as i64) as u64);
            l.v114 = (l.v370 as u64);
            l.v113 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(604);
        }
        603 => {
            l.v160 = 0_i64;
            l.v161 = (0_i64 as u64);
            return Some(604);
        }
        604 => {
            let _ = (l.v386, (l.v161 as i64));
            let _ = ((l.v386.wrapping_add(8_i64)), l.v160);
            let _ = ((l.v386.wrapping_add(16_i64)), 0_i64);
            return Some(if ((l.v138 as i64) != 0_i64) { 605 } else { 627 });
        }
        605 => {
            l.v162 = l.v403;
            l.v163 = ((l.v404 as i64) as u64);
            l.v164 = 0_i64;
            l.v165 = l.ptr;
            l.v166 = (0_i64 as u64);
            let _ = (((l.v378 as i64).wrapping_add(0_i64)), (l.v404 as i64));
            return Some(606);
        }
        606 => {
            return Some(if ((l.v163 as i64) == (l.v166 as i64)) { 607 } else { 608 });
        }
        607 => {
            let _ = sub_172658(&[(l.v163 as i64), (l.v163 as i64), 0_i64]);
            return Some(608);
        }
        608 => {
            return Some(if ((l.v389 == -1_i64) || ((l.v166 as i64) >= (l.v114 as i64))) { 609 } else { 616 });
        }
        609 => {
            l.v396 = (0_i64 as i32);
            l.v395 = 0_i64;
            return Some(if (l.v391 != -1_i64) { 610 } else { 615 });
        }
        610 => {
            return Some(611);
        }
        611 => {
            l.v167 = 0_i64;
            return Some(if ((l.v166 as i64) < (l.v375 as i64)) { 612 } else { 613 });
        }
        612 => {
            l.v167 = (l.v400.wrapping_add((l.v166 as i64)));
            return Some(613);
        }
        613 => {
            return Some(621);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(620);
        }
        616 => {
            l.v396 = ((l.v399.wrapping_add((l.v164.wrapping_add(8_i64)))) as i32);
            l.v395 = (l.v399.wrapping_add(l.v164));
            return Some(if (l.v391 != -1_i64) { 617 } else { 619 });
        }
        617 => {
            return Some(611);
        }
        618 => {
            return Some(619);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v167 = 0_i64;
            return Some(621);
        }
        621 => {
            l.v168 = 0_i64;
            return Some(if ((l.v368 != -1_i64) && ((l.v166 as i64) < (l.v113 as i64))) { 622 } else { 623 });
        }
        622 => {
            let _ = (l.v379, _mm_loadu_si128(&[l.v165]));
            l.v168 = l.v379;
            return Some(623);
        }
        623 => {
            l.v112 = ((l.v162.wrapping_add(l.v164)) as u64);
            let _ = (l.v387, l.v168);
            let _ = ((l.v369.wrapping_add(0_i64)), (l.v162.wrapping_add(l.v164)));
            let _ = ((((l.v369.wrapping_add(1_i64)) as u32) as i64), (l.v162.wrapping_add((l.v164.wrapping_add(8_i64)))));
            let _ = (((((l.v369.wrapping_add(2_i64)) as u64) >> 32) as i64), (l.v396 as i64));
            let _ = (((l.v369.wrapping_add(1_i64)).wrapping_add(4_i64)), l.v395);
            return Some(if ((l.v166 as i64) == l.v386) { 624 } else { 625 });
        }
        624 => {
            let _ = sub_193520(&[l.v386]);
            l.v163 = (((l.v378 as i64).wrapping_add(0_i64)) as u64);
            l.v113 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            l.v114 = (l.v370 as u64);
            l.v160 = (l.v386.wrapping_add(8_i64));
            return Some(625);
        }
        625 => {
            l.v166 = (l.v166 as i64).wrapping_add(1_i64) as u64;
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | (((l.v369.wrapping_add(2_i64)) as u32) as i64))) as u64);
            let _ = qmemcpy(&[(l.v160.wrapping_add((4_i64.wrapping_mul(l.v164)))), l.v369, 24_i64]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v160.wrapping_add(((4_i64.wrapping_mul(l.v164)).wrapping_add(24_i64)))), l.v167);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v160.wrapping_add(((4_i64.wrapping_mul(l.v164)).wrapping_add(32_i64)))), _mm_load_si128(&[l.v387]));
            let _ = ((l.v386.wrapping_add(16_i64)), (l.v166 as i64));
            l.v165 = (l.v165 as i64).wrapping_add(1_i64) as i64;
            l.v164 = (l.v164 as i64).wrapping_add(12_i64);
            return Some(if ((l.v385 as i64) != (l.v166 as i64)) { 606 } else { 626 });
        }
        626 => {
            return Some(627);
        }
        627 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v169 = (((l.nmemb as i64).wrapping_add(24_i64)) as u64);
            l.v170 = l.v371;
            l.v171 = 9223372036854775804_i64;
            return Some(if (((l.v169 as i64).wrapping_add(56_i64)) == 1_i64) { 628 } else { 1097 });
        }
        628 => {
            l.v172 = (l.nmemb as i64);
            l.v173 = (((l.v169 as i64).wrapping_add(60_i64)) as u64);
            return Some(if (((l.nmemb as i64).wrapping_add(48_i64)) <= (l.v173 as i64)) { 629 } else { 630 });
        }
        629 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(630);
        }
        630 => {
            l.v174 = (l.v172.wrapping_add(40_i64));
            l.v175 = (272_i64.wrapping_mul((l.v173 as i64)));
            l.v176 = (l.v174.wrapping_add(((272_i64.wrapping_mul((l.v173 as i64))).wrapping_add(265_i64))));
            l.v177 = (l.v175.wrapping_add(l.v174));
            return Some(match l.v176 {
                0_i64 => 632, /* serde enum PrefabGen::CustomAsset */
                2_i64 => 634, /* serde enum PrefabGen::LoadObj */
                4_i64 => 747, /* serde enum PrefabGen::Unknown */
                5_i64 => 862, /* unrecovered variant at 0x976a30 */
                _ => 1095, /* unrecovered default arm at 0x976a30 */
            });
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(332);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(if ((l.v177.wrapping_add(168_i64)) == 2_i64) { 635 } else { 667 });
        }
        635 => {
            let _ = sub_44dd80(&[l.v369, (l.nmemb as i64), l.v177]);
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | (((l.v369.wrapping_add(0_i64)) as u32) as i64))) as u64);
            return Some(if ((l.v369.wrapping_add(0_i64)) == 0_i64) { 636 } else { 638 });
        }
        636 => {
            return Some(1096);
        }
        637 => {
            return Some(638);
        }
        638 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v178 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v178 == 0_i64) { 639 } else { 640 });
        }
        639 => {
            l.v178 = 1_i64;
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part16(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 641 } else { 642 });
        }
        641 => {
            l.v178 = 1_i64;
            return Some(642);
        }
        642 => {
            return Some(if (l.v177 == 1_i64) { 643 } else { 644 });
        }
        643 => {
            l.v179 = ((l.v177.wrapping_add(8_i64)) as u64);
            return Some(645);
        }
        644 => {
            l.v179 = (0_i64 as u64);
            return Some(645);
        }
        645 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 646 } else { 647 });
        }
        646 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(648);
        }
        647 => {
            l.v112 = (0_i64 as u64);
            return Some(648);
        }
        648 => {
            l.v213 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) > (l.v213 as i64)) { 649 } else { 665 });
        }
        649 => {
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v114 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v213 as i64)) { 650 } else { 651 });
        }
        650 => {
            l.v209 = 0_i64;
            l.v113 = (0_i64 as u64);
            return Some(652);
        }
        651 => {
            l.v209 = (3_i64.wrapping_mul((l.v213 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v213 as i64))).wrapping_add(8_i64)))) as u64);
            l.v209 = (((((l.v209 as i64) >> 8) << 8) | (((if ((l.v114 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v209)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(652);
        }
        652 => {
            l.v234 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            l.v222 = (0_i64 as u64);
            return Some(if ((l.v209 & 1_i64) != 0_i64) { 653 } else { 654 });
        }
        653 => {
            l.v234 = (0_i64 as u64);
            return Some(654);
        }
        654 => {
            return Some(if ((l.v114 as i64) < (l.v112 as i64)) { 655 } else { 656 });
        }
        655 => {
            l.v234 = (0_i64 as u64);
            return Some(656);
        }
        656 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 657 } else { 658 });
        }
        657 => {
            l.v234 = (0_i64 as u64);
            return Some(658);
        }
        658 => {
            return Some(if ((l.v234 as i64) != 0_i64) { 659 } else { 663 });
        }
        659 => {
            l.v112 = (((l.v179 as i64).wrapping_add(((l.v178.wrapping_mul(((l.v177.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(1_i64)))) as u64);
            l.v223 = ((l.v178.wrapping_mul(((l.v177.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(1_i64));
            return Some(if (((l.v112 as i64) >= (l.v179 as i64)) && ((l.v112 as i64) <= (l.v161 as i64))) { 660 } else { 662 });
        }
        660 => {
            l.v224 = (((l.v179 as i64).wrapping_add((l.v234 as i64))) as u64);
            l.v235 = -1_i64;
            l.v225 = 0_i64;
            return Some(968);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(1090);
        }
        664 => {
            return Some(665);
        }
        665 => {
            return Some(666);
        }
        666 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(667);
        }
        667 => {
            let _ = sub_44dd80(&[l.v369, (l.nmemb as i64), l.v177]);
            return Some(if ((l.v369.wrapping_add(0_i64)) == 0_i64) { 668 } else { 670 });
        }
        668 => {
            l.v375 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v171 = 0_i64;
            return Some(695);
        }
        669 => {
            return Some(670);
        }
        670 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v184 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v184 == 0_i64) { 671 } else { 672 });
        }
        671 => {
            l.v184 = 1_i64;
            return Some(672);
        }
        672 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 673 } else { 674 });
        }
        673 => {
            l.v184 = 1_i64;
            return Some(674);
        }
        674 => {
            return Some(if (l.v177 == 1_i64) { 675 } else { 676 });
        }
        675 => {
            l.v185 = ((l.v177.wrapping_add(8_i64)) as u64);
            return Some(677);
        }
        676 => {
            l.v185 = (0_i64 as u64);
            return Some(677);
        }
        677 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 678 } else { 679 });
        }
        678 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(680);
        }
        679 => {
            l.v112 = (0_i64 as u64);
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part17(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v214 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v214 as i64)) { 681 } else { 683 });
        }
        681 => {
            return Some(666);
        }
        682 => {
            return Some(683);
        }
        683 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v114 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v214 as i64)) { 684 } else { 685 });
        }
        684 => {
            l.v216 = (0_i64 != 0_i64);
            l.v113 = (0_i64 as u64);
            return Some(686);
        }
        685 => {
            l.v215 = (3_i64.wrapping_mul((l.v214 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v214 as i64))).wrapping_add(8_i64)))) as u64);
            l.v216 = ((if ((l.v114 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v215)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(686);
        }
        686 => {
            l.v236 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v216 as i64) != 0_i64) { 687 } else { 688 });
        }
        687 => {
            l.v236 = (0_i64 as u64);
            return Some(688);
        }
        688 => {
            return Some(if ((l.v114 as i64) < (l.v112 as i64)) { 689 } else { 690 });
        }
        689 => {
            l.v236 = (0_i64 as u64);
            return Some(690);
        }
        690 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 691 } else { 692 });
        }
        691 => {
            l.v236 = (0_i64 as u64);
            return Some(692);
        }
        692 => {
            return Some(if ((l.v236 as i64) != 0_i64) { 693 } else { 745 });
        }
        693 => {
            l.v114 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v112 = (((l.v185 as i64).wrapping_add(((l.v184.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(1_i64)))) as u64);
            l.v113 = (((l.v184.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v112 as i64) >= (l.v185 as i64)) && ((l.v112 as i64) <= (l.v161 as i64))) { 694 } else { 744 });
        }
        694 => {
            l.v366 = (((l.v184.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(1_i64)) as u64);
            l.v375 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v370 = l.v184;
            l.v171 = ((l.v185 as i64).wrapping_add((l.v236 as i64)));
            return Some(695);
        }
        695 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = (((l.v378 as i64).wrapping_add(0_i64)), (l.v177.wrapping_add(96_i64)));
            let _ = sub_44de50(&[l.v369, l.v172, (l.v177.wrapping_add(160_i64))]);
            l.v237 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v177.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v178 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v178 == 0_i64) { 696 } else { 697 });
        }
        696 => {
            l.v178 = l.v237;
            return Some(697);
        }
        697 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 698 } else { 699 });
        }
        698 => {
            l.v178 = l.v237;
            return Some(699);
        }
        699 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 700 } else { 701 });
        }
        700 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(702);
        }
        701 => {
            l.v112 = (0_i64 as u64);
            return Some(702);
        }
        702 => {
            l.v238 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v238 as i64)) { 703 } else { 705 });
        }
        703 => {
            return Some(666);
        }
        704 => {
            return Some(705);
        }
        705 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v239 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            return Some(if ((l.v365 as i64) <= (l.v238 as i64)) { 706 } else { 707 });
        }
        706 => {
            l.v241 = (0_i64 != 0_i64);
            l.v113 = (0_i64 as u64);
            return Some(708);
        }
        707 => {
            l.v240 = (3_i64.wrapping_mul((l.v238 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v238 as i64))).wrapping_add(8_i64)))) as u64);
            l.v241 = ((if ((l.v239 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v240)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(708);
        }
        708 => {
            l.v242 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v241 as i64) != 0_i64) { 709 } else { 710 });
        }
        709 => {
            l.v242 = (0_i64 as u64);
            return Some(710);
        }
        710 => {
            return Some(if ((l.v239 as i64) < (l.v112 as i64)) { 711 } else { 712 });
        }
        711 => {
            l.v242 = (0_i64 as u64);
            return Some(712);
        }
        712 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 713 } else { 714 });
        }
        713 => {
            l.v242 = (0_i64 as u64);
            return Some(714);
        }
        714 => {
            l.v114 = (((l.v378 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v242 as i64) != 0_i64) { 715 } else { 742 });
        }
        715 => {
            l.v113 = ((l.v177.wrapping_add(152_i64)) as u64);
            l.v114 = ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)) as u64);
            l.v112 = (((((l.v378 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)).wrapping_mul(l.v178)) as u64);
            l.v243 = (((l.v112 as i64).wrapping_add(((l.v113 as i64).wrapping_add(l.v237)))) as u64);
            l.v223 = ((l.v243 as i64).wrapping_sub((l.v113 as i64)));
            return Some(if (((l.v243 as i64) >= (l.v113 as i64)) && ((l.v243 as i64) <= (l.v161 as i64))) { 716 } else { 741 });
        }
        716 => {
            l.v372 = (l.v177.wrapping_add(152_i64));
            let _ = ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v373 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v177.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            let _ = sub_44deb0(&[l.v369, l.v172, (l.v177.wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v179 = (((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v179 as i64) == 0_i64) { 717 } else { 718 });
        }
        717 => {
            l.v179 = (1_i64 as u64);
            return Some(718);
        }
        718 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 719 } else { 720 });
        }
        719 => {
            l.v179 = (1_i64 as u64);
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part18(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 721 } else { 722 });
        }
        721 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(723);
        }
        722 => {
            l.v112 = (0_i64 as u64);
            return Some(723);
        }
        723 => {
            l.v286 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v286 as i64)) { 724 } else { 726 });
        }
        724 => {
            return Some(666);
        }
        725 => {
            return Some(726);
        }
        726 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v114 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v113 = (((l.v114 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v286 as i64)) { 727 } else { 728 });
        }
        727 => {
            l.v289 = (0_i64 != 0_i64);
            l.v288 = 0_i64;
            return Some(729);
        }
        728 => {
            l.v287 = (3_i64.wrapping_mul((l.v286 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v288 = (l.v371.wrapping_add(((24_i64.wrapping_mul((l.v286 as i64))).wrapping_add(8_i64))));
            l.v289 = ((if ((l.v113 as i64) > (l.v371.wrapping_add(((8_i64.wrapping_mul(l.v287)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(729);
        }
        729 => {
            l.v161 = ((l.v288.wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v289 as i64) != 0_i64) { 730 } else { 731 });
        }
        730 => {
            l.v161 = (0_i64 as u64);
            return Some(731);
        }
        731 => {
            return Some(if ((l.v113 as i64) < (l.v112 as i64)) { 732 } else { 733 });
        }
        732 => {
            l.v161 = (0_i64 as u64);
            return Some(733);
        }
        733 => {
            return Some(if (l.v288 == 0_i64) { 734 } else { 735 });
        }
        734 => {
            l.v161 = (0_i64 as u64);
            return Some(735);
        }
        735 => {
            return Some(if ((l.v161 as i64) != 0_i64) { 736 } else { 740 });
        }
        736 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v113 = ((l.v177.wrapping_add(104_i64)) as u64);
            l.v112 = ((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(1_i64)) as u64);
            return Some(if ((((l.v113 as i64).wrapping_add((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(1_i64)))) >= (l.v113 as i64)) && (((l.v113 as i64).wrapping_add((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(1_i64)))) <= (l.v114 as i64))) { 737 } else { 739 });
        }
        737 => {
            l.v224 = ((l.v372.wrapping_add((l.v242 as i64))) as u64);
            l.v161 = ((l.v161 as i64).wrapping_add((l.v113 as i64)) as u64);
            l.v225 = 0_i64;
            return Some(967);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(741);
        }
        741 => {
            return Some(742);
        }
        742 => {
            return Some(1090);
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(745);
        }
        745 => {
            return Some(1096);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(if ((l.v177.wrapping_add(168_i64)) == 2_i64) { 748 } else { 782 });
        }
        748 => {
            let _ = sub_44dd80(&[l.v369, (l.nmemb as i64), l.v177]);
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | (((l.v369.wrapping_add(0_i64)) as u32) as i64))) as u64);
            return Some(if ((l.v369.wrapping_add(0_i64)) == 0_i64) { 749 } else { 751 });
        }
        749 => {
            return Some(1096);
        }
        750 => {
            return Some(751);
        }
        751 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v178 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v178 == 0_i64) { 752 } else { 753 });
        }
        752 => {
            l.v178 = 2_i64;
            return Some(753);
        }
        753 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 754 } else { 755 });
        }
        754 => {
            l.v178 = 2_i64;
            return Some(755);
        }
        755 => {
            return Some(if (l.v177 == 1_i64) { 756 } else { 757 });
        }
        756 => {
            l.v179 = ((l.v177.wrapping_add(8_i64)) as u64);
            return Some(758);
        }
        757 => {
            l.v179 = (0_i64 as u64);
            return Some(758);
        }
        758 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 759 } else { 760 });
        }
        759 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(761);
        }
        _ => None,
    }
}

// split-helper 20/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part19(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v112 = (0_i64 as u64);
            return Some(761);
        }
        761 => {
            l.v217 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v217 as i64)) { 762 } else { 764 });
        }
        762 => {
            return Some(666);
        }
        763 => {
            return Some(764);
        }
        764 => {
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v114 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v217 as i64)) { 765 } else { 766 });
        }
        765 => {
            l.v209 = 0_i64;
            l.v113 = (0_i64 as u64);
            return Some(767);
        }
        766 => {
            l.v209 = (3_i64.wrapping_mul((l.v217 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v217 as i64))).wrapping_add(8_i64)))) as u64);
            l.v209 = (((((l.v209 as i64) >> 8) << 8) | (((if ((l.v114 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v209)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(767);
        }
        767 => {
            l.v244 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            l.v222 = (0_i64 as u64);
            return Some(if ((l.v209 & 1_i64) != 0_i64) { 768 } else { 769 });
        }
        768 => {
            l.v244 = (0_i64 as u64);
            return Some(769);
        }
        769 => {
            return Some(if ((l.v114 as i64) < (l.v112 as i64)) { 770 } else { 771 });
        }
        770 => {
            l.v244 = (0_i64 as u64);
            return Some(771);
        }
        771 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 772 } else { 773 });
        }
        772 => {
            l.v244 = (0_i64 as u64);
            return Some(773);
        }
        773 => {
            return Some(if ((l.v244 as i64) == 0_i64) { 774 } else { 776 });
        }
        774 => {
            return Some(1090);
        }
        775 => {
            return Some(776);
        }
        776 => {
            l.v112 = (((l.v179 as i64).wrapping_add(((l.v178.wrapping_mul(((l.v177.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(2_i64)))) as u64);
            l.v223 = ((l.v178.wrapping_mul(((l.v177.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(2_i64));
            return Some(if (((l.v112 as i64) < (l.v179 as i64)) || ((l.v112 as i64) > (l.v161 as i64))) { 777 } else { 779 });
        }
        777 => {
            return Some(1090);
        }
        778 => {
            return Some(779);
        }
        779 => {
            l.v224 = (((l.v179 as i64).wrapping_add((l.v244 as i64))) as u64);
            l.v225 = 1_i64;
            return Some(780);
        }
        780 => {
            l.v235 = -1_i64;
            return Some(968);
        }
        781 => {
            return Some(782);
        }
        782 => {
            let _ = sub_44dd80(&[l.v369, (l.nmemb as i64), l.v177]);
            return Some(if ((l.v369.wrapping_add(0_i64)) == 0_i64) { 783 } else { 785 });
        }
        783 => {
            l.v375 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v171 = 0_i64;
            return Some(810);
        }
        784 => {
            return Some(785);
        }
        785 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v186 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v186 == 0_i64) { 786 } else { 787 });
        }
        786 => {
            l.v186 = 2_i64;
            return Some(787);
        }
        787 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 788 } else { 789 });
        }
        788 => {
            l.v186 = 2_i64;
            return Some(789);
        }
        789 => {
            return Some(if (l.v177 == 1_i64) { 790 } else { 791 });
        }
        790 => {
            l.v187 = ((l.v177.wrapping_add(8_i64)) as u64);
            return Some(792);
        }
        791 => {
            l.v187 = (0_i64 as u64);
            return Some(792);
        }
        792 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 793 } else { 794 });
        }
        793 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(795);
        }
        794 => {
            l.v112 = (0_i64 as u64);
            return Some(795);
        }
        795 => {
            l.v218 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v218 as i64)) { 796 } else { 798 });
        }
        796 => {
            return Some(666);
        }
        797 => {
            return Some(798);
        }
        798 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v114 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v218 as i64)) { 799 } else { 800 });
        }
        799 => {
            l.v220 = (0_i64 != 0_i64);
            l.v113 = (0_i64 as u64);
            return Some(801);
        }
        _ => None,
    }
}

// split-helper 21/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part20(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v219 = (3_i64.wrapping_mul((l.v218 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v218 as i64))).wrapping_add(8_i64)))) as u64);
            l.v220 = ((if ((l.v114 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v219)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(801);
        }
        801 => {
            l.v245 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v220 as i64) != 0_i64) { 802 } else { 803 });
        }
        802 => {
            l.v245 = (0_i64 as u64);
            return Some(803);
        }
        803 => {
            return Some(if ((l.v114 as i64) < (l.v112 as i64)) { 804 } else { 805 });
        }
        804 => {
            l.v245 = (0_i64 as u64);
            return Some(805);
        }
        805 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 806 } else { 807 });
        }
        806 => {
            l.v245 = (0_i64 as u64);
            return Some(807);
        }
        807 => {
            return Some(if ((l.v245 as i64) != 0_i64) { 808 } else { 860 });
        }
        808 => {
            l.v114 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v112 = (((l.v187 as i64).wrapping_add(((l.v186.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(2_i64)))) as u64);
            l.v113 = (((l.v186.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(2_i64)) as u64);
            return Some(if (((l.v112 as i64) >= (l.v187 as i64)) && ((l.v112 as i64) <= (l.v161 as i64))) { 809 } else { 859 });
        }
        809 => {
            l.v366 = (((l.v186.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(2_i64)) as u64);
            l.v375 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v370 = l.v186;
            l.v171 = ((l.v187 as i64).wrapping_add((l.v245 as i64)));
            return Some(810);
        }
        810 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = (((l.v378 as i64).wrapping_add(0_i64)), (l.v177.wrapping_add(96_i64)));
            let _ = sub_44de50(&[l.v369, l.v172, (l.v177.wrapping_add(160_i64))]);
            l.v246 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v177.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v178 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v178 == 0_i64) { 811 } else { 812 });
        }
        811 => {
            l.v178 = l.v246;
            return Some(812);
        }
        812 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 813 } else { 814 });
        }
        813 => {
            l.v178 = l.v246;
            return Some(814);
        }
        814 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 815 } else { 816 });
        }
        815 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(817);
        }
        816 => {
            l.v112 = (0_i64 as u64);
            return Some(817);
        }
        817 => {
            l.v247 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v247 as i64)) { 818 } else { 820 });
        }
        818 => {
            return Some(666);
        }
        819 => {
            return Some(820);
        }
        820 => {
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v248 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v247 as i64)) { 821 } else { 822 });
        }
        821 => {
            l.v250 = (0_i64 != 0_i64);
            l.v113 = (0_i64 as u64);
            return Some(823);
        }
        822 => {
            l.v249 = (3_i64.wrapping_mul((l.v247 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v247 as i64))).wrapping_add(8_i64)))) as u64);
            l.v250 = ((if ((l.v248 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v249)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(823);
        }
        823 => {
            l.v251 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v250 as i64) != 0_i64) { 824 } else { 825 });
        }
        824 => {
            l.v251 = (0_i64 as u64);
            return Some(825);
        }
        825 => {
            return Some(if ((l.v248 as i64) < (l.v112 as i64)) { 826 } else { 827 });
        }
        826 => {
            l.v251 = (0_i64 as u64);
            return Some(827);
        }
        827 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 828 } else { 829 });
        }
        828 => {
            l.v251 = (0_i64 as u64);
            return Some(829);
        }
        829 => {
            l.v114 = (((l.v378 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v251 as i64) != 0_i64) { 830 } else { 857 });
        }
        830 => {
            l.v113 = ((l.v177.wrapping_add(152_i64)) as u64);
            l.v114 = ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)) as u64);
            l.v112 = (((((l.v378 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)).wrapping_mul(l.v178)) as u64);
            l.v252 = (((l.v112 as i64).wrapping_add(((l.v113 as i64).wrapping_add(l.v246)))) as u64);
            l.v223 = ((l.v252 as i64).wrapping_sub((l.v113 as i64)));
            return Some(if (((l.v252 as i64) >= (l.v113 as i64)) && ((l.v252 as i64) <= (l.v161 as i64))) { 831 } else { 856 });
        }
        831 => {
            l.v372 = (l.v177.wrapping_add(152_i64));
            let _ = ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v373 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v177.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            let _ = sub_44deb0(&[l.v369, l.v172, (l.v177.wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v179 = (((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v179 as i64) == 0_i64) { 832 } else { 833 });
        }
        832 => {
            l.v179 = (2_i64 as u64);
            return Some(833);
        }
        833 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 834 } else { 835 });
        }
        834 => {
            l.v179 = (2_i64 as u64);
            return Some(835);
        }
        835 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 836 } else { 837 });
        }
        836 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(838);
        }
        837 => {
            l.v112 = (0_i64 as u64);
            return Some(838);
        }
        838 => {
            l.v290 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v290 as i64)) { 839 } else { 841 });
        }
        839 => {
            return Some(666);
        }
        _ => None,
    }
}

// split-helper 22/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part21(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v114 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v113 = (((l.v114 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v290 as i64)) { 842 } else { 843 });
        }
        842 => {
            l.v293 = (0_i64 != 0_i64);
            l.v292 = 0_i64;
            return Some(844);
        }
        843 => {
            l.v291 = (3_i64.wrapping_mul((l.v290 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v292 = (l.v371.wrapping_add(((24_i64.wrapping_mul((l.v290 as i64))).wrapping_add(8_i64))));
            l.v293 = ((if ((l.v113 as i64) > (l.v371.wrapping_add(((8_i64.wrapping_mul(l.v291)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(844);
        }
        844 => {
            l.v161 = ((l.v292.wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v293 as i64) != 0_i64) { 845 } else { 846 });
        }
        845 => {
            l.v161 = (0_i64 as u64);
            return Some(846);
        }
        846 => {
            return Some(if ((l.v113 as i64) < (l.v112 as i64)) { 847 } else { 848 });
        }
        847 => {
            l.v161 = (0_i64 as u64);
            return Some(848);
        }
        848 => {
            return Some(if (l.v292 == 0_i64) { 849 } else { 850 });
        }
        849 => {
            l.v161 = (0_i64 as u64);
            return Some(850);
        }
        850 => {
            return Some(if ((l.v161 as i64) != 0_i64) { 851 } else { 855 });
        }
        851 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v113 = ((l.v177.wrapping_add(104_i64)) as u64);
            l.v112 = ((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(2_i64)) as u64);
            return Some(if ((((l.v113 as i64).wrapping_add((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(2_i64)))) >= (l.v113 as i64)) && (((l.v113 as i64).wrapping_add((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(2_i64)))) <= (l.v114 as i64))) { 852 } else { 854 });
        }
        852 => {
            l.v224 = ((l.v372.wrapping_add((l.v251 as i64))) as u64);
            l.v161 = ((l.v161 as i64).wrapping_add((l.v113 as i64)) as u64);
            l.v225 = 1_i64;
            return Some(967);
        }
        853 => {
            return Some(854);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(856);
        }
        856 => {
            return Some(857);
        }
        857 => {
            return Some(1090);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(860);
        }
        860 => {
            return Some(1096);
        }
        861 => {
            return Some(862);
        }
        862 => {
            return Some(if ((l.v177.wrapping_add(168_i64)) == 2_i64) { 863 } else { 896 });
        }
        863 => {
            let _ = sub_44dd80(&[l.v369, (l.nmemb as i64), l.v177]);
            l.v161 = ((((((l.v161 as i64) >> 32) << 32) | (((l.v369.wrapping_add(0_i64)) as u32) as i64))) as u64);
            return Some(if ((l.v369.wrapping_add(0_i64)) == 0_i64) { 864 } else { 866 });
        }
        864 => {
            return Some(1096);
        }
        865 => {
            return Some(866);
        }
        866 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v178 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v178 == 0_i64) { 867 } else { 868 });
        }
        867 => {
            l.v178 = 4_i64;
            return Some(868);
        }
        868 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 869 } else { 870 });
        }
        869 => {
            l.v178 = 4_i64;
            return Some(870);
        }
        870 => {
            return Some(if (l.v177 == 1_i64) { 871 } else { 872 });
        }
        871 => {
            l.v179 = ((l.v177.wrapping_add(8_i64)) as u64);
            return Some(873);
        }
        872 => {
            l.v179 = (0_i64 as u64);
            return Some(873);
        }
        873 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 874 } else { 875 });
        }
        874 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(876);
        }
        875 => {
            l.v112 = (0_i64 as u64);
            return Some(876);
        }
        876 => {
            l.v208 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v208 as i64)) { 877 } else { 879 });
        }
        877 => {
            return Some(666);
        }
        878 => {
            return Some(879);
        }
        879 => {
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v114 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v208 as i64)) { 880 } else { 881 });
        }
        _ => None,
    }
}

// split-helper 23/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part22(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.v209 = 0_i64;
            l.v113 = (0_i64 as u64);
            return Some(882);
        }
        881 => {
            l.v209 = (3_i64.wrapping_mul((l.v208 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v208 as i64))).wrapping_add(8_i64)))) as u64);
            l.v209 = (((((l.v209 as i64) >> 8) << 8) | (((if ((l.v114 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v209)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(882);
        }
        882 => {
            l.v221 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            l.v222 = (0_i64 as u64);
            return Some(if ((l.v209 & 1_i64) != 0_i64) { 883 } else { 884 });
        }
        883 => {
            l.v221 = (0_i64 as u64);
            return Some(884);
        }
        884 => {
            return Some(if ((l.v114 as i64) < (l.v112 as i64)) { 885 } else { 886 });
        }
        885 => {
            l.v221 = (0_i64 as u64);
            return Some(886);
        }
        886 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 887 } else { 888 });
        }
        887 => {
            l.v221 = (0_i64 as u64);
            return Some(888);
        }
        888 => {
            return Some(if ((l.v221 as i64) == 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(1090);
        }
        890 => {
            return Some(891);
        }
        891 => {
            l.v112 = (((l.v179 as i64).wrapping_add(((l.v178.wrapping_mul(((l.v177.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(4_i64)))) as u64);
            l.v223 = ((l.v178.wrapping_mul(((l.v177.wrapping_add(240_i64)).wrapping_sub(1_i64)))).wrapping_add(4_i64));
            return Some(if (((l.v112 as i64) < (l.v179 as i64)) || ((l.v112 as i64) > (l.v161 as i64))) { 892 } else { 894 });
        }
        892 => {
            return Some(1090);
        }
        893 => {
            return Some(894);
        }
        894 => {
            l.v224 = (((l.v179 as i64).wrapping_add((l.v221 as i64))) as u64);
            l.v225 = 2_i64;
            return Some(780);
        }
        895 => {
            return Some(896);
        }
        896 => {
            let _ = sub_44dd80(&[l.v369, (l.nmemb as i64), l.v177]);
            return Some(if ((l.v369.wrapping_add(0_i64)) == 0_i64) { 897 } else { 899 });
        }
        897 => {
            l.v375 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v171 = 0_i64;
            return Some(924);
        }
        898 => {
            return Some(899);
        }
        899 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v182 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v182 == 0_i64) { 900 } else { 901 });
        }
        900 => {
            l.v182 = 4_i64;
            return Some(901);
        }
        901 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 902 } else { 903 });
        }
        902 => {
            l.v182 = 4_i64;
            return Some(903);
        }
        903 => {
            return Some(if (l.v177 == 1_i64) { 904 } else { 905 });
        }
        904 => {
            l.v183 = ((l.v177.wrapping_add(8_i64)) as u64);
            return Some(906);
        }
        905 => {
            l.v183 = (0_i64 as u64);
            return Some(906);
        }
        906 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 907 } else { 908 });
        }
        907 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(909);
        }
        908 => {
            l.v112 = (0_i64 as u64);
            return Some(909);
        }
        909 => {
            l.v210 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v210 as i64)) { 910 } else { 912 });
        }
        910 => {
            return Some(666);
        }
        911 => {
            return Some(912);
        }
        912 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v114 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v210 as i64)) { 913 } else { 914 });
        }
        913 => {
            l.v212 = (0_i64 != 0_i64);
            l.v113 = (0_i64 as u64);
            return Some(915);
        }
        914 => {
            l.v211 = (3_i64.wrapping_mul((l.v210 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v210 as i64))).wrapping_add(8_i64)))) as u64);
            l.v212 = ((if ((l.v114 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v211)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(915);
        }
        915 => {
            l.v226 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v212 as i64) != 0_i64) { 916 } else { 917 });
        }
        916 => {
            l.v226 = (0_i64 as u64);
            return Some(917);
        }
        917 => {
            return Some(if ((l.v114 as i64) < (l.v112 as i64)) { 918 } else { 919 });
        }
        918 => {
            l.v226 = (0_i64 as u64);
            return Some(919);
        }
        919 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 920 } else { 921 });
        }
        _ => None,
    }
}

// split-helper 24/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part23(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_44ddf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44de50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44deb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v226 = (0_i64 as u64);
            return Some(921);
        }
        921 => {
            return Some(if ((l.v226 as i64) != 0_i64) { 922 } else { 1093 });
        }
        922 => {
            l.v114 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v112 = (((l.v183 as i64).wrapping_add(((l.v182.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(4_i64)))) as u64);
            l.v113 = (((l.v182.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(4_i64)) as u64);
            return Some(if (((l.v112 as i64) >= (l.v183 as i64)) && ((l.v112 as i64) <= (l.v161 as i64))) { 923 } else { 1092 });
        }
        923 => {
            l.v366 = (((l.v182.wrapping_mul(((l.v114 as i64).wrapping_sub(1_i64)))).wrapping_add(4_i64)) as u64);
            l.v375 = ((l.v177.wrapping_add(240_i64)) as u64);
            l.v370 = l.v182;
            l.v171 = ((l.v183 as i64).wrapping_add((l.v226 as i64)));
            return Some(924);
        }
        924 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = (((l.v378 as i64).wrapping_add(0_i64)), (l.v177.wrapping_add(96_i64)));
            let _ = sub_44de50(&[l.v369, l.v172, (l.v177.wrapping_add(160_i64))]);
            l.v227 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v177.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v178 = ((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64));
            return Some(if (l.v178 == 0_i64) { 925 } else { 926 });
        }
        925 => {
            l.v178 = l.v227;
            return Some(926);
        }
        926 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 927 } else { 928 });
        }
        927 => {
            l.v178 = l.v227;
            return Some(928);
        }
        928 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 929 } else { 930 });
        }
        929 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(931);
        }
        930 => {
            l.v112 = (0_i64 as u64);
            return Some(931);
        }
        931 => {
            l.v228 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v228 as i64)) { 932 } else { 934 });
        }
        932 => {
            return Some(666);
        }
        933 => {
            return Some(934);
        }
        934 => {
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v161 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v229 = (((l.v161 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v228 as i64)) { 935 } else { 936 });
        }
        935 => {
            l.v231 = (0_i64 != 0_i64);
            l.v113 = (0_i64 as u64);
            return Some(937);
        }
        936 => {
            l.v230 = (3_i64.wrapping_mul((l.v228 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v113 = ((l.v170.wrapping_add(((24_i64.wrapping_mul((l.v228 as i64))).wrapping_add(8_i64)))) as u64);
            l.v231 = ((if ((l.v229 as i64) > (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v230)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(937);
        }
        937 => {
            l.v232 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v231 as i64) != 0_i64) { 938 } else { 939 });
        }
        938 => {
            l.v232 = (0_i64 as u64);
            return Some(939);
        }
        939 => {
            return Some(if ((l.v229 as i64) < (l.v112 as i64)) { 940 } else { 941 });
        }
        940 => {
            l.v232 = (0_i64 as u64);
            return Some(941);
        }
        941 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 942 } else { 943 });
        }
        942 => {
            l.v232 = (0_i64 as u64);
            return Some(943);
        }
        943 => {
            l.v114 = (((l.v378 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v232 as i64) != 0_i64) { 944 } else { 1089 });
        }
        944 => {
            l.v113 = ((l.v177.wrapping_add(152_i64)) as u64);
            l.v114 = ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)) as u64);
            l.v112 = (((((l.v378 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)).wrapping_mul(l.v178)) as u64);
            l.v233 = (((l.v112 as i64).wrapping_add(((l.v113 as i64).wrapping_add(l.v227)))) as u64);
            l.v223 = ((l.v233 as i64).wrapping_sub((l.v113 as i64)));
            return Some(if (((l.v233 as i64) >= (l.v113 as i64)) && ((l.v233 as i64) <= (l.v161 as i64))) { 945 } else { 1088 });
        }
        945 => {
            l.v372 = (l.v177.wrapping_add(152_i64));
            let _ = ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v373 = (0_i64.wrapping_add((sub_44ddf0(&[(l.v177.wrapping_add(164_i64))]).wrapping_sub(5121_i64))));
            let _ = sub_44deb0(&[l.v369, l.v172, (l.v177.wrapping_add(128_i64))]);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v179 = (((l.v369.wrapping_add(1_i64)).wrapping_add(24_i64)) as u64);
            return Some(if ((l.v179 as i64) == 0_i64) { 946 } else { 947 });
        }
        946 => {
            l.v179 = (4_i64 as u64);
            return Some(947);
        }
        947 => {
            return Some(if (((l.v369.wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64) { 948 } else { 949 });
        }
        948 => {
            l.v179 = (4_i64 as u64);
            return Some(949);
        }
        949 => {
            return Some(if ((l.v369.wrapping_add(1_i64)) == 1_i64) { 950 } else { 951 });
        }
        950 => {
            l.v112 = (((l.v369.wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            return Some(952);
        }
        951 => {
            l.v112 = (0_i64 as u64);
            return Some(952);
        }
        952 => {
            l.v282 = (((l.v369.wrapping_add(1_i64)).wrapping_add(112_i64)) as u64);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_add(216_i64)) <= (l.v282 as i64)) { 953 } else { 955 });
        }
        953 => {
            return Some(666);
        }
        954 => {
            return Some(955);
        }
        955 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v114 = (((l.v369.wrapping_add(1_i64)).wrapping_add(88_i64)) as u64);
            l.v113 = (((l.v114 as i64).wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v365 as i64) <= (l.v282 as i64)) { 956 } else { 957 });
        }
        956 => {
            l.v285 = (0_i64 != 0_i64);
            l.v284 = 0_i64;
            return Some(958);
        }
        957 => {
            l.v283 = (3_i64.wrapping_mul((l.v282 as i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v284 = (l.v371.wrapping_add(((24_i64.wrapping_mul((l.v282 as i64))).wrapping_add(8_i64))));
            l.v285 = ((if ((l.v113 as i64) > (l.v371.wrapping_add(((8_i64.wrapping_mul(l.v283)).wrapping_add(16_i64))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(958);
        }
        958 => {
            l.v161 = ((l.v284.wrapping_add((l.v112 as i64))) as u64);
            return Some(if ((l.v285 as i64) != 0_i64) { 959 } else { 960 });
        }
        959 => {
            l.v161 = (0_i64 as u64);
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part24(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_983360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(if ((l.v113 as i64) < (l.v112 as i64)) { 961 } else { 962 });
        }
        961 => {
            l.v161 = (0_i64 as u64);
            return Some(962);
        }
        962 => {
            return Some(if (l.v284 == 0_i64) { 963 } else { 964 });
        }
        963 => {
            l.v161 = (0_i64 as u64);
            return Some(964);
        }
        964 => {
            return Some(if ((l.v161 as i64) != 0_i64) { 965 } else { 1087 });
        }
        965 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v113 = ((l.v177.wrapping_add(104_i64)) as u64);
            l.v112 = ((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(4_i64)) as u64);
            return Some(if ((((l.v113 as i64).wrapping_add((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(4_i64)))) >= (l.v113 as i64)) && (((l.v113 as i64).wrapping_add((((l.v179 as i64).wrapping_mul(((l.v378 as i64).wrapping_add(0_i64)))).wrapping_add(4_i64)))) <= (l.v114 as i64))) { 966 } else { 1086 });
        }
        966 => {
            l.v224 = ((l.v372.wrapping_add((l.v232 as i64))) as u64);
            l.v161 = ((l.v161 as i64).wrapping_add((l.v113 as i64)) as u64);
            l.v225 = 2_i64;
            return Some(967);
        }
        967 => {
            l.v113 = (l.v370 as u64);
            l.v209 = (l.v375 as i64);
            l.v222 = ((l.v366 as i64) as u64);
            l.v235 = l.v373;
            return Some(968);
        }
        968 => {
            let _ = (l.v379, l.v225);
            let _ = ((l.v379.wrapping_add(8_i64)), l.v235);
            let _ = ((l.v379.wrapping_add(16_i64)), (l.v224 as i64));
            let _ = (((l.v380 as i64).wrapping_add(0_i64)), l.v223);
            let _ = (((l.v380 as i64).wrapping_add(1_i64)), l.v178);
            let _ = (((l.v381 as i64).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.v381 as i64).wrapping_add(1_i64)), (l.v161 as i64));
            let _ = (l.v382, (l.v112 as i64));
            let _ = ((l.v382.wrapping_add(8_i64)), (l.v179 as i64));
            let _ = ((l.v382.wrapping_add(16_i64)), l.v171);
            let _ = ((l.v382.wrapping_add(24_i64)), (l.v222 as i64));
            let _ = ((l.v382.wrapping_add(32_i64)), (l.v113 as i64));
            let _ = ((l.v382.wrapping_add(40_i64)), l.v209);
            let _ = ((l.v382.wrapping_add(48_i64)), 0_i64);
            return Some(if (sub_983360(&[l.v379]) != 1_i64) { 969 } else { 987 });
        }
        969 => {
            l.v255 = 0_i64;
            l.v366 = (0_i64 as u64);
            l.v253 = 0_i64;
            l.v169 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(970);
        }
        970 => {
            l.v260 = ((l.v169 as i64).wrapping_add(112_i64));
            l.v294 = ((((((l.v294 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as i32);
            l.v372 = (((((l.v372 as i64) >> 32) << 32) | (((l.v294 as i64) as u32) as i64)));
            l.v261 = l.v255;
            l.v373 = l.v253;
            return Some(match l.v260 {
                0_i64 => 972, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 974, /* serde enum PrefabGen::Geo */
                2_i64 => 976, /* serde enum PrefabGen::LoadObj */
                3_i64 => 977, /* serde enum PrefabGen::Sprite */
                4_i64 => 978, /* serde enum PrefabGen::Unknown */
                5_i64 => 980, /* unrecovered variant at 0x976a30 */
                6_i64 => 982, /* unrecovered variant at 0x976a30 */
                7_i64 => 984, /* unrecovered variant at 0x976a30 */
                _ => 986, /* unrecovered default arm at 0x976a30 */
            });
        }
        971 => {
            return Some(972);
        }
        972 => {
            return Some(332);
        }
        973 => {
            return Some(974);
        }
        974 => {
            return Some(1192);
        }
        975 => {
            return Some(976);
        }
        976 => {
            return Some(977);
        }
        977 => {
            return Some(978);
        }
        978 => {
            return Some(1123);
        }
        979 => {
            return Some(980);
        }
        980 => {
            return Some(1126);
        }
        981 => {
            return Some(982);
        }
        982 => {
            return Some(1130);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(1162);
        }
        985 => {
            return Some(986);
        }
        986 => {
            return Some(987);
        }
        987 => {
            l.v295 = ((l.v112 as i64) as i32);
            return Some(if (l.v379 == 2_i64) { 988 } else { 998 });
        }
        988 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) == -1_i64) { 989 } else { 997 });
        }
        989 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) != 0_i64) { 990 } else { 995 });
        }
        990 => {
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 991 } else { 992 });
        }
        991 => {
            l.v296 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(993);
        }
        992 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v296 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            return Some(993);
        }
        993 => {
            l.v297 = ((if ((l.v112 as i64) < 4_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1005);
        }
        994 => {
            return Some(995);
        }
        995 => {
            return Some(1018);
        }
        996 => {
            return Some(997);
        }
        997 => {
            return Some(1021);
        }
        998 => {
            return Some(if (l.v379 == 1_i64) { 999 } else { 1010 });
        }
        999 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) == -1_i64) { 1000 } else { 1009 });
        }
        _ => None,
    }
}

// split-helper 26/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part25(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_983360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) != 0_i64) { 1001 } else { 1007 });
        }
        1001 => {
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1002 } else { 1003 });
        }
        1002 => {
            l.v296 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v297 = ((if (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1004);
        }
        1003 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v296 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v297 = ((if ((l.v112 as i64) < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1004);
        }
        1004 => {
            return Some(1005);
        }
        1005 => {
            l.v298 = (((l.v296 as i64).wrapping_sub(((l.v297 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(1024);
        }
        1006 => {
            return Some(1007);
        }
        1007 => {
            return Some(1018);
        }
        1008 => {
            return Some(1009);
        }
        1009 => {
            return Some(1020);
        }
        1010 => {
            return Some(if ((l.v379.wrapping_add(8_i64)) == -1_i64) { 1011 } else { 1019 });
        }
        1011 => {
            return Some(if (((l.v380 as i64).wrapping_add(1_i64)) != 0_i64) { 1012 } else { 1017 });
        }
        1012 => {
            return Some(if (((((l.v380 as i64).wrapping_add(1_i64)) | ((l.v380 as i64).wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1013 } else { 1014 });
        }
        1013 => {
            l.v296 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(1_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(1015);
        }
        1014 => {
            l.v112 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            l.v296 = (({ let _d = ((l.v380 as i64).wrapping_add(2_i64)); if _d == 0 { 0_i64 } else { ((l.v380 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }) as u64);
            return Some(1015);
        }
        1015 => {
            l.v297 = ((if ((l.v112 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1005);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            let _ = sub_172870(&[0_i64]);
            return Some(1019);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            l.v112 = ((l.v382.wrapping_add(48_i64)) as u64);
            l.v298 = (0_i64 as u64);
            return Some(if ((l.v382.wrapping_add(40_i64)) >= (l.v382.wrapping_add(48_i64))) { 1022 } else { 1023 });
        }
        1022 => {
            l.v298 = (((l.v382.wrapping_add(40_i64)).wrapping_sub((l.v382.wrapping_add(48_i64)))) as u64);
            return Some(1023);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            l.v299 = (((l.v298 as i64).wrapping_add(1_i64)) as u64);
            l.v300 = (-1_i64 as u64);
            return Some(if ((l.v299 as i64) != 0_i64) { 1025 } else { 1026 });
        }
        1025 => {
            l.v300 = ((l.v299 as i64) as u64);
            return Some(1026);
        }
        1026 => {
            l.v301 = 4_i64;
            return Some(if ((l.v300 as i64) >= 5_i64) { 1027 } else { 1028 });
        }
        1027 => {
            l.v301 = (l.v300 as i64);
            return Some(1028);
        }
        1028 => {
            l.v26 = (4_i64.wrapping_mul(l.v301));
            return Some(if (((4_i64.wrapping_mul(l.v301)) <= 9223372036854775804_i64) && (((l.v300 as i64).wrapping_shr((62_i64 as u32))) == 0_i64)) { 1029 } else { 1084 });
        }
        1029 => {
            l.v302 = sub_308640(&[(4_i64.wrapping_mul(l.v301)), 4_i64]);
            return Some(if (l.v302 != 0_i64) { 1030 } else { 1081 });
        }
        1030 => {
            l.v303 = l.v302;
            let _ = (l.v302, (l.v295 as i64));
            let _ = (l.v387, l.v301);
            let _ = ((l.v387.wrapping_add(8_i64)), l.v302);
            let _ = ((l.v387.wrapping_add(16_i64)), 1_i64);
            let _ = ((l.v369.wrapping_add(12_i64)), (l.v382.wrapping_add(40_i64)));
            let _ = ((l.v369.wrapping_add(10_i64)), (l.v382.wrapping_add(24_i64)));
            let _ = ((l.v369.wrapping_add(8_i64)), (l.v382.wrapping_add(8_i64)));
            l.v304 = (_mm_loadu_si128(&[l.v379]) as i128);
            l.v305 = (_mm_loadu_si128(&[(l.v379.wrapping_add(16_i64))]) as i128);
            l.v306 = (_mm_loadu_si128(&[((l.v380 as i64).wrapping_add(1_i64))]) as i128);
            let _ = ((l.v369.wrapping_add(6_i64)), _mm_loadu_si128(&[((l.v381 as i64).wrapping_add(1_i64))]));
            let _ = ((l.v369.wrapping_add(4_i64)), (l.v306 as i64));
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v305 as i64));
            let _ = (l.v369, (l.v304 as i64));
            l.v307 = 1_i64;
            l.v169 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(1031);
        }
        1031 => {
            return Some(if true { 1032 } else { 1040 });
        }
        1032 => {
            return Some(if (sub_983360(&[l.v369]) != 1_i64) { 1033 } else { 1035 });
        }
        1033 => {
            l.v366 = (l.v307 as u64);
            l.v255 = (l.v387.wrapping_add(8_i64));
            l.v253 = l.v387;
            return Some(970);
        }
        1034 => {
            return Some(1035);
        }
        1035 => {
            return Some(if (l.v307 == l.v387) { 1036 } else { 1038 });
        }
        1036 => {
            return Some(1040);
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            let _ = ((l.v303.wrapping_add(0_i64)), (l.v112 as i64));
            let _ = ((l.v387.wrapping_add(16_i64)), l.v307);
            return Some(1031);
        }
        _ => None,
    }
}

// split-helper 27/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part26(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v308 = ((l.v112 as i64) as i32);
            return Some(if ((l.v369.wrapping_add(0_i64)) == 2_i64) { 1041 } else { 1051 });
        }
        1041 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) == -1_i64) { 1042 } else { 1050 });
        }
        1042 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 1043 } else { 1045 });
        }
        1043 => {
            return Some(1018);
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1046 } else { 1047 });
        }
        1046 => {
            l.v309 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v311 = (({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } }) as u64);
            return Some(1048);
        }
        1047 => {
            l.v311 = (({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } }) as u64);
            l.v309 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            return Some(1048);
        }
        1048 => {
            l.v310 = ((if ((l.v311 as i64) < 4_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1060);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            return Some(1077);
        }
        1051 => {
            return Some(if ((l.v369.wrapping_add(0_i64)) == 1_i64) { 1052 } else { 1066 });
        }
        1052 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) == -1_i64) { 1053 } else { 1065 });
        }
        1053 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 1054 } else { 1056 });
        }
        1054 => {
            return Some(1018);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1057 } else { 1058 });
        }
        1057 => {
            l.v309 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v310 = ((if (({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } }) < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1059);
        }
        1058 => {
            l.v309 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            l.v310 = ((if (({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } }) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1059);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            l.v313 = (l.v309.wrapping_sub(((l.v310 as i64).wrapping_sub(1_i64))));
            return Some(1061);
        }
        1061 => {
            l.v314 = -1_i64;
            l.v315 = (l.v313.wrapping_add(1_i64));
            return Some(if (l.v315 != 0_i64) { 1062 } else { 1063 });
        }
        1062 => {
            l.v314 = l.v315;
            return Some(1063);
        }
        1063 => {
            let _ = sub_1925a0(&[l.v387, l.v307, l.v314, 4_i64, 4_i64]);
            l.v303 = (l.v387.wrapping_add(8_i64));
            l.v112 = ((((((l.v112 as i64) >> 32) << 32) | (((l.v308 as i64) as u32) as i64))) as u64);
            return Some(1039);
        }
        1064 => {
            return Some(1065);
        }
        1065 => {
            return Some(1076);
        }
        1066 => {
            return Some(if ((((l.v369.wrapping_add(1_i64)) as u32) as i64) == -1_i64) { 1067 } else { 1075 });
        }
        1067 => {
            return Some(if ((l.v369.wrapping_add(4_i64)) == 0_i64) { 1068 } else { 1070 });
        }
        1068 => {
            return Some(1018);
        }
        1069 => {
            return Some(1070);
        }
        1070 => {
            return Some(if ((((l.v369.wrapping_add(4_i64)) | (l.v369.wrapping_add(3_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 1071 } else { 1072 });
        }
        1071 => {
            l.v309 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_div(_d) } });
            l.v312 = ({ let _d = (l.v369.wrapping_add(4_i64)); if _d == 0 { 0_i64 } else { (l.v369.wrapping_add(3_i64)).wrapping_rem(_d) } });
            return Some(1073);
        }
        1072 => {
            l.v312 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_rem(_d) } });
            l.v309 = ({ let _d = (((l.v369.wrapping_add(4_i64)) as u32) as i64); if _d == 0 { 0_i64 } else { (((l.v369.wrapping_add(3_i64)) as u32) as i64).wrapping_div(_d) } });
            return Some(1073);
        }
        1073 => {
            l.v310 = ((if (l.v312 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1060);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            return Some(1077);
        }
        1077 => {
            l.v313 = 0_i64;
            return Some(if ((l.v369.wrapping_add(12_i64)) >= (((l.v369.wrapping_add(13_i64)) as u32) as i64)) { 1078 } else { 1079 });
        }
        1078 => {
            l.v313 = ((l.v369.wrapping_add(12_i64)).wrapping_sub((((l.v369.wrapping_add(13_i64)) as u32) as i64)));
            return Some(1079);
        }
        1079 => {
            return Some(1061);
        }
        _ => None,
    }
}

// split-helper 28/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part27(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_97abf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(1081);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            l.v364 = (sub_16c973(&[4_i64, l.v26]) as f64);
            let _ = sub_97abf0(&[(l.v364 as i64)]);
            return None;
        }
        1083 => {
            return Some(1084);
        }
        1084 => {
            return Some(1085);
        }
        1085 => {
            let _ = sub_16c9a0(&[(l.v113 as i64), (l.v114 as i64), (l.v112 as i64)]);
            return Some(1086);
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            return Some(1088);
        }
        1088 => {
            return Some(1089);
        }
        1089 => {
            return Some(1090);
        }
        1090 => {
            l.v169 = (((l.v367 as i64).wrapping_add(0_i64)) as u64);
            return Some(1096);
        }
        1091 => {
            return Some(1092);
        }
        1092 => {
            return Some(1093);
        }
        1093 => {
            return Some(1096);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(1096);
        }
        1096 => {
            return Some(1097);
        }
        1097 => {
            l.v253 = (l.v385 as i64);
            return Some(if ((l.v385 as i64) != 0_i64) { 1098 } else { 1112 });
        }
        1098 => {
            l.v159 = ((4_i64.wrapping_mul((l.v385 as i64))) as u64);
            l.v254 = malloc(&[(l.v159 as i64)]);
            return Some(if (l.v254 == 0_i64) { 1099 } else { 1101 });
        }
        1099 => {
            return Some(1253);
        }
        1100 => {
            return Some(1101);
        }
        1101 => {
            l.v255 = l.v254;
            return Some(if (l.v253 >= 8_i64) { 1102 } else { 1108 });
        }
        1102 => {
            l.v256 = ((l.v385 as i64) & 4294967288_i64);
            l.v257 = (_mm_load_si128(&[0_i64]) as i128);
            l.v161 = (0_i64 as u64);
            l.v258 = (_mm_load_si128(&[0_i64]) as i128);
            l.v259 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(1103);
        }
        1103 => {
            let _ = ((l.v255.wrapping_add((4_i64.wrapping_mul((l.v161 as i64))))), (l.v257 as i64));
            let _ = ((l.v255.wrapping_add(((4_i64.wrapping_mul((l.v161 as i64))).wrapping_add(16_i64)))), _mm_add_epi32(&[(l.v257 as i64), (l.v258 as i64)]));
            l.v161 = ((l.v161 as i64).wrapping_add(8_i64) as u64);
            l.v257 = (_mm_add_epi32(&[(l.v257 as i64), (l.v259 as i64)]) as i128);
            return Some(if (l.v256 != (l.v161 as i64)) { 1103 } else { 1104 });
        }
        1104 => {
            return Some(if (l.v253 == l.v256) { 1105 } else { 1107 });
        }
        1105 => {
            return Some(1114);
        }
        1106 => {
            return Some(1107);
        }
        1107 => {
            return Some(1109);
        }
        1108 => {
            l.v256 = 0_i64;
            return Some(1109);
        }
        1109 => {
            return Some(1110);
        }
        1110 => {
            let _ = ((l.v255.wrapping_add((4_i64.wrapping_mul(l.v256)))), l.v256);
            l.v256 = (l.v256 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v253 != l.v256) { 1110 } else { 1111 });
        }
        1111 => {
            return Some(1113);
        }
        1112 => {
            l.v255 = 0_i64;
            l.v253 = 0_i64;
            return Some(1113);
        }
        1113 => {
            return Some(1114);
        }
        1114 => {
            l.v260 = ((l.v169 as i64).wrapping_add(112_i64));
            l.v161 = ((((((l.v161 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as u64);
            l.v372 = (((((l.v372 as i64) >> 32) << 32) | (((l.v161 as i64) as u32) as i64)));
            l.v366 = (l.v253 as u64);
            l.v261 = l.v255;
            l.v373 = l.v253;
            return Some(match l.v260 {
                0_i64 => 1116, /* serde enum PrefabGen::CustomAsset */
                1_i64 => 1118, /* serde enum PrefabGen::Geo */
                2_i64 => 1120, /* serde enum PrefabGen::LoadObj */
                3_i64 => 1121, /* serde enum PrefabGen::Sprite */
                4_i64 => 1122, /* serde enum PrefabGen::Unknown */
                5_i64 => 1125, /* unrecovered variant at 0x976a30 */
                6_i64 => 1129, /* unrecovered variant at 0x976a30 */
                7_i64 => 1161, /* unrecovered variant at 0x976a30 */
                _ => 1180, /* unrecovered default arm at 0x976a30 */
            });
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            return Some(332);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            return Some(1192);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part28(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            return Some(1123);
        }
        1123 => {
            l.v260 = (((((l.v260 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v372 = (((((l.v372 as i64) >> 32) << 32) | ((l.v260 as u32) as i64)));
            return Some(1127);
        }
        1124 => {
            return Some(1125);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            l.v372 = (((((l.v372 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(1127);
        }
        1127 => {
            l.v261 = l.v255;
            l.v373 = l.v253;
            return Some(1192);
        }
        1128 => {
            return Some(1129);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            l.v169 = (0_i64 as u64);
            return Some(if ((l.v366 as i64) >= 2_i64) { 1131 } else { 1132 });
        }
        1131 => {
            l.v169 = (((l.v366 as i64).wrapping_sub(2_i64)) as u64);
            return Some(1132);
        }
        1132 => {
            l.v159 = ((12_i64.wrapping_mul((l.v169 as i64))) as u64);
            return Some(if (((12_i64.wrapping_mul((l.v169 as i64))) > 9223372036854775804_i64) || ((l.v169 as i64) > 1537228672809129301_i64)) { 1133 } else { 1135 });
        }
        1133 => {
            return Some(1085);
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            return Some(if ((l.v159 as i64) != 0_i64) { 1136 } else { 1140 });
        }
        1136 => {
            l.v352 = sub_308640(&[(12_i64.wrapping_mul((l.v169 as i64))), 4_i64]);
            return Some(if (l.v352 == 0_i64) { 1137 } else { 1139 });
        }
        1137 => {
            return Some(1253);
        }
        1138 => {
            return Some(1139);
        }
        1139 => {
            l.v261 = l.v352;
            l.v351 = (3_i64.wrapping_mul((l.v169 as i64)));
            return Some(1141);
        }
        1140 => {
            l.v261 = 4_i64;
            l.v351 = 0_i64;
            return Some(1141);
        }
        1141 => {
            let _ = ((l.v369.wrapping_add(0_i64)), l.v351);
            let _ = ((l.v369.wrapping_add(1_i64)), l.v261);
            let _ = ((l.v369.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.v366 as i64) < 3_i64) { 1142 } else { 1144 });
        }
        1142 => {
            l.v353 = (0_i64 as u64);
            return Some(1189);
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            l.v357 = l.v261;
            l.v353 = (0_i64 as u64);
            l.v358 = (0_i64 as u64);
            return Some(1145);
        }
        1145 => {
            l.v361 = (((l.v358 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v358 as i64) & 1_i64) != 0_i64) { 1146 } else { 1151 });
        }
        1146 => {
            return Some(if (((l.v358 as i64).wrapping_add(2_i64)) >= (l.v366 as i64)) { 1147 } else { 1148 });
        }
        1147 => {
            let _ = sub_172658(&[((l.v358 as i64).wrapping_add(2_i64)), (l.v366 as i64), 0_i64]);
            return Some(1148);
        }
        1148 => {
            l.v363 = ((l.v255.wrapping_add(((4_i64.wrapping_mul((l.v358 as i64))).wrapping_add(8_i64)))) as i32);
            l.v359 = (_mm_loadl_epi64(&[(l.v255.wrapping_add((4_i64.wrapping_mul((l.v358 as i64)))))]) as i128);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_sub((l.v353 as i64))) <= 2_i64) { 1149 } else { 1150 });
        }
        1149 => {
            l.v367 = ((l.v359 as i64) as i128);
            let _ = sub_1925a0(&[l.v369, (l.v353 as i64), 3_i64, 4_i64, 4_i64]);
            l.v359 = (_mm_load_si128(&[(l.v367 as i64)]) as i128);
            l.v357 = (l.v369.wrapping_add(1_i64));
            l.v353 = ((l.v369.wrapping_add(2_i64)) as u64);
            return Some(1150);
        }
        1150 => {
            let _ = (((l.v359 as i64).wrapping_add(0_i64)), (_mm_shuffle_epi32(&[(l.v359 as i64), 225_i64]).wrapping_add(0_i64)));
            l.v360 = (l.v357.wrapping_add((4_i64.wrapping_mul((l.v353 as i64)))));
            let _ = (l.v360, (l.v363 as i64));
            return Some(1158);
        }
        1151 => {
            return Some(if ((l.v361 as i64) >= (l.v366 as i64)) { 1152 } else { 1153 });
        }
        1152 => {
            let _ = sub_172658(&[((l.v358 as i64).wrapping_add(1_i64)), (l.v366 as i64), 0_i64]);
            return Some(1153);
        }
        1153 => {
            return Some(if (((l.v358 as i64).wrapping_add(2_i64)) >= (l.v366 as i64)) { 1154 } else { 1155 });
        }
        1154 => {
            let _ = sub_172658(&[((l.v358 as i64).wrapping_add(2_i64)), (l.v366 as i64), 0_i64]);
            return Some(1155);
        }
        1155 => {
            l.v362 = ((l.v255.wrapping_add((4_i64.wrapping_mul((l.v358 as i64))))) as i32);
            l.v359 = (_mm_loadl_epi64(&[(l.v255.wrapping_add(((4_i64.wrapping_mul((l.v358 as i64))).wrapping_add(4_i64))))]) as i128);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_sub((l.v353 as i64))) <= 2_i64) { 1156 } else { 1157 });
        }
        1156 => {
            l.v367 = ((l.v359 as i64) as i128);
            let _ = sub_1925a0(&[l.v369, (l.v353 as i64), 3_i64, 4_i64, 4_i64]);
            let _ = (((l.v359 as i64).wrapping_add(0_i64)), (_mm_load_si128(&[(l.v367 as i64)]).wrapping_add(0_i64)));
            l.v353 = ((l.v369.wrapping_add(2_i64)) as u64);
            return Some(1157);
        }
        1157 => {
            l.v360 = ((l.v369.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul((l.v353 as i64)))));
            l.v357 = (l.v369.wrapping_add(1_i64));
            let _ = (l.v360, (l.v362 as i64));
            return Some(1158);
        }
        1158 => {
            let _ = ((l.v360.wrapping_add(4_i64)), ((l.v359 as i64).wrapping_add(0_i64)));
            l.v353 = ((l.v353 as i64).wrapping_add(3_i64) as u64);
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v353 as i64));
            l.v358 = ((l.v361 as i64) as u64);
            return Some(if ((l.v361 as i64) < (l.v169 as i64)) { 1145 } else { 1159 });
        }
        1159 => {
            return Some(1188);
        }
        _ => None,
    }
}

// split-helper 30/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part29(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1161);
        }
        1161 => {
            return Some(1162);
        }
        1162 => {
            l.v348 = (0_i64 as u64);
            return Some(if ((l.v366 as i64) >= 2_i64) { 1163 } else { 1164 });
        }
        1163 => {
            l.v348 = (((l.v366 as i64).wrapping_sub(2_i64)) as u64);
            return Some(1164);
        }
        1164 => {
            l.v159 = ((12_i64.wrapping_mul((l.v348 as i64))) as u64);
            return Some(if (((12_i64.wrapping_mul((l.v348 as i64))) > 9223372036854775804_i64) || ((l.v348 as i64) > 1537228672809129301_i64)) { 1165 } else { 1167 });
        }
        1165 => {
            return Some(1085);
        }
        1166 => {
            return Some(1167);
        }
        1167 => {
            return Some(if ((l.v159 as i64) != 0_i64) { 1168 } else { 1172 });
        }
        1168 => {
            l.v349 = sub_308640(&[(12_i64.wrapping_mul((l.v348 as i64))), 4_i64]);
            return Some(if (l.v349 == 0_i64) { 1169 } else { 1171 });
        }
        1169 => {
            return Some(1253);
        }
        1170 => {
            return Some(1171);
        }
        1171 => {
            l.v350 = l.v349;
            l.v351 = (3_i64.wrapping_mul((l.v348 as i64)));
            l.v261 = l.v350;
            return Some(1173);
        }
        1172 => {
            l.v261 = 4_i64;
            l.v351 = 0_i64;
            return Some(1173);
        }
        1173 => {
            let _ = ((l.v369.wrapping_add(0_i64)), l.v351);
            let _ = ((l.v369.wrapping_add(1_i64)), l.v261);
            let _ = ((l.v369.wrapping_add(2_i64)), 0_i64);
            l.v353 = (0_i64 as u64);
            l.v169 = (((l.v366 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v366 as i64) == 0_i64) { 1174 } else { 1175 });
        }
        1174 => {
            l.v169 = (0_i64 as u64);
            return Some(1175);
        }
        1175 => {
            return Some(if ((l.v169 as i64) < 2_i64) { 1176 } else { 1178 });
        }
        1176 => {
            return Some(1189);
        }
        1177 => {
            return Some(1178);
        }
        1178 => {
            l.v354 = l.v261;
            l.v159 = (2_i64 as u64);
            l.v353 = (0_i64 as u64);
            return Some(1180);
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            return Some(1181);
        }
        1181 => {
            return Some(if ((l.v366 as i64) == (l.v159 as i64)) { 1182 } else { 1184 });
        }
        1182 => {
            return Some(1254);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            l.v355 = (l.v255 as i32);
            l.v356 = (_mm_loadl_epi64(&[(l.v255.wrapping_add(((4_i64.wrapping_mul((l.v159 as i64))).wrapping_sub(4_i64))))]) as i128);
            return Some(if (((l.v369.wrapping_add(0_i64)).wrapping_sub((l.v353 as i64))) <= 2_i64) { 1185 } else { 1186 });
        }
        1185 => {
            l.v367 = ((l.v356 as i64) as i128);
            let _ = sub_1925a0(&[l.v369, (l.v353 as i64), 3_i64, 4_i64, 4_i64]);
            let _ = (((l.v356 as i64).wrapping_add(0_i64)), (_mm_load_si128(&[(l.v367 as i64)]).wrapping_add(0_i64)));
            l.v354 = (l.v369.wrapping_add(1_i64));
            l.v353 = ((l.v369.wrapping_add(2_i64)) as u64);
            return Some(1186);
        }
        1186 => {
            let _ = ((l.v354.wrapping_add((4_i64.wrapping_mul((l.v353 as i64))))), (l.v355 as i64));
            let _ = ((l.v354.wrapping_add(((4_i64.wrapping_mul((l.v353 as i64))).wrapping_add(4_i64)))), ((l.v356 as i64).wrapping_add(0_i64)));
            l.v353 = ((l.v353 as i64).wrapping_add(3_i64) as u64);
            let _ = ((l.v369.wrapping_add(2_i64)), (l.v353 as i64));
            l.v188 = ((if (0_i64 < (l.v169 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v188 as i64) != 0_i64) { 1181 } else { 1187 });
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            l.v261 = (l.v369.wrapping_add(1_i64));
            l.v351 = (l.v369.wrapping_add(0_i64));
            return Some(1189);
        }
        1189 => {
            l.v366 = ((l.v353 as i64) as u64);
            l.v373 = l.v351;
            return Some(if (l.v253 != 0_i64) { 1190 } else { 1191 });
        }
        1190 => {
            let _ = free(&[l.v255]);
            return Some(1191);
        }
        1191 => {
            l.v372 = (((((l.v372 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(1192);
        }
        1192 => {
            l.v401 = l.v261;
            let _ = ((l.v376 as i64), 0_i64);
            let _ = (((l.v376 as i64).wrapping_add(1_i64)), 8_i64);
            l.v377 = 0_i64;
            l.v370 = (l.nmemb as i64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v316 = ((l.nmemb as i64).wrapping_add(24_i64));
            l.nmemb = ((12_i64.wrapping_mul((l.v385 as i64))) as u64);
            l.v375 = (8_i64 as u64);
            l.v317 = 16_i64;
            l.v318 = (0_i64 as u64);
            let _ = (((l.v378 as i64).wrapping_add(0_i64)), l.v316);
            return Some(1193);
        }
        1193 => {
            return Some(if true { 1194 } else { 1274 });
        }
        1194 => {
            return Some(if ((l.v316.wrapping_add(4_i64)) == -1_i64) { 1196 } else { 1197 });
        }
        1195 => {
            l.v316 = ((l.v378 as i64).wrapping_add(0_i64));
            return Some(1193);
        }
        1196 => {
            l.v324 = 4_i64;
            l.v325 = 4_i64;
            return Some(1198);
        }
        1197 => {
            l.v324 = (l.v316.wrapping_add(5_i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v325 = (l.v324.wrapping_add((24_i64.wrapping_mul((l.v316.wrapping_add(6_i64))))));
            return Some(1198);
        }
        1198 => {
            l.v326 = -6148914691236517205_i64;
            let _ = (((l.v367 as i64).wrapping_add(0_i64)), (l.v318 as i64));
            return Some(if ((l.v318 as i64) >= (-6148914691236517205_i64.wrapping_mul(((l.v325.wrapping_sub(l.v324)).wrapping_shr((3_i64 as u32)))))) { 1199 } else { 1201 });
        }
        1199 => {
            return Some(1274);
        }
        _ => None,
    }
}

// split-helper 31/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part30(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_980190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(1201);
        }
        1201 => {
            return Some(if ((l.v324.wrapping_add((l.v317.wrapping_sub(16_i64)))) == 1_i64) { 1202 } else { 1212 });
        }
        1202 => {
            l.v327 = ((l.v324.wrapping_add((l.v317.wrapping_sub(12_i64)))) as u64);
            l.v328 = l.v370;
            return Some(if ((l.v370.wrapping_add(6_i64)) <= (l.v327 as i64)) { 1203 } else { 1204 });
        }
        1203 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1204);
        }
        1204 => {
            l.v326 = ((l.v370.wrapping_add(5_i64)).wrapping_add((272_i64.wrapping_mul((l.v327 as i64)))));
            l.v329 = l.v370;
            return Some(if ((l.v324.wrapping_add((l.v317.wrapping_sub(8_i64)))) != 1_i64) { 1205 } else { 1211 });
        }
        1205 => {
            return Some(1206);
        }
        1206 => {
            l.v330 = 0_i64;
            return Some(if ((l.v324.wrapping_add(l.v317)) != 1_i64) { 1207 } else { 1209 });
        }
        1207 => {
            return Some(1220);
        }
        1208 => {
            return Some(1209);
        }
        1209 => {
            return Some(1226);
        }
        1210 => {
            return Some(1211);
        }
        1211 => {
            return Some(1216);
        }
        1212 => {
            l.v329 = 0_i64;
            l.v328 = l.v370;
            return Some(if ((l.v324.wrapping_add((l.v317.wrapping_sub(8_i64)))) != 1_i64) { 1213 } else { 1215 });
        }
        1213 => {
            return Some(1206);
        }
        1214 => {
            return Some(1215);
        }
        1215 => {
            return Some(1216);
        }
        1216 => {
            l.v332 = ((l.v324.wrapping_add((l.v317.wrapping_sub(4_i64)))) as u64);
            return Some(if ((l.v328.wrapping_add(6_i64)) <= (l.v332 as i64)) { 1217 } else { 1218 });
        }
        1217 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1218);
        }
        1218 => {
            l.v253 = ((l.v328.wrapping_add(5_i64)).wrapping_add((272_i64.wrapping_mul((l.v332 as i64)))));
            l.v330 = l.v328;
            return Some(if ((l.v324.wrapping_add(l.v317)) != 1_i64) { 1219 } else { 1225 });
        }
        1219 => {
            return Some(1220);
        }
        1220 => {
            l.v328 = 0_i64;
            return Some(if (l.v329 == 0_i64) { 1221 } else { 1223 });
        }
        1221 => {
            return Some(1230);
        }
        1222 => {
            return Some(1223);
        }
        1223 => {
            return Some(1236);
        }
        1224 => {
            return Some(1225);
        }
        1225 => {
            return Some(1226);
        }
        1226 => {
            l.v331 = ((l.v324.wrapping_add((l.v317.wrapping_add(4_i64)))) as u64);
            return Some(if ((l.v328.wrapping_add(6_i64)) <= (l.v331 as i64)) { 1227 } else { 1228 });
        }
        1227 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1228);
        }
        1228 => {
            l.v169 = (((l.v328.wrapping_add(5_i64)).wrapping_add((272_i64.wrapping_mul((l.v331 as i64))))) as u64);
            return Some(if (l.v329 == 0_i64) { 1229 } else { 1235 });
        }
        1229 => {
            return Some(1230);
        }
        1230 => {
            let _ = (l.v387, -2_i64);
            return Some(if (l.v330 != 0_i64) { 1231 } else { 1233 });
        }
        1231 => {
            return Some(1238);
        }
        1232 => {
            return Some(1233);
        }
        1233 => {
            return Some(1245);
        }
        1234 => {
            return Some(1235);
        }
        1235 => {
            return Some(1236);
        }
        1236 => {
            let _ = sub_980190(&[l.v387, l.v329, l.v326, l.v371, (l.v365 as i64)]);
            return Some(if (l.v330 != 0_i64) { 1237 } else { 1244 });
        }
        1237 => {
            return Some(1238);
        }
        1238 => {
            let _ = sub_980190(&[l.v379, l.v330, l.v253, l.v371, (l.v365 as i64)]);
            return Some(if (l.v328 == 0_i64) { 1239 } else { 1241 });
        }
        1239 => {
            return Some(1249);
        }
        _ => None,
    }
}

// split-helper 32/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part31(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_980190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_980700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            return Some(1241);
        }
        1241 => {
            return Some(1242);
        }
        1242 => {
            let _ = sub_980190(&[l.v369, l.v328, (l.v169 as i64), l.v371, (l.v365 as i64)]);
            return Some(1249);
        }
        1243 => {
            return Some(1244);
        }
        1244 => {
            return Some(1245);
        }
        1245 => {
            let _ = (l.v379, -2_i64);
            return Some(if (l.v328 != 0_i64) { 1246 } else { 1248 });
        }
        1246 => {
            return Some(1242);
        }
        1247 => {
            return Some(1248);
        }
        1248 => {
            return Some(1249);
        }
        1249 => {
            l.v407 = ((l.v387.wrapping_add(8_i64)) as i128);
            l.v408 = ((l.v387.wrapping_add(24_i64)) as i128);
            l.v409 = ((l.v387.wrapping_add(40_i64)) as i128);
            l.v410 = ((l.v387.wrapping_add(56_i64)) as i128);
            l.v411 = ((l.v387.wrapping_add(72_i64)) as i128);
            l.v412 = ((l.v387.wrapping_add(88_i64)) as i128);
            l.v159 = (l.v379 as u64);
            l.v333 = (_mm_loadu_si128(&[(l.v380 as i64)]) as i128);
            l.v334 = (_mm_loadu_si128(&[(l.v381 as i64)]) as i128);
            l.v335 = (_mm_loadu_si128(&[l.v382]) as i128);
            l.v413 = ((l.v379.wrapping_add(8_i64)) as i128);
            l.v414 = ((l.v333 as i64) as i128);
            l.v415 = ((l.v334 as i64) as i128);
            l.v416 = ((l.v335 as i64) as i128);
            l.v417 = ((l.v382.wrapping_add(16_i64)) as i128);
            l.v418 = (_mm_loadu_si128(&[(l.v382.wrapping_add(32_i64))]) as i128);
            return Some(if (l.v387 == -2_i64) { 1250 } else { 1264 });
        }
        1250 => {
            l.v339 = ((l.v385 as i64) as u64);
            return Some(if ((l.v385 as i64) != 0_i64) { 1251 } else { 1259 });
        }
        1251 => {
            l.v340 = calloc(&[(l.nmemb as i64), 1_i64]);
            return Some(if (l.v340 == 0_i64) { 1252 } else { 1255 });
        }
        1252 => {
            let _ = sub_16c973(&[4_i64, (l.nmemb as i64)]);
            return Some(1253);
        }
        1253 => {
            let _ = sub_16c973(&[4_i64, (l.v159 as i64)]);
            return Some(1254);
        }
        1254 => {
            let _ = sub_172658(&[(l.v159 as i64), (l.v366 as i64), 0_i64]);
            return Some(1255);
        }
        1255 => {
            l.v253 = l.v340;
            l.v169 = ((l.v339 as i64) as u64);
            l.v321 = -1_i64;
            return Some(if ((l.v159 as i64) != -2_i64) { 1256 } else { 1258 });
        }
        1256 => {
            return Some(1257);
        }
        1257 => {
            let _ = ((l.v369.wrapping_add(0_i64)), (l.v159 as i64));
            let _ = ((l.v369.wrapping_add(11_i64)), (l.v418 as i64));
            let _ = ((l.v369.wrapping_add(9_i64)), (l.v417 as i64));
            l.v319 = (_mm_load_si128(&[(l.v414 as i64)]) as i128);
            l.v320 = (_mm_load_si128(&[(l.v415 as i64)]) as i128);
            let _ = ((l.v369.wrapping_add(7_i64)), _mm_load_si128(&[(l.v416 as i64)]));
            let _ = ((l.v369.wrapping_add(5_i64)), (l.v320 as i64));
            let _ = ((l.v369.wrapping_add(3_i64)), (l.v319 as i64));
            let _ = ((l.v369.wrapping_add(1_i64)), (l.v413 as i64));
            let _ = sub_980700(&[l.v379, l.v369]);
            l.v321 = l.v379;
            l.v419 = (_mm_loadu_si128(&[(l.v379.wrapping_add(8_i64))]) as i128);
            return Some(1258);
        }
        1258 => {
            return Some(1263);
        }
        1259 => {
            l.v253 = 4_i64;
            l.v169 = (0_i64 as u64);
            l.v321 = -1_i64;
            return Some(if (l.v379 != -2_i64) { 1260 } else { 1262 });
        }
        1260 => {
            return Some(1257);
        }
        1261 => {
            return Some(1262);
        }
        1262 => {
            return Some(1263);
        }
        1263 => {
            return Some(1271);
        }
        1264 => {
            return Some(if (l.v387 == -3_i64) { 1265 } else { 1267 });
        }
        1265 => {
            return Some(1274);
        }
        1266 => {
            return Some(1267);
        }
        1267 => {
            let _ = ((l.v369.wrapping_add(0_i64)), l.v387);
            let _ = ((l.v369.wrapping_add(11_i64)), (l.v412 as i64));
            let _ = ((l.v369.wrapping_add(9_i64)), (l.v411 as i64));
            l.v336 = (_mm_load_si128(&[(l.v407 as i64)]) as i128);
            l.v337 = (_mm_load_si128(&[(l.v408 as i64)]) as i128);
            l.v338 = (_mm_load_si128(&[(l.v409 as i64)]) as i128);
            let _ = ((l.v369.wrapping_add(7_i64)), _mm_load_si128(&[(l.v410 as i64)]));
            let _ = ((l.v369.wrapping_add(5_i64)), (l.v338 as i64));
            let _ = ((l.v369.wrapping_add(3_i64)), (l.v337 as i64));
            let _ = ((l.v369.wrapping_add(1_i64)), (l.v336 as i64));
            let _ = sub_980700(&[l.v379, l.v369]);
            l.v253 = (l.v379.wrapping_add(8_i64));
            l.v169 = (l.v379 as u64);
            l.v339 = ((l.v379.wrapping_add(16_i64)) as u64);
            l.v321 = -1_i64;
            return Some(if ((l.v159 as i64) != -2_i64) { 1268 } else { 1270 });
        }
        1268 => {
            return Some(1257);
        }
        1269 => {
            return Some(1270);
        }
        1270 => {
            return Some(1271);
        }
        1271 => {
            let _ = (l.v369, (l.v419 as i64));
            l.v322 = ((l.v367 as i64).wrapping_add(0_i64));
            return Some(if (((l.v367 as i64).wrapping_add(0_i64)) == (l.v376 as i64)) { 1272 } else { 1273 });
        }
        1272 => {
            let _ = sub_193f60(&[(l.v376 as i64)]);
            l.v375 = (((l.v376 as i64).wrapping_add(1_i64)) as u64);
            return Some(1273);
        }
        1273 => {
            l.v318 = ((l.v322.wrapping_add(1_i64)) as u64);
            l.v323 = ((l.v375 as i64) as u64);
            let _ = (((l.v375 as i64).wrapping_add(((2_i64.wrapping_mul(l.v317)).wrapping_sub(32_i64)))), (l.v169 as i64));
            let _ = (((l.v323 as i64).wrapping_add(((2_i64.wrapping_mul(l.v317)).wrapping_sub(24_i64)))), l.v253);
            let _ = (((l.v323 as i64).wrapping_add(((2_i64.wrapping_mul(l.v317)).wrapping_sub(16_i64)))), (l.v339 as i64));
            let _ = (((l.v323 as i64).wrapping_add(((2_i64.wrapping_mul(l.v317)).wrapping_sub(8_i64)))), l.v321);
            let _ = (((l.v323 as i64).wrapping_add((2_i64.wrapping_mul(l.v317)))), _mm_load_si128(&[l.v369]));
            l.v377 = (l.v318 as i64);
            l.v317 = (l.v317 as i64).wrapping_add(24_i64);
            return Some(1193);
        }
        1274 => {
            l.v341 = l.v394;
            let _ = qmemcpy(&[(l.v394.wrapping_add(2_i64)), l.v386, 24_i64]);
            let _ = ((l.v341.wrapping_add(10_i64)), l.v377);
            let _ = ((l.v341.wrapping_add(4_i64)), (l.v376 as i64));
            return Some(if ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_add(64_i64)) == 1_i64) { 1275 } else { 1278 });
        }
        1275 => {
            l.v342 = ((((l.v378 as i64).wrapping_add(0_i64)).wrapping_add(68_i64)) as u64);
            l.v343 = 1_i64;
            l.v344 = l.v397;
            l.v345 = ((l.v366 as i64) as u64);
            return Some(if ((l.v370.wrapping_add(45_i64)) <= (l.v342 as i64)) { 1276 } else { 1277 });
        }
        1276 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1277);
        }
        1277 => {
            return Some(1281);
        }
        1278 => {
            let _ = (l.v387, 0_i64);
            l.v342 = (0_i64 as u64);
            l.v344 = l.v397;
            l.v345 = ((l.v366 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 1279 } else { 1280 });
        }
        1279 => {
            let _ = (l.v379, l.v387);
            let _ = ((l.v369.wrapping_add(0_i64)), l.v379);
            l.v342 = (sub_225270(&[0_i64, 0_i64, l.v369, 0_i64, 0_i64]) as u64);
            return Some(1280);
        }
        _ => None,
    }
}

// split-helper 33/33 | addr=0x976a30 | source=crates/kr-assets/src/loaders/gltf.rs:175 | blocks=1280..1311
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976a30_part32(l: &mut Locals976A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            l.v343 = 0_i64;
            return Some(1281);
        }
        1281 => {
            l.v346 = ((l.v420.wrapping_add(1_i64)) as i128);
            let _ = ((l.v341.wrapping_add(160_i64)), (if (l.v389 != -1_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v341.wrapping_add(161_i64)), (if (l.v391 != -1_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v341.wrapping_add(9_i64)), (l.v346 as i64));
            let _ = (l.v341, l.v343);
            let _ = ((l.v341.wrapping_add(1_i64)), (l.v342 as i64));
            let _ = ((l.v341.wrapping_add(5_i64)), l.v373);
            let _ = ((l.v341.wrapping_add(6_i64)), l.v401);
            let _ = ((l.v341.wrapping_add(7_i64)), (l.v345 as i64));
            let _ = ((l.v341.wrapping_add(11_i64)), l.v384);
            let _ = ((l.v341.wrapping_add(12_i64)), l.v392);
            let _ = ((l.v341.wrapping_add(13_i64)), l.v383);
            let _ = ((l.v341.wrapping_add(14_i64)), l.v344);
            let _ = ((l.v341.wrapping_add(15_i64)), l.v390);
            let _ = ((l.v341.wrapping_add(16_i64)), l.v374);
            let _ = ((l.v341.wrapping_add(17_i64)), l.v398);
            l.v347 = l.v368;
            let _ = ((l.v341.wrapping_add(162_i64)), (if (l.v368 != -1_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v341.wrapping_add(163_i64)), l.v372);
            return Some(if ((l.v347.wrapping_sub(1_i64)) <= -3_i64) { 1282 } else { 1296 });
        }
        1282 => {
            let _ = free(&[l.ptr]);
            return Some(if ((l.v391.wrapping_sub(1_i64)) > -3_i64) { 1283 } else { 1285 });
        }
        1283 => {
            return Some(1300);
        }
        1284 => {
            return Some(1285);
        }
        1285 => {
            return Some(1286);
        }
        1286 => {
            let _ = free(&[l.v400]);
            return Some(if ((l.v389.wrapping_sub(1_i64)) > -3_i64) { 1287 } else { 1289 });
        }
        1287 => {
            return Some(1304);
        }
        1288 => {
            return Some(1289);
        }
        1289 => {
            return Some(1290);
        }
        1290 => {
            let _ = free(&[l.v399]);
            return Some(if (l.v402 == 0_i64) { 1291 } else { 1293 });
        }
        1291 => {
            return None;
        }
        1292 => {
            return Some(1293);
        }
        1293 => {
            return Some(1294);
        }
        1294 => {
            let _ = free(&[l.v403]);
            return None;
        }
        1295 => {
            return Some(1296);
        }
        1296 => {
            return Some(if ((l.v391.wrapping_sub(1_i64)) <= -3_i64) { 1297 } else { 1299 });
        }
        1297 => {
            return Some(1286);
        }
        1298 => {
            return Some(1299);
        }
        1299 => {
            return Some(1300);
        }
        1300 => {
            return Some(if ((l.v389.wrapping_sub(1_i64)) <= -3_i64) { 1301 } else { 1303 });
        }
        1301 => {
            return Some(1290);
        }
        1302 => {
            return Some(1303);
        }
        1303 => {
            return Some(1304);
        }
        1304 => {
            return Some(if (l.v402 != 0_i64) { 1305 } else { 1307 });
        }
        1305 => {
            return Some(1294);
        }
        1306 => {
            return Some(1307);
        }
        1307 => {
            return None;
        }
        1308 => {
            return Some(1309);
        }
        1309 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(1310);
        }
        1310 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x976a30 | size=16827B | source=crates/kr-assets/src/loaders/gltf.rs:175
// attributed_module=kr_assets::loaders::gltf | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/gltf.rs:143 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_976a30(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64) {
    let mut l = Locals976A30 {
        a1,
        a2,
        a3,
        a4,
        i: 0_i64,
        nmemb: 0_u64,
        ptr: 0_i64,
        si128: 0_i128,
        v10: 0_i128,
        v100: 0_i64,
        v101: false,
        v102: 0_u64,
        v103: 0_u64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_i64,
        v107: false,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i128,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_u64,
        v113: 0_u64,
        v114: 0_u64,
        v115: 0_u64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i128,
        v120: 0_i128,
        v121: 0_i128,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i32,
        v126: 0_i64,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i128,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i64,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_u64,
        v14: 0_i128,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_u64,
        v143: 0_i64,
        v144: 0_u64,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i128,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_u64,
        v156: 0_u64,
        v157: 0_u64,
        v158: 0_u64,
        v159: 0_u64,
        v16: 0_i128,
        v160: 0_i64,
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_u64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i128,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_u64,
        v18: 0_i128,
        v180: 0_i64,
        v181: 0_u64,
        v182: 0_i64,
        v183: 0_u64,
        v184: 0_i64,
        v185: 0_u64,
        v186: 0_i64,
        v187: 0_u64,
        v188: false,
        v189: 0_u64,
        v19: 0_i128,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i128,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i128,
        v200: 0_u64,
        v201: 0_u64,
        v202: 0_i64,
        v203: false,
        v204: 0_u64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_u64,
        v209: 0_i64,
        v21: 0_i128,
        v210: 0_u64,
        v211: 0_i64,
        v212: false,
        v213: 0_u64,
        v214: 0_u64,
        v215: 0_i64,
        v216: false,
        v217: 0_u64,
        v218: 0_u64,
        v219: 0_i64,
        v22: 0_i64,
        v220: false,
        v221: 0_u64,
        v222: 0_u64,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_i64,
        v228: 0_u64,
        v229: 0_u64,
        v23: 0_i32,
        v230: 0_i64,
        v231: false,
        v232: 0_u64,
        v233: 0_u64,
        v234: 0_u64,
        v235: 0_i64,
        v236: 0_u64,
        v237: 0_i64,
        v238: 0_u64,
        v239: 0_u64,
        v24: 0_i32,
        v240: 0_i64,
        v241: false,
        v242: 0_u64,
        v243: 0_u64,
        v244: 0_u64,
        v245: 0_u64,
        v246: 0_i64,
        v247: 0_u64,
        v248: 0_u64,
        v249: 0_i64,
        v25: 0_i64,
        v250: false,
        v251: 0_u64,
        v252: 0_u64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: false,
        v263: 0_u64,
        v264: 0_u64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i128,
        v269: 0_i128,
        v27: 0_i128,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i128,
        v273: 0_i64,
        v274: 0_i64,
        v275: false,
        v276: 0_u64,
        v277: 0_u64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_u64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_u64,
        v283: 0_i64,
        v284: 0_i64,
        v285: false,
        v286: 0_u64,
        v287: 0_i64,
        v288: 0_i64,
        v289: false,
        v29: 0_i64,
        v290: 0_u64,
        v291: 0_i64,
        v292: 0_i64,
        v293: false,
        v294: 0_i32,
        v295: 0_i32,
        v296: 0_u64,
        v297: false,
        v298: 0_u64,
        v299: 0_u64,
        v30: 0_i128,
        v300: 0_u64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i128,
        v305: 0_i128,
        v306: 0_i128,
        v307: 0_i64,
        v308: 0_i32,
        v309: 0_i64,
        v31: 0_i64,
        v310: false,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_u64,
        v319: 0_i128,
        v32: 0_i128,
        v320: 0_i128,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_u64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_u64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_u64,
        v332: 0_u64,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i128,
        v338: 0_i128,
        v339: 0_u64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_u64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_u64,
        v346: 0_i128,
        v347: 0_i64,
        v348: 0_u64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_u64,
        v354: 0_i64,
        v355: 0_i32,
        v356: 0_i128,
        v357: 0_i64,
        v358: 0_u64,
        v359: 0_i128,
        v36: 0_u64,
        v360: 0_i64,
        v361: 0_u64,
        v362: 0_i32,
        v363: 0_i32,
        v364: 0.0_f64,
        v365: 0_u64,
        v366: 0_u64,
        v367: 0_i128,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i128,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_u64,
        v376: 0_i128,
        v377: 0_i64,
        v378: 0_i128,
        v379: 0_i64,
        v38: 0_u64,
        v380: 0_i128,
        v381: 0_i128,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_u64,
        v386: 0_i64,
        v387: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i32,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_u64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i128,
        v408: 0_i128,
        v409: 0_i128,
        v41: 0_u64,
        v410: 0_i128,
        v411: 0_i128,
        v412: 0_i128,
        v413: 0_i128,
        v414: 0_i128,
        v415: 0_i128,
        v416: 0_i128,
        v417: 0_i128,
        v418: 0_i128,
        v419: 0_i128,
        v42: 0_u64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_u64,
        v49: 0_u64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: false,
        v53: 0_u64,
        v54: 0_u64,
        v55: 0_u64,
        v56: 0_u64,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_u64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v62: false,
        v63: 0_u64,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_u64,
        v71: 0_u64,
        v72: 0_u64,
        v73: 0_u64,
        v74: 0_i64,
        v75: 0_i64,
        v76: false,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0_u64,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_u64,
        v87: 0_u64,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: false,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_u64,
        v95: 0_u64,
        v96: 0_u64,
        v97: 0_u64,
        v98: 0_u64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_976a30_part0(&mut l, _pc),
            1 => sub_976a30_part1(&mut l, _pc),
            2 => sub_976a30_part2(&mut l, _pc),
            3 => sub_976a30_part3(&mut l, _pc),
            4 => sub_976a30_part4(&mut l, _pc),
            5 => sub_976a30_part5(&mut l, _pc),
            6 => sub_976a30_part6(&mut l, _pc),
            7 => sub_976a30_part7(&mut l, _pc),
            8 => sub_976a30_part8(&mut l, _pc),
            9 => sub_976a30_part9(&mut l, _pc),
            10 => sub_976a30_part10(&mut l, _pc),
            11 => sub_976a30_part11(&mut l, _pc),
            12 => sub_976a30_part12(&mut l, _pc),
            13 => sub_976a30_part13(&mut l, _pc),
            14 => sub_976a30_part14(&mut l, _pc),
            15 => sub_976a30_part15(&mut l, _pc),
            16 => sub_976a30_part16(&mut l, _pc),
            17 => sub_976a30_part17(&mut l, _pc),
            18 => sub_976a30_part18(&mut l, _pc),
            19 => sub_976a30_part19(&mut l, _pc),
            20 => sub_976a30_part20(&mut l, _pc),
            21 => sub_976a30_part21(&mut l, _pc),
            22 => sub_976a30_part22(&mut l, _pc),
            23 => sub_976a30_part23(&mut l, _pc),
            24 => sub_976a30_part24(&mut l, _pc),
            25 => sub_976a30_part25(&mut l, _pc),
            26 => sub_976a30_part26(&mut l, _pc),
            27 => sub_976a30_part27(&mut l, _pc),
            28 => sub_976a30_part28(&mut l, _pc),
            29 => sub_976a30_part29(&mut l, _pc),
            30 => sub_976a30_part30(&mut l, _pc),
            31 => sub_976a30_part31(&mut l, _pc),
            32 => sub_976a30_part32(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x976110 | source=crates/kr-assets/src/loaders/gltf.rs:259 | blocks=89 | chunks=3
#[allow(dead_code)]
struct Locals976110 {
    a1: i64,
    a2: i64,
    i: i64,
    s1: i64,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: u64,
    v14: i64,
    v15: u64,
    v16: u64,
    v17: u64,
    v18: u64,
    v19: u64,
    v2: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i32,
    v27: i64,
    v28: u64,
    v29: i64,
    v30: i64,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i64,
    v36: u64,
    v37: i128,
    v39: i64,
    v4: i64,
    v40: u64,
    v41: u64,
    v42: i64,
    v43: i32,
    v44: u32,
    v45: i8,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: u64,
    v50: i32,
    v51: i64,
    v52: i128,
    v53: i128,
    v54: i64,
    v6: i64,
    v7: i64,
    v8: i8,
    v9: u64,
}

// split-helper 1/3 | addr=0x976110 | source=crates/kr-assets/src/loaders/gltf.rs:259 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976110_part0(l: &mut Locals976110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = l.a2;
            return Some(if (l.a2 == (l.a2.wrapping_add(1_i64))) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            let _ = (l.a2, (l.v4.wrapping_add(128_i64)));
            l.v5 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v6 = (l.a2.wrapping_add(3_i64));
            let _ = ((l.a2.wrapping_add(2_i64)), ((l.v5 as i64).wrapping_add(1_i64)));
            l.v7 = (l.a2.wrapping_add(4_i64));
            return Some(if ((l.v5 as i64) >= (l.v7.wrapping_add(16_i64))) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_172658(&[(l.v5 as i64), (l.v7.wrapping_add(16_i64)), 0_i64]);
            return Some(5);
        }
        5 => {
            l.v8 = (((l.v7.wrapping_add(8_i64)).wrapping_add((l.v5 as i64))) as i8);
            return Some(if ((l.v4.wrapping_add(104_i64)) != 1_i64) { 6 } else { 55 });
        }
        6 => {
            return Some(if ((l.v4.wrapping_add(80_i64)) == -1_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(8);
        }
        8 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v21 = (l.v4.wrapping_add(88_i64));
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v2 = ((l.v4.wrapping_add(96_i64)) as u64);
            return Some(if ((l.v2 as i64) >= 5_i64) { 9 } else { 13 });
        }
        9 => {
            l.v25 = l.a2;
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v26 = (bcmp(&[0_i64, (l.v4.wrapping_add(88_i64)), 5_i64]) as i32);
            l.a2 = l.v25;
            return Some(if ((l.v26 as i64) == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(48);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v27 = (l.a2.wrapping_add(6_i64));
            l.v23 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v27.wrapping_add(3_i64)) == 0_i64) { 14 } else { 17 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v20 = 0_i64;
            return Some(75);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v45 = ((l.v8 as i64) as i8);
            l.v28 = (sub_a34590(&[(l.v27.wrapping_add(4_i64)), (l.v27.wrapping_add(5_i64)), l.v21, (l.v2 as i64)]) as u64);
            l.v29 = l.v27;
            l.v30 = (l.v27.wrapping_add(1_i64));
            l.v31 = (_mm_cvtsi32_si128(&[((l.v28 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v32 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v31 as i64), (l.v31 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v20 = 0_i64;
            l.v33 = (-1_i64 as i128);
            l.v34 = 0_i64;
            l.i = 0_i64;
            return Some(18);
        }
        18 => {
            return Some(if true { 19 } else { 28 });
        }
        19 => {
            l.v36 = ((l.v30 & (l.v28 as i64)) as u64);
            l.v37 = (_mm_loadu_si128(&[(l.v29.wrapping_add((l.v36 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v37 as i64), (l.v32 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 21 } else { 23 });
        }
        20 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(18);
        }
        21 => {
            return Some(28);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v37 as i64), (l.v33 as i64)])]) != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(41);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v28 = ((l.i.wrapping_add(((l.v36 as i64).wrapping_add(16_i64)))) as u64);
            return Some(18);
        }
        28 => {
            l.v49 = ((l.v36 as i64) as u64);
            l.s1 = l.v21;
            l.v48 = l.v30;
            l.v53 = ((l.v32 as i64) as i128);
            l.v47 = l.i;
            l.v52 = ((l.v37 as i64) as i128);
            return Some(29);
        }
        29 => {
            return Some(if true { 30 } else { 39 });
        }
        30 => {
            l.v50 = (0_i64 as i32);
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v2 as i64) == (l.v29.wrapping_sub(((48_i64.wrapping_mul((l.v30 & ((l.v36 as i64).wrapping_add(0_i64))))).wrapping_sub(32_i64))))) { 31 } else { 35 });
        }
        31 => {
            l.v39 = (l.v29.wrapping_sub((48_i64.wrapping_mul((l.v30 & ((l.v36 as i64).wrapping_add(0_i64)))))));
            l.v51 = l.v29;
            l.v40 = ((l.v2 as i64) as u64);
            l.v41 = ((l.v2 as i64) as u64);
            l.v42 = l.v34;
            l.v43 = (({ let _ = (0_i64, [l.s1, (l.v39.wrapping_sub(40_i64)), (l.v40 as i64)]); 0_i64 }) as i32);
            l.v34 = l.v42;
            l.v2 = ((l.v41 as i64) as u64);
            l.v29 = l.v51;
            return Some(if ((l.v43 as i64) == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(39);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v44 = (((l.v50 as i64).wrapping_sub(1_i64)) as u32);
            l.v44 = ((((((l.v44 as i64) >> 16) << 16) | ((((l.v50 as i64) & ((l.v50 as i64).wrapping_sub(1_i64))) as u16) as i64))) as u32);
            let _ = (0_i64, (l.v44 as i64));
            l.v36 = ((l.v49 as i64) as u64);
            l.v21 = l.s1;
            l.v30 = l.v48;
            l.v32 = (_mm_load_si128(&[(l.v53 as i64)]) as i128);
            l.v33 = (-1_i64 as i128);
            l.i = l.v47;
            l.v37 = (_mm_load_si128(&[(l.v52 as i64)]) as i128);
            return Some(if (((l.v50 as i64) & ((l.v50 as i64).wrapping_sub(1_i64))) == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(24);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(29);
        }
        39 => {
            l.v20 = (l.v39.wrapping_sub(8_i64));
            return Some(if (l.v20 == 0_i64) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x976110 | source=crates/kr-assets/src/loaders/gltf.rs:259 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976110_part1(l: &mut Locals976110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_905e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v20 = 0_i64;
            return Some(41);
        }
        41 => {
            l.v24 = 0_i64;
            l.v8 = ((l.v45 as i64) as i8);
            return Some(88);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v21 = (l.v39.wrapping_sub(16_i64));
            l.v22 = malloc(&[l.v20]);
            l.v8 = ((l.v45 as i64) as i8);
            return Some(if (l.v22 != 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(87);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_16c973(&[1_i64, l.v20]);
            return Some(48);
        }
        48 => {
            let _ = sub_905e70(&[l.v54, l.v21, (l.v2 as i64)]);
            return Some(if ((l.v54.wrapping_add(0_i64)) != -1_i64) { 49 } else { 53 });
        }
        49 => {
            l.v24 = (l.v54.wrapping_add(3_i64));
            l.v23 = (l.v54.wrapping_add(4_i64));
            l.v20 = (l.v54.wrapping_add(5_i64));
            return Some(if ((l.v54.wrapping_add(0_i64)) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = free(&[(l.v54.wrapping_add(1_i64))]);
            return Some(51);
        }
        51 => {
            return Some(88);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v23 = (0_i64.wrapping_add(1_i64));
            return Some(15);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v9 = ((l.v4.wrapping_add(108_i64)) as u64);
            return Some(if ((l.v6.wrapping_add(30_i64)) <= (l.v9 as i64)) { 56 } else { 57 });
        }
        56 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(57);
        }
        57 => {
            l.v10 = ((l.v6.wrapping_add(29_i64)).wrapping_add((120_i64.wrapping_mul((l.v9 as i64)))));
            l.v11 = ((l.v10.wrapping_add(112_i64)) as u64);
            return Some(if ((l.v6.wrapping_add(27_i64)) <= (l.v11 as i64)) { 58 } else { 59 });
        }
        58 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(59);
        }
        59 => {
            return Some(if ((l.v4.wrapping_add(32_i64)) == -1_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(61);
        }
        61 => {
            l.v12 = (l.a2.wrapping_add(5_i64));
            l.v13 = ((l.v12.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v13 as i64) <= (l.v11 as i64)) { 62 } else { 63 });
        }
        62 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v13 as i64), 0_i64]);
            return Some(63);
        }
        63 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v14 = ((l.v12.wrapping_add(8_i64)).wrapping_add((24_i64.wrapping_mul((l.v11 as i64)))));
            return Some(if (l.v10 != 0_i64) { 64 } else { 77 });
        }
        64 => {
            l.v15 = ((l.v10.wrapping_add(8_i64)) as u64);
            l.v16 = ((l.v14.wrapping_add(16_i64)) as u64);
            l.v17 = ((l.v15 as i64) as u64);
            return Some(if ((l.v16 as i64) < (l.v15 as i64)) { 65 } else { 66 });
        }
        65 => {
            l.v17 = ((l.v14.wrapping_add(16_i64)) as u64);
            return Some(66);
        }
        66 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v18 = (((l.v10.wrapping_add(88_i64)).wrapping_add((l.v15 as i64))) as u64);
            l.v19 = ((l.v18 as i64) as u64);
            return Some(if ((l.v16 as i64) < (l.v18 as i64)) { 67 } else { 68 });
        }
        67 => {
            l.v19 = ((l.v14.wrapping_add(16_i64)) as u64);
            return Some(68);
        }
        68 => {
            return Some(if ((l.v18 as i64) < (l.v17 as i64)) { 69 } else { 70 });
        }
        69 => {
            let _ = sub_172550(&[(l.v17 as i64), (l.v19 as i64), (l.v16 as i64), 0_i64]);
            return Some(70);
        }
        70 => {
            l.v20 = ((l.v19 as i64).wrapping_sub((l.v17 as i64)));
            return Some(if (l.v20 != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(83);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v20 = 0_i64;
            l.v23 = (0_i64.wrapping_add(1_i64));
            return Some(75);
        }
        75 => {
            l.v24 = 0_i64;
            return Some(88);
        }
        76 => {
            return Some(77);
        }
        77 => {
            // field: Geometry::skin_weights_cap (usize @ +88)
            l.v20 = (l.v10.wrapping_add(88_i64));
            return Some(if ((l.v14.wrapping_add(16_i64)) < l.v20) { 78 } else { 79 });
        }
        78 => {
            l.v20 = (l.v14.wrapping_add(16_i64));
            return Some(79);
        }
        79 => {
            l.v17 = (0_i64 as u64);
            return Some(if (l.v20 == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x976110 | source=crates/kr-assets/src/loaders/gltf.rs:259 | blocks=80..89
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_976110_part2(l: &mut Locals976110, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(74);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v21 = ((l.v14.wrapping_add(8_i64)).wrapping_add((l.v17 as i64)));
            l.v22 = malloc(&[l.v20]);
            return Some(if (l.v22 == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(47);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v23 = l.v22;
            let _ = memcpy(&[l.v22, l.v21, l.v20]);
            l.v24 = l.v20;
            return Some(88);
        }
        88 => {
            let _ = (l.a1, l.v24);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v23);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v20);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v8 as i64));
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x976110 | size=992B | source=crates/kr-assets/src/loaders/gltf.rs:259
// attributed_module=kr_assets::loaders::gltf | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/gltf.rs:253 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_976110(mut a1: i64, mut a2: i64) {
    let mut l = Locals976110 {
        a1,
        a2,
        i: 0_i64,
        s1: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v2: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i32,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i64,
        v36: 0_u64,
        v37: 0_i128,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_i32,
        v44: 0_u32,
        v45: 0_i8,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_u64,
        v50: 0_i32,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i8,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_976110_part0(&mut l, _pc),
            1 => sub_976110_part1(&mut l, _pc),
            2 => sub_976110_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x9764f0 | source=crates/kr-assets/src/loaders/gltf.rs:? | blocks=93 | chunks=3
#[allow(dead_code)]
struct Locals9764F0 {
    a1: i64,
    a2: u64,
    a3: i8,
    a4: u64,
    a5: u64,
    a6: i64,
    a7: u64,
    a8: i64,
    i: i64,
    ptr: i64,
    result: i64,
    v10: u64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i128,
    v21: u64,
    v23: u64,
    v24: u64,
    v25: u64,
    v26: u64,
    v27: bool,
    v28: u64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: i128,
    v33: i64,
    v34: i64,
    v35: u64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v42: i64,
    v43: i128,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: u64,
    v52: u64,
    v53: i64,
    v54: i64,
    v55: i128,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: u64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x9764f0 | source=crates/kr-assets/src/loaders/gltf.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9764f0_part0(l: &mut Locals9764F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_153e4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1952f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_195540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_983a00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v9 = l.a1;
            l.v51 = ((l.a2 as i64) as u64);
            let _ = ((l.v67.wrapping_add(1_i64)), (l.a5 as i64));
            l.v10 = (((l.a2 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if ((l.v10 as i64) >= (l.a5 as i64)) { 1 } else { 52 });
        }
        1 => {
            return Some(if ((l.a3 as i64) != 0_i64) { 2 } else { 8 });
        }
        2 => {
            l.v21 = ((l.v10 as i64) as u64);
            l.v23 = (sub_153e4a0(&[]) as u64);
            l.v10 = ((l.v21 as i64) as u64);
            l.v9 = l.a1;
            l.v24 = (((l.a4 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if (((l.a4 as i64).wrapping_shr((1_i64 as u32))) <= (l.v23 as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v24 = ((l.v23 as i64) as u64);
            return Some(4);
        }
        4 => {
            let _ = ((l.v67.wrapping_add(0_i64)), (l.v24 as i64));
            l.v52 = ((l.v10 as i64) as u64);
            l.v25 = (((l.a7 as i64).wrapping_sub((l.v10 as i64))) as u64);
            return Some(if ((l.a7 as i64) >= (l.v10 as i64)) { 5 } else { 7 });
        }
        5 => {
            return Some(13);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(51);
        }
        8 => {
            return Some(if ((l.a4 as i64) == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(53);
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = ((l.v67.wrapping_add(0_i64)), ((l.a4 as i64).wrapping_shr((1_i64 as u32))));
            l.v52 = ((l.v10 as i64) as u64);
            l.v25 = (((l.a7 as i64).wrapping_sub((l.v10 as i64))) as u64);
            return Some(if ((l.a7 as i64) >= (l.v10 as i64)) { 12 } else { 50 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v26 = ((l.a8.wrapping_add(2_i64)) as u64);
            l.v27 = ((if ((l.v26 as i64) < (l.v10 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v28 = (((l.v26 as i64).wrapping_sub((l.v10 as i64))) as u64);
            return Some(if ((l.v27 as i64) != 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_172620(&[0_i64, 30_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            l.v29 = l.a8;
            l.v30 = (l.a8.wrapping_add(1_i64));
            let _ = ((l.v55 as i64), (l.v51 as i64));
            let _ = (((l.v55 as i64).wrapping_add(1_i64)), (l.v52 as i64));
            let _ = ((l.v56.wrapping_add(0_i64)), l.v67);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v56.wrapping_add(1_i64)), (l.a6.wrapping_add((32_i64.wrapping_mul((l.v10 as i64))))));
            let _ = ((l.v56.wrapping_add(2_i64)), (l.v25 as i64));
            l.v57 = l.v29;
            l.v58 = (l.v30.wrapping_add((8_i64.wrapping_mul((l.v10 as i64)))));
            l.v59 = ((l.v28 as i64) as u64);
            l.v60 = (l.v52 as i64);
            l.v61 = l.v67;
            l.v62 = l.a6;
            l.v63 = ((l.v10 as i64) as u64);
            l.v64 = l.v29;
            l.v65 = l.v30;
            l.v66 = ((l.v10 as i64) as u64);
            l.v31 = (__readfsqword(&[4294967160_i64]) as u64);
            return Some(if ((l.v31 as i64) != 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(32);
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = ((l.v43 as i64), 0_i64);
            return Some(if (0_i64 != 0_i64) { 19 } else { 23 });
        }
        19 => {
            l.v53 = (l.v43 as i64);
            l.v54 = l.v53;
            let _ = sub_225270(&[0_i64, 0_i64, l.v54, 0_i64, 0_i64]);
            l.v32 = ((l.v43 as i64) as i128);
            return Some(if ((l.v43 as i64) == -1_i64) { 20 } else { 22 });
        }
        20 => {
            l.v33 = ((l.v43 as i64).wrapping_add(1_i64));
            return Some(29);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(24);
        }
        23 => {
            l.v32 = ((l.v43 as i64) as i128);
            return Some(24);
        }
        24 => {
            return Some(if (0_i64 == 0_i64) { 25 } else { 26 });
        }
        25 => {
            l.v43 = ((l.v32 as i64) as i128);
            let _ = sub_172770(&[0_i64, 48_i64, (l.v43 as i64), 0_i64, 0_i64]);
            return Some(26);
        }
        26 => {
            l.v33 = 0_i64;
            return Some(if (((l.v32 as i64) >= 2_i64) && ((((BYTE8(&[(l.v32 as i64)]) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((BYTE8(&[(l.v32 as i64)]) & 3_i64) != 0_i64))) { 27 } else { 28 });
        }
        27 => {
            let _ = (((l.v32 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v37 = l.v33;
            l.v31 = (__readfsqword(&[4294967160_i64]) as u64);
            return Some(if ((l.v31 as i64) != 0_i64) { 30 } else { 35 });
        }
        30 => {
            return Some(if (((l.v31 as i64).wrapping_add(272_i64)) == l.v37) { 31 } else { 34 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = sub_983a00(&[(l.v43 as i64), (l.v55 as i64), (l.v31 as i64), 0_i64]);
            return Some(37);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = sub_195540(&[(l.v43 as i64), (l.v37.wrapping_add(128_i64)), (l.v31 as i64), (l.v55 as i64)]);
            return Some(36);
        }
        35 => {
            let _ = sub_1952f0(&[(l.v43 as i64), (l.v37.wrapping_add(128_i64)), (l.v55 as i64)]);
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.result = ((l.v43 as i64).wrapping_add(1_i64));
            l.v38 = (l.ptr.wrapping_add(0_i64));
            l.v39 = (l.ptr.wrapping_add(1_i64));
            l.v40 = l.v45;
            return Some(if (((l.v43 as i64).wrapping_add((8_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))))) == (l.ptr.wrapping_add(1_i64))) { 38 } else { 39 });
        }
        38 => {
            l.result = ((l.ptr.wrapping_add(2_i64)).wrapping_add(((l.v43 as i64).wrapping_add(1_i64))));
            l.v42 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v45));
            let _ = (l.v9, (l.v43 as i64));
            let _ = ((l.v9.wrapping_add(1_i64)), l.result);
            let _ = ((l.v9.wrapping_add(2_i64)), l.v42);
            return Some(48);
        }
        39 => {
            let _ = (l.v9, (l.v43 as i64));
            let _ = ((l.v9.wrapping_add(2_i64)), l.v38);
            return Some(if (l.v40 != 0_i64) { 40 } else { 47 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x9764f0 | source=crates/kr-assets/src/loaders/gltf.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9764f0_part1(l: &mut Locals9764F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f6b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_903f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.i = 0_i64;
            return Some(41);
        }
        41 => {
            return Some(if (l.i != l.v40) { 42 } else { 46 });
        }
        42 => {
            l.result = (l.v39.wrapping_add(l.i));
            return Some(if ((l.result != 0_i64) && (_InterlockedDecrement64(&[l.result]) == 0_i64)) { 44 } else { 45 });
        }
        43 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(41);
        }
        44 => {
            l.result = sub_903f50(&[(l.v39.wrapping_add(l.i))]);
            return Some(45);
        }
        45 => {
            return Some(41);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l._ret = l.result;
            return None;
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = sub_1724b0(&[48790790_i64, 19_i64, 0_i64]);
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v49 = l.a1;
            l.v46 = (l.a8.wrapping_add(1_i64));
            l.v47 = (l.a8.wrapping_add(2_i64));
            l.v50 = (32_i64.wrapping_mul((l.a7 as i64)));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v48 = (l.a6.wrapping_add((32_i64.wrapping_mul((l.a7 as i64)))));
            l.v11 = 0_i64;
            l.v12 = 0_i64;
            l.v13 = (32_i64.wrapping_mul((l.a7 as i64)));
            return Some(if ((32_i64.wrapping_mul((l.a7 as i64))) == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(91);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if true { 58 } else { 84 });
        }
        58 => {
            l.v14 = (l.a6.wrapping_add(l.v11));
            return Some(if (l.v14 == -1_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(84);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v15 = (l.a6.wrapping_add((l.v11.wrapping_add(8_i64))));
            l.v16 = (l.a6.wrapping_add((l.v11.wrapping_add(16_i64))));
            return Some(if (l.v16 != 0_i64) { 62 } else { 74 });
        }
        62 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = sub_8f6b20(&[(l.v43 as i64), (l.a6.wrapping_add((l.v11.wrapping_add(8_i64)))), l.v16, (l.a6.wrapping_add((l.v11.wrapping_add(24_i64))))]);
            return Some(if ((l.v43 as i64) != -1_i64) { 63 } else { 71 });
        }
        63 => {
            let _ = qmemcpy(&[l.v56, l.ptr, 0_i64]);
            l.v55 = ((l.v43 as i64) as i128);
            l.v17 = malloc(&[56_i64]);
            return Some(if (l.v17 == 0_i64) { 64 } else { 65 });
        }
        64 => {
            let _ = sub_16c986(&[8_i64, 56_i64]);
            return Some(65);
        }
        65 => {
            l.v18 = l.v17;
            let _ = (l.v17, 1_i64);
            let _ = ((l.v17.wrapping_add(1_i64)), 1_i64);
            l.v19 = (l.v56 as i128);
            let _ = ((l.v17.wrapping_add(1_i64)), (l.v55 as i64));
            let _ = ((l.v17.wrapping_add(2_i64)), (l.v19 as i64));
            let _ = ((l.v17.wrapping_add(6_i64)), (l.v56.wrapping_add(2_i64)));
            return Some(if (l.v14 == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(78);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = free(&[l.v15]);
            return Some(78);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if (((l.v43 as i64).wrapping_add(1_i64)) != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = free(&[(l.ptr.wrapping_add(0_i64))]);
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v18 = 0_i64;
            return Some(if (l.v14 != 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(69);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(if (l.v47 == l.v12) { 79 } else { 80 });
        }
        79 => {
            let _ = sub_1724b0(&[0_i64, 69_i64, 0_i64]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x9764f0 | source=crates/kr-assets/src/loaders/gltf.rs:? | blocks=80..93
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9764f0_part2(l: &mut Locals9764F0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            let _ = ((l.v46.wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v18);
            l.v11 = (l.v11 as i64).wrapping_add(32_i64);
            l.v13 = (l.v50.wrapping_sub(l.v11));
            return Some(if (l.v50 == l.v11) { 81 } else { 83 });
        }
        81 => {
            return Some(91);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(57);
        }
        84 => {
            return Some(if (l.v48 != (l.a6.wrapping_add((l.v11.wrapping_add(32_i64))))) { 85 } else { 90 });
        }
        85 => {
            l.v34 = (l.v11.wrapping_add((l.a6.wrapping_add(40_i64))));
            l.v35 = (((l.v13.wrapping_sub(32_i64)).wrapping_shr((5_i64 as u32))) as u64);
            return Some(86);
        }
        86 => {
            return Some(if ((l.v34.wrapping_sub(1_i64)) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v34 = (l.v34 as i64).wrapping_add(4_i64);
            l.v35 = (l.v35 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v35 as i64) != 0_i64) { 86 } else { 89 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.result = l.v49;
            let _ = (l.v49, l.v46);
            let _ = ((l.result.wrapping_add(1_i64)), l.v47);
            let _ = ((l.result.wrapping_add(2_i64)), l.v12);
            l._ret = l.result;
            return None;
        }
        92 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9764f0 | size=1339B | source=crates/kr-assets/src/loaders/gltf.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9764f0(mut a1: i64, mut a2: u64, mut a3: i8, mut a4: u64, mut a5: u64, mut a6: i64, mut a7: u64, mut a8: i64) -> i64 {
    let mut l = Locals9764F0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        i: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i128,
        v21: 0_u64,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_u64,
        v27: false,
        v28: 0_u64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v42: 0_i64,
        v43: 0_i128,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9764f0_part0(&mut l, _pc),
            1 => sub_9764f0_part1(&mut l, _pc),
            2 => sub_9764f0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
