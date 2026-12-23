// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/delivery.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=1051 | chunks=27
#[allow(dead_code)]
struct Locals1051290 {
    a1: i64,
    a2: i64,
    a3: i64,
    i: i64,
    j: u64,
    ptr: i64,
    s: i64,
    s1: i128,
    si128: i128,
    size: u64,
    sizea: u64,
    sizeb: u64,
    sizec: u64,
    sized: u64,
    sizee: u64,
    src: i64,
    srca: i64,
    srcb: i64,
    srcc: i64,
    srcd: i64,
    srce: i64,
    srcf: i64,
    srcg: i64,
    srch: i32,
    srci: i64,
    srcj: i64,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: i8,
    v105: i64,
    v106: i64,
    v107: i128,
    v108: f64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i32,
    v112: i64,
    v113: i64,
    v114: u64,
    v115: i64,
    v116: i128,
    v119: u64,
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
    v132: i64,
    v133: i8,
    v134: i64,
    v135: i64,
    v136: i8,
    v137: i64,
    v138: i64,
    v139: u64,
    v14: u64,
    v140: i64,
    v142: i128,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: u64,
    v148: u64,
    v149: i64,
    v15: u64,
    v150: bool,
    v151: i64,
    v152: i32,
    v153: i32,
    v154: i8,
    v155: i32,
    v156: i64,
    v157: u64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v162: u64,
    v163: i64,
    v164: i64,
    v165: u64,
    v166: i128,
    v167: i128,
    v168: u64,
    v169: i64,
    v17: i32,
    v170: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i8,
    v177: u64,
    v178: i64,
    v179: i64,
    v18: i8,
    v180: i128,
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
    v197: u64,
    v198: u64,
    v199: i64,
    v20: i64,
    v200: i32,
    v201: i8,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: u64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: u64,
    v214: u64,
    v215: i64,
    v216: i32,
    v217: i8,
    v218: i64,
    v219: i64,
    v22: u64,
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
    v230: u64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i32,
    v240: i64,
    v241: i64,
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
    v255: u64,
    v256: i64,
    v257: u64,
    v258: u64,
    v259: i64,
    v26: u64,
    v260: i64,
    v261: u64,
    v262: u64,
    v263: i64,
    v264: u64,
    v265: i64,
    v266: i64,
    v267: u64,
    v268: i64,
    v269: i64,
    v27: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: u64,
    v28: i64,
    v280: u64,
    v281: i64,
    v282: i32,
    v283: i8,
    v284: bool,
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
    v294: u32,
    v295: bool,
    v296: bool,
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
    v308: u128,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: u64,
    v318: i64,
    v319: u128,
    v32: u64,
    v320: bool,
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
    v336: i64,
    v337: i128,
    v338: i64,
    v34: i64,
    v35: i32,
    v350: u64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i8,
    v355: i64,
    v356: i64,
    v357: i8,
    v358: i64,
    v36: i8,
    v366: i64,
    v368: i8,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i128,
    v374: i64,
    v375: i128,
    v376: i128,
    v377: i64,
    v378: i8,
    v379: i64,
    v38: u64,
    v380: i64,
    v381: i64,
    v382: i64,
    v384: i64,
    v386: u64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i8,
    v391: i128,
    v392: i64,
    v393: i64,
    v395: u64,
    v396: i64,
    v398: i32,
    v399: i64,
    v40: i64,
    v400: i128,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v41: u64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u64,
    v47: i32,
    v48: i8,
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
    v59: u64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i8,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v78: i8,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: i64,
    v87: i64,
    v88: u64,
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
}

// split-helper 1/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part0(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6c830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            // _BOOL8 v220;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i v394;
            l.v388 = l.a2;
            l.v393 = l.a1;
            l.v7 = sub_e6c830(&[0_i64]);
            return Some(if (l.v7 == 0_i64) { 1 } else { 657 });
        }
        1 => {
            return Some(if (l.a3 != 5_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(512);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v8 = (l.a3.wrapping_add(8_i64));
            return Some(if (l.v8 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(512);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.srca = (l.a3.wrapping_add(16_i64));
            l.v5 = 7_i64;
            return Some(8);
        }
        8 => {
            return Some(if true { 9 } else { 656 });
        }
        9 => {
            l.v19 = (l.v8.wrapping_add(360_i64));
            l.size = (l.v8 as u64);
            l.v351 = (l.v8.wrapping_add(626_i64));
            l.v8 = (8_i64.wrapping_mul(l.v351));
            let _ = (0_i64, (3_i64.wrapping_mul(l.v8)));
            l.v20 = -1_i64;
            return Some(10);
        }
        10 => {
            return Some(if (0_i64 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            l.v20 = l.v351;
            return Some(652);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v3 = (l.v19.wrapping_add(24_i64));
            l.v21 = ((l.v19.wrapping_add(16_i64)) as u64);
            l.v22 = (((l.v21 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v21 as i64) >= 7_i64) { 14 } else { 15 });
        }
        14 => {
            l.v21 = (7_i64 as u64);
            return Some(15);
        }
        15 => {
            l.v23 = ((l.v22 as i64).wrapping_neg());
            l.v24 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v24 as i64) != 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v23 = (l.v24 as i64);
            return Some(17);
        }
        17 => {
            l.v8 = (((((l.v8 as i64) >> 8) << 8) | ((((if (l.v23 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v23 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, 24_i64);
            l.v19 = l.v3;
            return Some(if (l.v8 == 1_i64) { 10 } else { 18 });
        }
        18 => {
            l.v7 = l.v8;
            return Some(if (l.v8 == 0_i64) { 19 } else { 651 });
        }
        19 => {
            l.v37 = (32_i64.wrapping_mul(l.v20));
            l.v8 = (l.size as i64);
            return Some(if (((l.size as i64).wrapping_add(l.v37)) != 5_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(512);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v38 = ((l.v37.wrapping_add((l.size as i64))) as u64);
            l.v387 = (((((l.v387 as i64) >> 32) << 32) | ((2_i64 as u32) as i64)));
            l.v380 = -1_i64;
            let _ = ((l.v382.wrapping_add(0_i64)), -1_i64);
            l.v384 = -1_i64;
            let _ = (((((l.v387 as u64) >> 32) as u16) as i64), 1_i64);
            l.v391 = (_mm_unpacklo_epi64(&[0_i64, 0_i64]) as i128);
            l.v39 = 0_i64;
            l.size = ((l.size as i64).wrapping_add(l.v37) as u64);
            return Some(23);
        }
        23 => {
            return Some(if (2_i64 != 0_i64) { 24 } else { 649 });
        }
        24 => {
            l.v40 = (0_i64.wrapping_add(l.v39));
            let _ = ((l.v371.wrapping_add(0_i64)), l.v39);
            l.v41 = ((0_i64.wrapping_add(l.v39)) as u64);
            let _ = ((l.v403.wrapping_add(0_i64)), l.v40);
            let _ = ((l.v403.wrapping_add(1_i64)), (l.v41 as i64));
            l.v42 = ((l.v38 as i64).wrapping_add(8_i64));
            return Some(if (l.v42 == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(502);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.s = (((((l.s as i64) >> 8) << 8) | ((((l.v371.wrapping_add(0_i64)).wrapping_add((0_i64.wrapping_add(16_i64)))) as u8) as i64)));
            l.v369 = l.s;
            l.v353 = ((l.size as i64).wrapping_add(16_i64));
            return Some(28);
        }
        28 => {
            return Some(if true { 29 } else { 49 });
        }
        29 => {
            l.v43 = (l.v42.wrapping_add(180_i64));
            l.srcc = l.v42;
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v42.wrapping_add(313_i64)));
            let _ = (0_i64, (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v366.wrapping_add(0_i64)) as u32) as i64))))));
            l.v44 = -1_i64;
            return Some(30);
        }
        30 => {
            return Some(if (0_i64 == 0_i64) { 31 } else { 36 });
        }
        31 => {
            l.v44 = (l.v366.wrapping_add(0_i64));
            l.v49 = l.srcc;
            l.v50 = (l.v353.wrapping_sub(1_i64));
            return Some(if (l.v353 == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(502);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(48);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v45 = (l.v43.wrapping_add(12_i64));
            l.v46 = ((l.v43.wrapping_add(2_i64)) as u64);
            l.v5 = ((l.v41 as i64).wrapping_sub((l.v46 as i64)));
            return Some(if ((l.v41 as i64) < (l.v46 as i64)) { 37 } else { 38 });
        }
        37 => {
            l.v46 = ((l.v41 as i64) as u64);
            return Some(38);
        }
        38 => {
            l.v47 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v43.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v47 as i64) != 0_i64) { 39 } else { 40 });
        }
        39 => {
            l.v5 = (l.v47 as i64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part1(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v48 = (((if (l.v5 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v5 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v44 = (l.v44 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, 24_i64);
            l.v43 = l.v45;
            return Some(if ((l.v48 as i64) == 1_i64) { 30 } else { 41 });
        }
        41 => {
            return Some(if ((l.v48 as i64) == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(49);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v49 = l.srcc;
            l.v50 = (l.v353.wrapping_sub(1_i64));
            return Some(if (l.v353 == 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(502);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v353 = l.v50;
            l.v42 = (l.v49.wrapping_add(((4_i64.wrapping_mul(l.v44)).wrapping_add(316_i64))));
            return Some(28);
        }
        49 => {
            l.v51 = (16_i64.wrapping_mul(l.v44));
            return Some(if ((((l.srcc.wrapping_add(l.v51)) as u8) as i64) != 3_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(502);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v52 = (l.srcc.wrapping_add((l.v51.wrapping_add(8_i64))));
            l.v53 = (l.srcc.wrapping_add((l.v51.wrapping_add(12_i64))));
            let _ = sub_a05910(&[0_i64, 0_i64]);
            return Some(if (l.v54 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(502);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = sub_e94500(&[0_i64, 0_i64, 0_i64]);
            l.v55 = (l.v374.wrapping_add(0_i64));
            l.v56 = (0_i64.wrapping_add(1_i64));
            l.v57 = (l.v374.wrapping_add(1_i64));
            return Some(if ((l.v374.wrapping_add(0_i64)) == -1_i64) { 56 } else { 57 });
        }
        56 => {
            l.v57 = (0_i64.wrapping_add(1_i64));
            return Some(57);
        }
        57 => {
            l.v58 = ((l.v375 as i64).wrapping_add(0_i64));
            return Some(if ((l.v374.wrapping_add(0_i64)) == -1_i64) { 58 } else { 59 });
        }
        58 => {
            l.v58 = 0_i64;
            return Some(59);
        }
        59 => {
            let _ = ((l.v374.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v374.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((0_i64 as u8) as i64), 1_i64);
            l.v59 = (0_i64 as u64);
            return Some(if (l.v58 != 0_i64) { 60 } else { 70 });
        }
        60 => {
            let _ = (0_i64, l.v57);
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v57 = 0_i64;
            l.v76 = (l.v374.wrapping_add(0_i64));
            l.v59 = (((l.v375 as i64).wrapping_add(0_i64)) as u64);
            l.i = 0_i64;
            return Some(61);
        }
        61 => {
            return Some(if (l.i != l.v58) { 62 } else { 66 });
        }
        62 => {
            l.v78 = ((l.v57.wrapping_add(l.i)) as i8);
            return Some(if ((l.v59 as i64) == l.v76) { 64 } else { 65 });
        }
        63 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(61);
        }
        64 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v57 = 0_i64;
            l.v76 = (l.v374.wrapping_add(0_i64));
            return Some(65);
        }
        65 => {
            l.v79 = (l.v374.wrapping_add(1_i64));
            let _ = (((l.v374.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v78 as i64) & 127_i64));
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), (l.v59 as i64));
            return Some(61);
        }
        66 => {
            l.v56 = l.v79;
            let _ = (((0_i64 as u8) as i64), (if (l.v76 == 0_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v55 > 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = free(&[0_i64]);
            return Some(69);
        }
        69 => {
            return Some(74);
        }
        70 => {
            return Some(if (l.v55 > 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(68);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = sub_a05910(&[0_i64, 0_i64]);
            l.v5 = l.v369;
            return Some(if (l.v60 == 0_i64) { 75 } else { 80 });
        }
        75 => {
            return Some(if (0_i64 != 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(502);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(618);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part2(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.srcd = l.v56;
            l.v61 = (0_i64.wrapping_add(l.v369));
            l.v62 = (((((l.v59 as i64) as u64) >> 24) as u8) as i64);
            l.v63 = (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul((l.v62 ^ (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul((l.v61 ^ -3750763034362895579_i64))) ^ (l.v61.wrapping_add(1_i64))))) ^ (l.v61.wrapping_add(2_i64))))) ^ (l.v61.wrapping_add(3_i64))))) ^ (l.v61.wrapping_add(4_i64))))) ^ (l.v61.wrapping_add(5_i64))))) ^ (l.v59 as i64)))) ^ (((((l.v59 as i64) as u64) >> 8) as u8) as i64)))) ^ (((((l.v59 as i64) as u64) >> 16) as u8) as i64))))))) ^ (((((l.v59 as i64) as u64) >> 32) as u8) as i64))));
            l.v64 = (1099511628211_i64.wrapping_mul((l.v63 ^ (((((l.v59 as i64) as u64) >> 40) as u8) as i64))));
            l.v65 = (1099511628211_i64.wrapping_mul(((((((l.v59 as i64) as u64) >> 8) as u8) as i64) ^ (1099511628211_i64.wrapping_mul((l.v64 ^ (((((l.v59 as i64) as u64) >> 48) as u8) as i64)))))));
            l.v354 = (0_i64 as i8);
            return Some(if ((l.v59 as i64) != 0_i64) { 81 } else { 132 });
        }
        81 => {
            l.v64 = ((l.v59 as i64) & 7_i64);
            l.v66 = l.v56;
            let _ = (0_i64, (l.v374.wrapping_add(1_i64)));
            return Some(82);
        }
        82 => {
            return Some(if (l.v64 != 0_i64) { 83 } else { 85 });
        }
        83 => {
            l.v63 = 0_i64;
            l.v65 = (1099511628211_i64.wrapping_mul((l.v63 ^ l.v65)));
            return Some(82);
        }
        84 => {
            l.v64 = (l.v64 as i64).wrapping_sub(1_i64) as i64;
            return Some(82);
        }
        85 => {
            return Some(if ((l.v59 as i64) >= 8_i64) { 86 } else { 89 });
        }
        86 => {
            l.v64 = (l.v56.wrapping_add((l.v59 as i64)));
            return Some(87);
        }
        87 => {
            l.v63 = (1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul(((1099511628211_i64.wrapping_mul((l.v65 ^ l.v66))) ^ (l.v66.wrapping_add(1_i64))))) ^ (l.v66.wrapping_add(2_i64))))) ^ (l.v66.wrapping_add(3_i64))))) ^ (l.v66.wrapping_add(4_i64))))) ^ (l.v66.wrapping_add(5_i64))))) ^ (l.v66.wrapping_add(6_i64)))));
            l.v67 = (l.v66.wrapping_add(7_i64));
            l.v66 = (l.v66 as i64).wrapping_add(8_i64);
            l.v65 = (1099511628211_i64.wrapping_mul((l.v63 ^ l.v67)));
            return Some(if (l.v66 != l.v64) { 87 } else { 88 });
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(if (l.v65 <= -1066341922555433811_i64) { 90 } else { 131 });
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(if (l.v65 <= -4930348830167075041_i64) { 92 } else { 108 });
        }
        92 => {
            return Some(if (l.v65 > -6387177295371192469_i64) { 93 } else { 100 });
        }
        93 => {
            return Some(if (l.v65 == -6387177295371192468_i64) { 94 } else { 96 });
        }
        94 => {
            l.v68 = (8362416248014471003_i64 as u64);
            return Some(123);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if (l.v65 == -5589686534705420221_i64) { 97 } else { 99 });
        }
        97 => {
            l.v68 = (-8348405003985512829_i64 as u64);
            return Some(123);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(107);
        }
        100 => {
            return Some(if (l.v65 == -9211446175966451217_i64) { 101 } else { 103 });
        }
        101 => {
            l.v68 = (9221454334271036848_i64 as u64);
            return Some(123);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if (l.v65 == -7565658916024444074_i64) { 104 } else { 106 });
        }
        104 => {
            l.v68 = (-4640183791482842995_i64 as u64);
            return Some(123);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(129);
        }
        108 => {
            return Some(if (l.v65 <= -3791513405266917962_i64) { 109 } else { 116 });
        }
        109 => {
            return Some(if (l.v65 == -4930348830167075040_i64) { 110 } else { 112 });
        }
        110 => {
            l.v68 = (-3247473311221979967_i64 as u64);
            return Some(123);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if (l.v65 == -4478616047726871518_i64) { 113 } else { 115 });
        }
        113 => {
            l.v68 = (-8258504056306258962_i64 as u64);
            return Some(123);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(128);
        }
        116 => {
            return Some(match l.v65 {
                -3791513405266917961_i64 => 118, /* unrecovered variant at 0x1051290 */
                -2192977485043978795_i64 => 120, /* unrecovered variant at 0x1051290 */
                -1397779831898431197_i64 => 122, /* unrecovered variant at 0x1051290 */
                _ => 125, /* unrecovered default arm at 0x1051290 */
            });
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v68 = (-2273842022242175449_i64 as u64);
            return Some(123);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part3(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v68 = (576179889172831421_i64 as u64);
            return Some(123);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v68 = (-8650989387138817325_i64 as u64);
            return Some(123);
        }
        123 => {
            let _ = ((l.v389.wrapping_add(0_i64)), (l.v68 as i64));
            let _ = (l.v374, _mm_load_si128(&[(l.v391 as i64)]));
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), l.v389);
            let _ = (((l.v375 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v69 = ((l.v354 as i64) as i8);
            return Some(490);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(127);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(174);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(136);
        }
        132 => {
            let _ = (0_i64, (l.v374.wrapping_add(1_i64)));
            return Some(if (l.v65 <= -1066341922555433811_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(91);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if (l.v65 <= 4367160299457884664_i64) { 137 } else { 153 });
        }
        137 => {
            return Some(if (l.v65 > 3634870374338087852_i64) { 138 } else { 145 });
        }
        138 => {
            return Some(if (l.v65 == 3634870374338087853_i64) { 139 } else { 141 });
        }
        139 => {
            l.v68 = (3547660579099565409_i64 as u64);
            return Some(123);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(if (l.v65 == 4317359388016537750_i64) { 142 } else { 144 });
        }
        142 => {
            l.v68 = (-2014298384973775680_i64 as u64);
            return Some(123);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(152);
        }
        145 => {
            return Some(if (l.v65 == -1066341922555433810_i64) { 146 } else { 148 });
        }
        146 => {
            l.v68 = (-4021806918242913017_i64 as u64);
            return Some(123);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if (l.v65 == 1186489234505006137_i64) { 149 } else { 151 });
        }
        149 => {
            l.v68 = (7945277252697635770_i64 as u64);
            return Some(123);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(173);
        }
        153 => {
            return Some(if (l.v65 <= 5224698645458400089_i64) { 154 } else { 161 });
        }
        154 => {
            l.v68 = (-3538467840663803193_i64 as u64);
            l.v64 = 4367160299457884665_i64;
            return Some(if (l.v65 == 4367160299457884665_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(123);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if (l.v65 == 4570219853541579447_i64) { 158 } else { 160 });
        }
        158 => {
            l.v68 = (8997507515427986579_i64 as u64);
            return Some(123);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part4(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1c1e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(172);
        }
        161 => {
            return Some(match l.v65 {
                5224698645458400090_i64 => 163, /* unrecovered variant at 0x1051290 */
                8622445008222755982_i64 => 165, /* unrecovered variant at 0x1051290 */
                9077997609913081485_i64 => 167, /* unrecovered variant at 0x1051290 */
                _ => 169, /* unrecovered default arm at 0x1051290 */
            });
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v68 = (-2330911643863255417_i64 as u64);
            return Some(123);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v68 = (4317119545737473579_i64 as u64);
            return Some(123);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v68 = (2583171823158788478_i64 as u64);
            return Some(123);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(171);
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
            return Some(if (((l.v59 as i64).wrapping_add(8_i64)) < 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(176);
        }
        176 => {
            l.v72 = malloc(&[(0_i64.wrapping_add(8_i64))]);
            return Some(if (l.v72 == 0_i64) { 177 } else { 179 });
        }
        177 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(256);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = ((l.v374.wrapping_add(0_i64)), ((l.v59 as i64).wrapping_add(8_i64)));
            let _ = ((l.v374.wrapping_add(1_i64)), l.v72);
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), 0_i64);
            l.v73 = (0_i64.wrapping_add(l.v5));
            let _ = ((l.v72.wrapping_add(2_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(l.v73)));
            let _ = (l.v72, (0_i64.wrapping_add(l.v73)));
            let _ = ((l.v72.wrapping_add(6_i64)), 0_i64);
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), 7_i64);
            return Some(if ((l.v59 as i64) > ((l.v374.wrapping_add(0_i64)).wrapping_sub(7_i64))) { 180 } else { 181 });
        }
        180 => {
            let _ = sub_1c1e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v374.wrapping_add(0_i64)));
            l.v74 = ((l.v375 as i64).wrapping_add(0_i64));
            return Some(185);
        }
        181 => {
            l.v74 = 7_i64;
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v374.wrapping_add(0_i64)));
            return Some(if ((l.v59 as i64) == 0_i64) { 182 } else { 184 });
        }
        182 => {
            l.v75 = (l.v374.wrapping_add(1_i64));
            return Some(186);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v75 = (l.v374.wrapping_add(1_i64));
            let _ = memcpy(&[((0_i64.wrapping_add(1_i64)).wrapping_add(l.v74)), 0_i64, 0_i64]);
            return Some(186);
        }
        186 => {
            let _ = sub_1c2ad0(&[0_i64, 0_i64, (0_i64.wrapping_add(l.v74))]);
            return Some(if ((l.v366.wrapping_add(0_i64)) != 0_i64) { 187 } else { 188 });
        }
        187 => {
            let _ = free(&[0_i64]);
            return Some(188);
        }
        188 => {
            l.v84 = 1_i64;
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 189 } else { 257 });
        }
        189 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) == 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(261);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v152 = ((((((l.v152 as i64) >> 8) << 8) | ((sub_220540(&[]) as u8) as i64))) as i32);
            l.v84 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 194 } else { 199 });
        }
        194 => {
            return Some(if ((l.v152 as i64) == 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(271);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(268);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v111 = ((l.v152 as i64) as i32);
            l.v111 = ((((((l.v111 as i64) >> 8) << 8) | ((((l.v152 as i64) ^ 1_i64) as u8) as i64))) as i32);
            l.v112 = 0_i64;
            l.v113 = -2_i64;
            return Some(if (0_i64 == 0_i64) { 200 } else { 225 });
        }
        _ => None,
    }
}

// split-helper 6/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part5(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ce70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e2f220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(if ((l.v111 as i64) == 0_i64) { 202 } else { 205 });
        }
        202 => {
            l.v84 = 9223372036854775807_i64;
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64))) { 203 } else { 204 });
        }
        203 => {
            let _ = (0_i64, 1_i64);
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 206 } else { 210 });
        }
        206 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(if (l.v113 != -1_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(212);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(218);
        }
        210 => {
            return Some(if (l.v113 != -1_i64) { 211 } else { 217 });
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = (0_i64, (l.v374.wrapping_add(1_i64)));
            l.v56 = l.srcd;
            return Some(if (l.v113 != -2_i64) { 213 } else { 215 });
        }
        213 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v113);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v366.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v112);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            l.v154 = (1_i64 as i8);
            l.v5 = l.v369;
            return Some(482);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(274);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = ((l.v389.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v389.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v389.wrapping_add(2_i64)), 0_i64);
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), 1610612768_i64);
            let _ = ((l.v374.wrapping_add(0_i64)), l.v389);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_34ce70(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(16_i64)), 0_i64]) != 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(971);
        }
        220 => {
            return Some(221);
        }
        221 => {
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), (l.v389.wrapping_add(2_i64)));
            let _ = (l.v372, l.v389);
            return Some(if (_InterlockedDecrement64(&[(l.v366.wrapping_add(0_i64))]) == 0_i64) { 222 } else { 223 });
        }
        222 => {
            let _ = sub_a50490(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(223);
        }
        223 => {
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.v373 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), _mm_load_si128(&[l.v372]));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v154 = (0_i64 as i8);
            l.v5 = l.v369;
            l.v56 = l.srcd;
            return Some(482);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(201);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v370 = (((((l.v370 as i64) >> 32) << 32) | (((l.v111 as i64) as u32) as i64)));
            l.v114 = (sub_e2f220(&[0_i64, 0_i64, 0_i64]) as u64);
            l.v84 = ((l.v114 as i64).wrapping_shr((57_i64 as u32)));
            l.v115 = (0_i64.wrapping_add(1_i64));
            l.v116 = (_mm_cvtsi32_si128(&[((l.v114 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v116 as i64), (l.v116 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v379 = 0_i64;
            let _ = (l.v392, (l.si128 as i64));
            return Some(230);
        }
        230 => {
            return Some(if true { 231 } else { 239 });
        }
        231 => {
            let _ = (0_i64, (l.v115 & (l.v114 as i64)));
            l.v119 = (0_i64 as u64);
            let _ = (l.v366, _mm_loadu_si128(&[(l.v112.wrapping_add(0_i64))]));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[l.v366, (l.si128 as i64)])]));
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
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[l.v366]), -1_i64])]) != 0_i64) { 236 } else { 238 });
        }
        236 => {
            l.v113 = -2_i64;
            return Some(253);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v114 = ((l.v379.wrapping_add(((l.v119 as i64).wrapping_add(16_i64)))) as u64);
            l.v84 = (l.v379.wrapping_add(16_i64));
            l.v379 = (l.v379 as i64).wrapping_add(16_i64);
            l.si128 = (_mm_load_si128(&[l.v392]) as i128);
            return Some(230);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part6(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if true { 241 } else { 248 });
        }
        241 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v120 = (-48_i64.wrapping_mul((l.v115 & ((l.v119 as i64).wrapping_add(0_i64)))));
            return Some(if (bcmp(&[(l.s1 as i64), (0_i64.wrapping_add(((-48_i64.wrapping_mul((l.v115 & ((l.v119 as i64).wrapping_add(0_i64))))).wrapping_sub(48_i64)))), 0_i64]) == 0_i64) { 242 } else { 244 });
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
            l.v149 = (l.v112.wrapping_add(l.v120));
            l.v150 = (__OFSUB__(&[(l.v149.wrapping_sub(3_i64)), -1_i64]) != 0_i64);
            return Some(if ((l.v149.wrapping_sub(3_i64)) != -1_i64) { 249 } else { 251 });
        }
        249 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (0_i64, [(l.v149.wrapping_sub(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.v149.wrapping_sub(1_i64))]); 0_i64 })]);
            l.v113 = (l.v374.wrapping_add(0_i64));
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v374.wrapping_add(1_i64)));
            l.v112 = ((l.v375 as i64).wrapping_add(0_i64));
            return Some(253);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v151 = _InterlockedIncrement64(&[(l.v149.wrapping_sub(2_i64))]);
            return Some(if (!((((if (l.v151 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v150 as i64)) | (if (l.v151 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 252 } else { 255 });
        }
        252 => {
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v149.wrapping_sub(2_i64)));
            l.v112 = (l.v149.wrapping_sub(1_i64));
            l.v113 = -1_i64;
            return Some(253);
        }
        253 => {
            l.v111 = ((((((l.v111 as i64) >> 8) << 8) | ((l.v370 as u8) as i64))) as i32);
            return Some(201);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            let _ = BUG(&[]);
            return Some(257);
        }
        257 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(193);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(if (0_i64 == 0_i64) { 262 } else { 267 });
        }
        262 => {
            l.v111 = (0_i64 as i32);
            l.v112 = 0_i64;
            l.v113 = -2_i64;
            return Some(if (0_i64 == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(201);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(226);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v84 = 9223372036854775807_i64;
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64))) { 269 } else { 270 });
        }
        269 => {
            let _ = (0_i64, 1_i64);
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 272 } else { 273 });
        }
        272 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v378 = (l.s as i8);
            let _ = ((l.v400 as i64), l.v56);
            let _ = (((l.v400 as i64).wrapping_add(1_i64)), (l.v59 as i64));
            l.v401 = (l.v378 as i64);
            l.v85 = (__readfsqword(&[4294967216_i64]) as u64);
            return Some(if ((l.v85 as i64) <= 2_i64) { 275 } else { 286 });
        }
        275 => {
            return Some(if ((l.v85 as i64) == 2_i64) { 276 } else { 284 });
        }
        276 => {
            l.v88 = (__readfsqword(&[4294967224_i64]) as u64);
            return Some(if ((l.v88 as i64) == 0_i64) { 277 } else { 283 });
        }
        277 => {
            l.v89 = 0_i64;
            return Some(278);
        }
        278 => {
            return Some(if (l.v89 == -1_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part7(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224de0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = sub_224dc0(&[0_i64, 0_i64]);
            return Some(281);
        }
        281 => {
            l.v88 = ((l.v89.wrapping_add(1_i64)) as u64);
            l.v90 = l.v89;
            l.v89 = _InterlockedCompareExchange64(&[0_i64, (l.v89.wrapping_add(1_i64)), l.v89]);
            return Some(if (l.v90 != l.v89) { 278 } else { 282 });
        }
        282 => {
            let _ = __writefsqword(&[4294967224_i64, (l.v88 as i64)]);
            return Some(283);
        }
        283 => {
            let _ = ((l.v374.wrapping_add(0_i64)), -1_i64);
            l.v91 = sub_1831930(&[0_i64, 0_i64]);
            return Some(285);
        }
        284 => {
            l.v91 = sub_224f20(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(285);
        }
        285 => {
            l.v87 = l.v91;
            return Some(290);
        }
        286 => {
            l.v86 = _InterlockedIncrement64(&[((l.v85 as i64).wrapping_sub(16_i64))]);
            return Some(if ((((if (l.v86 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[(l.v85 as i64), 2_i64])) | (if (l.v86 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 287 } else { 289 });
        }
        287 => {
            return Some(256);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v87 = ((l.v85 as i64).wrapping_sub(16_i64));
            return Some(290);
        }
        290 => {
            l.v92 = malloc(&[0_i64]);
            return Some(if (l.v92 == 0_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(896);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v93 = l.v92;
            let _ = (l.v92, 1_i64);
            let _ = ((l.v92.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v92.wrapping_add(2_i64)), l.v87);
            let _ = ((l.v92.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v92.wrapping_add(32_i64)), 0_i64);
            l.v94 = malloc(&[0_i64]);
            return Some(if (l.v94 != 0_i64) { 294 } else { 646 });
        }
        294 => {
            let _ = ((l.v94.wrapping_add(3_i64)), 1969321324_i64);
            let _ = (l.v94, 1815245675_i64);
            let _ = ((l.v389.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v389.wrapping_add(3_i64)), l.v94);
            let _ = ((l.v389.wrapping_add(4_i64)), 0_i64);
            l.v390 = (0_i64 as i8);
            let _ = ((l.v389.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v389.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(if (_InterlockedIncrement64(&[l.v93]) <= 0_i64) { 295 } else { 297 });
        }
        295 => {
            return Some(256);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v95 = 0_i64;
            return Some(298);
        }
        298 => {
            return Some(if (l.v95 == -1_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(280);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v88 = ((l.v95.wrapping_add(1_i64)) as u64);
            l.v96 = l.v95;
            l.v95 = _InterlockedCompareExchange64(&[0_i64, (l.v95.wrapping_add(1_i64)), l.v95]);
            return Some(if (l.v96 != l.v95) { 298 } else { 302 });
        }
        302 => {
            l.v97 = sub_1831930(&[0_i64, (0_i64.wrapping_add(2_i64))]);
            l.v402 = l.v97;
            let _ = sub_18465d0(&[0_i64, 0_i64]);
            l.v98 = 0_i64;
            return Some(if (l.v98 == 0_i64) { 303 } else { 304 });
        }
        303 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(304);
        }
        304 => {
            let _ = (l.v98, 1_i64);
            let _ = ((l.v98.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v98.wrapping_add(16_i64)), -1_i64);
            let _ = ((l.v98.wrapping_add(48_i64)), l.v93);
            return Some(if (_InterlockedIncrement64(&[l.v98]) <= 0_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(256);
        }
        306 => {
            return Some(307);
        }
        307 => {
            let _ = ((l.v366.wrapping_add(0_i64)), l.v98);
            l.v377 = l.v401;
            l.v376 = ((l.v400 as i64) as i128);
            let _ = (l.v374, l.v372);
            l.v375 = ((l.v373 as i64) as i128);
            return Some(if (_InterlockedIncrement64(&[(l.v93.wrapping_add(3_i64))]) <= 0_i64) { 308 } else { 309 });
        }
        308 => {
            let _ = sub_224de0(&[(0_i64.wrapping_add(2_i64))]);
            return Some(309);
        }
        309 => {
            l.v99 = 0_i64;
            return Some(if (l.v99 == 0_i64) { 310 } else { 311 });
        }
        310 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(311);
        }
        311 => {
            l.v100 = l.v99;
            let _ = ((l.v99.wrapping_add(48_i64)), l.v377);
            l.v101 = (_mm_load_si128(&[l.v374]) as i128);
            l.v102 = (_mm_load_si128(&[(l.v375 as i64)]) as i128);
            let _ = ((l.v99.wrapping_add(32_i64)), (l.v376 as i64));
            let _ = ((l.v99.wrapping_add(16_i64)), (l.v102 as i64));
            let _ = (l.v99, (l.v101 as i64));
            let _ = ((l.v99.wrapping_add(56_i64)), (l.v366.wrapping_add(0_i64)));
            return Some(if (_InterlockedIncrement64(&[l.v97]) <= 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(256);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v103 = malloc(&[0_i64]);
            return Some(if (l.v103 == 0_i64) { 315 } else { 316 });
        }
        315 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(316);
        }
        316 => {
            let _ = (l.v103, l.v97);
            let _ = ((l.v103.wrapping_add(1_i64)), l.v100);
            let _ = ((l.v103.wrapping_add(2_i64)), 0_i64);
            l.v104 = (sub_1832060(&[0_i64, 0_i64]) as i8);
            l.v109 = l.v105;
            return Some(if (((l.v104 as i64) & 1_i64) != 0_i64) { 317 } else { 325 });
        }
        317 => {
            l.v110 = (l.v366.wrapping_add(0_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v366.wrapping_add(0_i64))]) == 0_i64) { 318 } else { 319 });
        }
        318 => {
            let _ = sub_e94650(&[0_i64]);
            return Some(319);
        }
        319 => {
            return Some(if (_InterlockedDecrement64(&[l.v97]) == 0_i64) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part8(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = sub_182f2d0(&[0_i64]);
            return Some(321);
        }
        321 => {
            l.s = (0_i64.wrapping_add(2_i64));
            return Some(if ((((l.v109 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v109 & 3_i64) != 0_i64)) { 322 } else { 323 });
        }
        322 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(323);
        }
        323 => {
            return Some(353);
        }
        324 => {
            return Some(325);
        }
        325 => {
            let _ = sub_1835220(&[0_i64]);
            l.v105 = (l.v366.wrapping_add(0_i64));
            return Some(if ((_InterlockedCompareExchange64(&[((l.v366.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64, 1_i64]) != 1_i64) || ({ let _ = ({ l.v123 = l.v105; (l.v123 as i64) }); ({ let _ = ({ let _ = (l.v105.wrapping_add(1_i64)); 1_i64 }); (l.v123 != 1_i64) }) })) { 326 } else { 327 });
        }
        326 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(327);
        }
        327 => {
            l.v124 = (l.v105.wrapping_add(2_i64));
            let _ = ((l.v105.wrapping_add(2_i64)), -1_i64);
            l.s = l.v124;
            return Some(if (l.v124 == -1_i64) { 328 } else { 329 });
        }
        328 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(329);
        }
        329 => {
            l.v110 = l.v97;
            l.v125 = (l.v105.wrapping_add(3_i64));
            l.v126 = (l.v105.wrapping_add(4_i64));
            l.v370 = (l.v105.wrapping_add(5_i64));
            return Some(if (_InterlockedDecrement64(&[l.v110]) != 0_i64) { 330 } else { 339 });
        }
        330 => {
            return Some(if (_InterlockedDecrement64(&[l.v105]) == 0_i64) { 331 } else { 333 });
        }
        331 => {
            return Some(343);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(if (l.s != (0_i64.wrapping_add(2_i64))) { 335 } else { 338 });
        }
        335 => {
            return Some(336);
        }
        336 => {
            let _ = ((l.v366.wrapping_add(0_i64)), l.v126);
            l.v379 = l.v125;
            return Some(353);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(347);
        }
        339 => {
            let _ = sub_182f2d0(&[0_i64]);
            l.v105 = (l.v366.wrapping_add(0_i64));
            return Some(if (_InterlockedDecrement64(&[(l.v366.wrapping_add(0_i64))]) != 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(334);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            let _ = sub_e94650(&[0_i64]);
            return Some(if (l.s != (0_i64.wrapping_add(2_i64))) { 344 } else { 346 });
        }
        344 => {
            return Some(336);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v127 = malloc(&[0_i64]);
            return Some(if (l.v127 != 0_i64) { 348 } else { 645 });
        }
        348 => {
            let _ = ((l.v127.wrapping_add(12_i64)), (0_i64.wrapping_add(12_i64)));
            l.v107 = (_mm_loadu_si128(&[0_i64]) as i128);
            let _ = ((l.v366.wrapping_add(0_i64)), l.v127);
            let _ = (l.v127, (l.v107 as i64));
            return Some(if (l.v126 != 0_i64) { 349 } else { 350 });
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.s = (0_i64.wrapping_add(1_i64));
            l.v379 = 28_i64;
            return Some(if ((l.v126.wrapping_add(1_i64)) != 0_i64) { 351 } else { 352 });
        }
        351 => {
            let _ = free(&[0_i64]);
            return Some(352);
        }
        352 => {
            l.v370 = (0_i64.wrapping_add(4_i64));
            l.v56 = l.srcd;
            return Some(353);
        }
        353 => {
            l.v5 = l.v369;
            return Some(354);
        }
        354 => {
            return Some(if ((l.v93.wrapping_add(3_i64)) != 0_i64) { 355 } else { 370 });
        }
        355 => {
            l.v128 = (l.v93.wrapping_add(2_i64));
            return Some(if (_InterlockedDecrement(&[(l.v128.wrapping_add(40_i64))]) != 0_i64) { 356 } else { 369 });
        }
        356 => {
            l.v129 = (l.v128.wrapping_add(40_i64));
            return Some(357);
        }
        357 => {
            let _ = ((l.v374.wrapping_add(0_i64)), 0_i64);
            return Some(358);
        }
        358 => {
            return Some(if (l.v129 != -1_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(367);
        }
        _ => None,
    }
}

// split-helper 10/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part9(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __errno_location = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b4730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e2f3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            l.v130 = 0_i64;
            return Some(if ((((l.v374.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 362 } else { 363 });
        }
        362 => {
            l.v130 = (l.v374.wrapping_add(1_i64));
            return Some(363);
        }
        363 => {
            l.v338 = (((((l.v338 as i64) >> 32) << 32) | ((-1_i64 as u32) as i64)));
            return Some(if (syscall(&[0_i64, l.v129, 137_i64, 4294967295_i64, l.v130, 0_i64, l.v338]) >= 0_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(367);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(if (__errno_location(&[]) == 4_i64) { 358 } else { 367 });
        }
        367 => {
            return Some(if (_InterlockedCompareExchange(&[l.v129, 0_i64, 1_i64]) != 1_i64) { 357 } else { 368 });
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(354);
        }
        370 => {
            return Some(if ((l.v93.wrapping_add(32_i64)) != 0_i64) { 371 } else { 372 });
        }
        371 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(372);
        }
        372 => {
            l.v131 = _InterlockedDecrement64(&[l.v93]);
            let _ = (0_i64, l.v370);
            l.v132 = l.v379;
            return Some(if (l.v131 == 0_i64) { 373 } else { 374 });
        }
        373 => {
            let _ = sub_3b4730(&[0_i64]);
            return Some(374);
        }
        374 => {
            l.v133 = (l.s as i8);
            return Some(if (l.s == (0_i64.wrapping_add(2_i64))) { 375 } else { 376 });
        }
        375 => {
            let _ = sub_e2f3c0(&[0_i64, 0_i64]);
            l.v133 = ((l.v374.wrapping_add(0_i64)) as i8);
            let _ = (0_i64, ((l.v375 as i64).wrapping_add(1_i64)));
            return Some(377);
        }
        376 => {
            let _ = ((l.v374.wrapping_add(0_i64)), l.s);
            let _ = ((l.v374.wrapping_add(1_i64)), l.v132);
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), (l.v366.wrapping_add(0_i64)));
            let _ = (((l.v375 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(377);
        }
        377 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 378 } else { 396 });
        }
        378 => {
            let _ = sub_220730(&[0_i64]);
            l.v134 = 9223372036854775807_i64;
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 379 } else { 381 });
        }
        379 => {
            return Some(400);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(if (0_i64 != 0_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(475);
        }
        384 => {
            return Some(385);
        }
        385 => {
            let _ = ((((l.v366.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            l.v135 = 0_i64;
            l.v136 = ((l.v133 as i64) as i8);
            return Some(if (0_i64 != 0_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(410);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 390 } else { 391 });
        }
        390 => {
            l.v156 = __readfsqword(&[4294967272_i64]);
            l.v157 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(392);
        }
        391 => {
            l.v156 = sub_1846ab0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = __writefsqword(&[4294967280_i64, (l.v157 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(392);
        }
        392 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v156.wrapping_add(1_i64))]);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, _mm_load_si128(&[0_i64]));
            let _ = (0_i64, l.v156);
            let _ = (0_i64, (l.v157 as i64));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 > 33554432_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(437);
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v138 = 0_i64;
            return Some(442);
        }
        396 => {
            l.v134 = 9223372036854775807_i64;
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(382);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part10(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v153 = ((((((l.v153 as i64) >> 8) << 8) | ((sub_220540(&[]) as u8) as i64))) as i32);
            let _ = ((((l.v366.wrapping_add(0_i64)) as u32) as i64), (l.v153 as i64));
            return Some(if (0_i64 != 0_i64) { 401 } else { 406 });
        }
        401 => {
            l.v5 = l.v369;
            l.v56 = l.srcd;
            return Some(if ((((l.v366.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(475);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(479);
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v155 = ((l.v366.wrapping_add(0_i64)) as i32);
            l.v155 = ((((((l.v155 as i64) >> 8) << 8) | ((((((l.v366.wrapping_add(0_i64)) as u8) as i64) ^ 1_i64) as u8) as i64))) as i32);
            let _ = ((((l.v366.wrapping_add(0_i64)) as u32) as i64), (l.v155 as i64));
            l.v135 = 0_i64;
            l.v136 = ((l.v133 as i64) as i8);
            return Some(if (0_i64 == 0_i64) { 407 } else { 409 });
        }
        407 => {
            return Some(389);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v137 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) > 255_i64) { 411 } else { 432 });
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v139 = (0_i64 as u64);
            l.v140 = (l.v135.wrapping_add(1_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v135])])));
            l.s = l.v135;
            return Some(413);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(if (0_i64 == 0_i64) { 415 } else { 417 });
        }
        415 => {
            l.v142 = (_mm_load_si128(&[l.v140]) as i128);
            l.v135 = (l.v135 as i64).wrapping_sub(48_i64);
            l.v140 = (l.v140 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v142 as i64)]));
            return Some(414);
        }
        416 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(414);
        }
        417 => {
            let _ = (0_i64, 0_i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v144 = (-3_i64.wrapping_mul(0_i64));
            l.v145 = ((l.v135.wrapping_add((l.v144.wrapping_sub(1_i64)))).wrapping_sub(1_i64));
            return Some(if (l.v145 != 0_i64) { 418 } else { 424 });
        }
        418 => {
            l.v146 = (l.v135.wrapping_add(l.v144));
            return Some(if (l.v145 == -1_i64) { 419 } else { 422 });
        }
        419 => {
            return Some(if (_InterlockedDecrement64(&[((l.v146.wrapping_add(-1_i64)).wrapping_add(0_i64))]) == 0_i64) { 420 } else { 421 });
        }
        420 => {
            let _ = sub_a50490(&[((0_i64.wrapping_add(-1_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(-1_i64)).wrapping_add(1_i64))]);
            return Some(421);
        }
        421 => {
            return Some(423);
        }
        422 => {
            let _ = free(&[((0_i64.wrapping_add(-1_i64)).wrapping_add(0_i64))]);
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            l.v137 = (l.v137 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v137 != 0_i64) { 413 } else { 425 });
        }
        425 => {
            l.v147 = ((0_i64.wrapping_add(1_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 426 } else { 429 });
        }
        426 => {
            let _ = memset(&[l.s, 0_i64, (({ let _ = (0_i64, [(0_i64.wrapping_add(1_i64))]); 0_i64 }).wrapping_add(17_i64))]);
            l.v148 = (((((l.v147 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v147 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v147 as i64) < 8_i64) { 427 } else { 428 });
        }
        427 => {
            l.v148 = ((l.v147 as i64) as u64);
            return Some(428);
        }
        428 => {
            return Some(430);
        }
        429 => {
            l.v148 = (0_i64 as u64);
            return Some(430);
        }
        430 => {
            let _ = (0_i64, (l.v148 as i64));
            let _ = (0_i64, (l.v139 as i64));
            return Some(437);
        }
        431 => {
            return Some(432);
        }
        432 => {
            l.v138 = 0_i64;
            return Some(if ((0_i64.wrapping_add(0_i64)) > 33554432_i64) { 433 } else { 438 });
        }
        433 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 434 } else { 436 });
        }
        434 => {
            return Some(412);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            let _ = (0_i64, 0_i64);
            l.v138 = 0_i64;
            return Some(438);
        }
        438 => {
            l.v56 = l.srcd;
            return Some(if (0_i64 >= 33554433_i64) { 439 } else { 441 });
        }
        439 => {
            return Some(473);
        }
        _ => None,
    }
}

// split-helper 12/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part11(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c0910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e2f220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(442);
        }
        442 => {
            let _ = (0_i64, (0_i64.wrapping_add(l.v138)));
            return Some(if (((l.v136 as i64) & 1_i64) != 0_i64) { 443 } else { 445 });
        }
        443 => {
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v379 = (l.v389.wrapping_add(0_i64));
            l.v370 = (l.v389.wrapping_add(1_i64));
            l.s = (l.v389.wrapping_add(2_i64));
            return Some(452);
        }
        444 => {
            return Some(445);
        }
        445 => {
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.s = (l.v389.wrapping_add(2_i64));
            return Some(if ((l.v389.wrapping_add(2_i64)) <= 9223372036854775784_i64) { 446 } else { 643 });
        }
        446 => {
            l.v158 = (l.v389.wrapping_add(0_i64));
            l.v159 = (l.v389.wrapping_add(1_i64));
            l.v25 = ((l.s.wrapping_add(23_i64)) & 9223372036854775800_i64);
            l.v370 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v370 == 0_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(537);
        }
        448 => {
            return Some(449);
        }
        449 => {
            l.v160 = l.v370;
            let _ = (l.v370, 1_i64);
            let _ = ((l.v160.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            l.v379 = -1_i64;
            return Some(if (l.v158 != 0_i64) { 450 } else { 451 });
        }
        450 => {
            let _ = free(&[0_i64]);
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            let _ = ((((l.v389.wrapping_add(2_i64)) as u32) as i64), (l.v398 as i64));
            let _ = (l.v389, (l.s1 as i64));
            let _ = (0_i64, sub_e2f220(&[0_i64, 0_i64, 0_i64]));
            l.v162 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 453 } else { 454 });
        }
        453 => {
            let _ = ((((0_i64 as u64) >> 32) as i64), (sub_1c0910(&[]).wrapping_shr((32_i64 as u32))));
            return Some(454);
        }
        454 => {
            l.v163 = (0_i64.wrapping_add(1_i64));
            l.v164 = 0_i64;
            l.v165 = (((l.v162 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v166 = (_mm_cvtsi32_si128(&[((l.v162 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v167 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v166 as i64), (l.v166 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v396 = 0_i64;
            l.v399 = 0_i64;
            let _ = ((l.v404.wrapping_add(0_i64)), (l.v167 as i64));
            return Some(455);
        }
        455 => {
            l.v168 = ((l.v163 & (l.v162 as i64)) as u64);
            let _ = (l.v392, _mm_loadu_si128(&[(l.v164.wrapping_add((l.v168 as i64)))]));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[l.v392, (l.v167 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 456 } else { 627 });
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(if true { 458 } else { 465 });
        }
        458 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v169 = l.v163;
            l.v170 = (1152921504606846973_i64.wrapping_mul((l.v163 & ((l.v168 as i64).wrapping_add(0_i64)))));
            return Some(if (bcmp(&[0_i64, (0_i64.wrapping_add(((-3_i64.wrapping_mul((l.v163 & ((l.v168 as i64).wrapping_add(0_i64))))).wrapping_sub(3_i64)))), 0_i64]) == 0_i64) { 459 } else { 461 });
        }
        459 => {
            return Some(465);
        }
        460 => {
            return Some(461);
        }
        461 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v163 = l.v169;
            return Some(if (0_i64 == 0_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(628);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(457);
        }
        465 => {
            l.v172 = (l.v164.wrapping_add(l.v170));
            l.v173 = ((l.v172.wrapping_add(-2_i64)).wrapping_add(1_i64));
            l.v174 = ((l.v172.wrapping_add(-1_i64)).wrapping_add(0_i64));
            l.v175 = ((l.v172.wrapping_add(-1_i64)).wrapping_add(1_i64));
            let _ = (((l.v172.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.v379);
            let _ = (((l.v172.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v370);
            let _ = (((l.v172.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.s);
            l.v56 = l.srcd;
            return Some(if ((l.v173 != -2_i64) && (l.v173 != 0_i64)) { 466 } else { 472 });
        }
        466 => {
            return Some(if (l.v173 != -1_i64) { 467 } else { 469 });
        }
        467 => {
            let _ = free(&[0_i64]);
            return Some(634);
        }
        468 => {
            return Some(469);
        }
        469 => {
            l.v56 = l.srcd;
            return Some(if (_InterlockedDecrement64(&[l.v174]) == 0_i64) { 470 } else { 471 });
        }
        470 => {
            let _ = sub_a50490(&[0_i64, 0_i64]);
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            l.v5 = l.v369;
            return Some(if ((((l.v366.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 474 } else { 478 });
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64))) { 476 } else { 477 });
        }
        476 => {
            let _ = (0_i64, 1_i64);
            return Some(477);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 480 } else { 481 });
        }
        _ => None,
    }
}

// split-helper 13/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part12(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = syscall(&[0_i64, 0_i64, 129_i64, 1_i64]);
            return Some(481);
        }
        481 => {
            l.v180 = (_mm_loadu_si128(&[l.v374]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[(l.v375 as i64)]));
            let _ = (0_i64, (l.v180 as i64));
            l.v154 = (((l.v180 as i64).wrapping_add(0_i64)) as i8);
            return Some(482);
        }
        482 => {
            l.v69 = ((l.v354 as i64) as i8);
            return Some(if (((l.v154 as i64) & 1_i64) != 0_i64) { 483 } else { 489 });
        }
        483 => {
            let _ = qmemcpy(&[l.v389, (0_i64.wrapping_add(1_i64)), 24_i64]);
            let _ = ((l.v374.wrapping_add(0_i64)), l.v403);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), l.v389);
            let _ = (((l.v375 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v389.wrapping_add(0_i64)) != 0_i64) { 484 } else { 485 });
        }
        484 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(485);
        }
        485 => {
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.v373 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v372);
            l.v222 = (l.v372.wrapping_add(0_i64));
            let _ = (l.v371, (0_i64.wrapping_add(2_i64)));
            return Some(if ((l.v354 as i64) == 0_i64) { 486 } else { 487 });
        }
        486 => {
            let _ = free(&[0_i64]);
            return Some(487);
        }
        487 => {
            return Some(607);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(if (l.v5 == 2_i64) { 491 } else { 495 });
        }
        491 => {
            l.v70 = l.v382;
            return Some(if ((l.v382.wrapping_add(0_i64)) <= 0_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(500);
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v71 = (l.v382.wrapping_add(1_i64));
            return Some(624);
        }
        495 => {
            return Some(if (l.v5 == 1_i64) { 496 } else { 620 });
        }
        496 => {
            l.v70 = l.v380;
            return Some(if (l.v380 > 0_i64) { 497 } else { 499 });
        }
        497 => {
            l.v71 = (l.v381.wrapping_add(0_i64));
            return Some(625);
        }
        498 => {
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            let _ = (((l.v70.wrapping_add(1_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (l.v70, _mm_loadu_si128(&[(0_i64.wrapping_add(1_i64))]));
            return Some(if ((l.v69 as i64) != 0_i64) { 501 } else { 617 });
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v39 = ((l.v371.wrapping_add(0_i64)).wrapping_add(24_i64));
            l.v38 = ((l.size as i64) as u64);
            return Some(if ((l.v371.wrapping_add(0_i64)) != 0_i64) { 503 } else { 505 });
        }
        503 => {
            return Some(23);
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(if (((((l.v387 as u64) >> 40) as u8) as i64) != 0_i64) { 506 } else { 582 });
        }
        506 => {
            let _ = ((l.v372.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v372.wrapping_add(1_i64)), 0_i64);
            l.v25 = l.v380;
            return Some(if (((l.v380 != -1_i64) && ((l.v381.wrapping_add(1_i64)) > 0_i64)) || ((({ let _ = ({ let _ = (l.v372.wrapping_add(0_i64)); 0_i64 }); ({ let _ = ({ let _ = (l.v372.wrapping_add(1_i64)); 0_i64 }); ({ let _ = ({ l.v3 = (l.v382.wrapping_add(0_i64)); (l.v3 as i64) }); ((l.v382.wrapping_add(0_i64)) != -1_i64) }) }) }) && (0_i64 > 0_i64)) || (({ let _ = ({ l.v7 = 0_i64; (l.v7 as i64) }); ({ let _ = ({ let _ = (l.v372.wrapping_add(0_i64)); 0_i64 }); ({ let _ = ({ let _ = (l.v372.wrapping_add(1_i64)); 0_i64 }); ({ let _ = ({ l.v8 = l.v384; (l.v8 as i64) }); (l.v384 != -1_i64) }) }) }) }) && ((l.v386 as i64) >= 400001_i64)))) { 507 } else { 509 });
        }
        507 => {
            let _ = ((l.v374.wrapping_add(0_i64)), l.v372);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            l.v188 = 0_i64;
            return Some(591);
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(if ((l.v25 == -1_i64) && ((l.v3 == -1_i64) && (l.v8 == -1_i64))) { 511 } else { 513 });
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v357 = (l.v7 as i8);
            l.srcg = l.v7;
            l.v25 = -2_i64;
            return Some(514);
        }
        513 => {
            let _ = ((l.v392.wrapping_add(0_i64)), (l.v381.wrapping_add(0_i64)));
            l.s = (l.v382.wrapping_add(1_i64));
            l.size = (0_i64 as u64);
            l.v5 = l.ptr;
            let _ = (0_i64, (l.v386 as i64));
            l.srcg = l.v387;
            l.v357 = (((((l.v387 as u64) >> 32) as u8) as i64) as i8);
            return Some(514);
        }
        514 => {
            return Some(515);
        }
        515 => {
            return Some(if (l.v25 == -2_i64) { 516 } else { 519 });
        }
        516 => {
            return Some(517);
        }
        517 => {
            l.v224 = l.v393;
            let _ = ((l.v393.wrapping_add(8_i64)), 0_i64);
            let _ = (l.v224, -1_i64);
            return None;
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(if ((l.v3 == -1_i64) && (l.v8 == -1_i64)) { 520 } else { 525 });
        }
        _ => None,
    }
}

// split-helper 14/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part13(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_104ffb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e94930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v225 = l.v393;
            let _ = ((l.v393.wrapping_add(8_i64)), 0_i64);
            let _ = (l.v225, -1_i64);
            return Some(if (l.v25 <= 0_i64) { 521 } else { 523 });
        }
        521 => {
            return None;
        }
        522 => {
            return Some(523);
        }
        523 => {
            l.v226 = (l.v392.wrapping_add(0_i64));
            return Some(569);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v227 = 0_i64;
            l.v228 = l.s;
            return Some(if (l.v3 == -1_i64) { 526 } else { 527 });
        }
        526 => {
            l.v228 = 0_i64;
            return Some(527);
        }
        527 => {
            l.v369 = l.v8;
            return Some(if (l.v8 != -1_i64) { 528 } else { 529 });
        }
        528 => {
            l.v227 = l.v5;
            return Some(529);
        }
        529 => {
            l.v229 = (l.size as i64);
            let _ = sub_e94930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v230 = (-1_i64 as u64);
            return Some(if (l.v3 == -1_i64) { 530 } else { 531 });
        }
        530 => {
            l.v229 = -1_i64;
            return Some(539);
        }
        531 => {
            return Some(if ((l.size as i64) != 0_i64) { 532 } else { 538 });
        }
        532 => {
            l.v231 = malloc(&[(l.size as i64)]);
            return Some(if (l.v231 != 0_i64) { 533 } else { 535 });
        }
        533 => {
            l.v379 = l.v231;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(540);
        }
        534 => {
            return Some(535);
        }
        535 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(536);
        }
        536 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(537);
        }
        537 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(538);
        }
        538 => {
            l.v379 = 1_i64;
            l.v229 = 0_i64;
            return Some(539);
        }
        539 => {
            return Some(540);
        }
        540 => {
            l.v232 = l.v388;
            let _ = ((l.v366.wrapping_add(0_i64)), l.v25);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), l.v3);
            let _ = ((l.v371.wrapping_add(0_i64)), l.v5);
            l.sized = (l.v229 as u64);
            return Some(if (l.v369 != -1_i64) { 541 } else { 548 });
        }
        541 => {
            return Some(if (0_i64 != 0_i64) { 542 } else { 546 });
        }
        542 => {
            l.v233 = malloc(&[0_i64]);
            l.v230 = (0_i64 as u64);
            return Some(if (l.v233 == 0_i64) { 543 } else { 545 });
        }
        543 => {
            return Some(536);
        }
        544 => {
            return Some(545);
        }
        545 => {
            let _ = (0_i64, l.v233);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v370 = (l.v230 as i64);
            l.v232 = l.v388;
            return Some(547);
        }
        546 => {
            let _ = (0_i64, 1_i64);
            l.v370 = 0_i64;
            l.v230 = (0_i64 as u64);
            return Some(547);
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v234 = l.v380;
            l.v26 = ((l.v381.wrapping_add(1_i64)) as u64);
            l.v235 = (l.v381.wrapping_add(0_i64));
            let _ = sub_104ffb0(&[0_i64]);
            l.v236 = l.v388;
            let _ = ((l.v388.wrapping_add(200_i64)), 1_i64);
            let _ = ((l.v236.wrapping_add(201_i64)), (l.v357 as i64));
            return Some(if ((l.v26 as i64) == 0_i64) { 549 } else { 571 });
        }
        549 => {
            l.v238 = 1_i64;
            return Some(if ((l.v236.wrapping_add(800_i64)) > 0_i64) { 550 } else { 552 });
        }
        550 => {
            return Some(551);
        }
        551 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v236.wrapping_add(808_i64))]); 0_i64 })]);
            l.v236 = l.v388;
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            let _ = ((l.v236.wrapping_add(800_i64)), (l.v26 as i64));
            let _ = ((l.v236.wrapping_add(808_i64)), l.v238);
            let _ = ((l.v236.wrapping_add(816_i64)), (l.v26 as i64));
            l.v239 = (l.v236.wrapping_add(824_i64));
            return Some(if (l.v239 != -1_i64) { 554 } else { 561 });
        }
        554 => {
            return Some(if (l.v239 != 0_i64) { 555 } else { 556 });
        }
        555 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v236.wrapping_add(832_i64))]); 0_i64 })]);
            l.v236 = l.v388;
            return Some(556);
        }
        556 => {
            return Some(if ((l.v236.wrapping_add(848_i64)) > 0_i64) { 557 } else { 558 });
        }
        557 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v236.wrapping_add(856_i64))]); 0_i64 })]);
            l.v236 = l.v388;
            return Some(558);
        }
        558 => {
            return Some(if ((l.v236.wrapping_add(872_i64)) > 0_i64) { 559 } else { 560 });
        }
        559 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v236.wrapping_add(880_i64))]); 0_i64 })]);
            l.v236 = l.v388;
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part14(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            let _ = ((l.v236.wrapping_add(824_i64)), l.v234);
            let _ = ((l.v236.wrapping_add(832_i64)), l.v235);
            let _ = ((l.v236.wrapping_add(840_i64)), (l.v26 as i64));
            let _ = ((l.v236.wrapping_add(848_i64)), (l.sized as i64));
            let _ = ((l.v236.wrapping_add(856_i64)), l.v379);
            let _ = ((l.v236.wrapping_add(864_i64)), (l.sized as i64));
            let _ = ((l.v236.wrapping_add(872_i64)), (l.v230 as i64));
            let _ = ((l.v236.wrapping_add(880_i64)), 0_i64);
            let _ = ((l.v236.wrapping_add(888_i64)), l.v370);
            let _ = ((l.v236.wrapping_add(896_i64)), 0_i64);
            let _ = ((l.v236.wrapping_add(912_i64)), l.srcg);
            l.v240 = l.v393;
            let _ = ((l.v393.wrapping_add(8_i64)), 1_i64);
            let _ = (l.v240, -1_i64);
            return Some(if ((l.v366.wrapping_add(0_i64)) > 0_i64) { 562 } else { 563 });
        }
        562 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(563);
        }
        563 => {
            l.v241 = (l.v371.wrapping_add(0_i64));
            return Some(if (((l.v391 as i64).wrapping_add(0_i64)) > 0_i64) { 564 } else { 565 });
        }
        564 => {
            let _ = free(&[0_i64]);
            return Some(565);
        }
        565 => {
            return Some(if (l.v369 <= 0_i64) { 566 } else { 568 });
        }
        566 => {
            return None;
        }
        567 => {
            return Some(568);
        }
        568 => {
            l.v226 = l.v241;
            return Some(569);
        }
        569 => {
            let _ = free(&[0_i64]);
            return None;
        }
        570 => {
            return Some(571);
        }
        571 => {
            l.v237 = malloc(&[0_i64]);
            return Some(if (l.v237 != 0_i64) { 572 } else { 577 });
        }
        572 => {
            l.v238 = l.v237;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v236 = l.v388;
            return Some(if ((l.v388.wrapping_add(800_i64)) > 0_i64) { 573 } else { 575 });
        }
        573 => {
            return Some(551);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(553);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(578);
        }
        578 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(579);
        }
        579 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(580);
        }
        580 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(973);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(if (((((l.v387 as u64) >> 32) as u8) as i64) != 0_i64) { 583 } else { 592 });
        }
        583 => {
            let _ = ((l.v372.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v372.wrapping_add(1_i64)), 0_i64);
            l.v25 = l.v380;
            return Some(if ((l.v380 == -1_i64) || ((l.v381.wrapping_add(1_i64)) <= 0_i64)) { 584 } else { 590 });
        }
        584 => {
            let _ = ((l.v372.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v372.wrapping_add(1_i64)), 0_i64);
            l.v3 = (l.v382.wrapping_add(0_i64));
            return Some(if (((l.v382.wrapping_add(0_i64)) == -1_i64) || (0_i64 <= 0_i64)) { 585 } else { 589 });
        }
        585 => {
            l.v7 = 0_i64;
            let _ = ((l.v372.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v372.wrapping_add(1_i64)), 0_i64);
            l.v8 = l.v384;
            return Some(if ((l.v384 == -1_i64) || ((l.v386 as i64) < 4194305_i64)) { 586 } else { 588 });
        }
        586 => {
            return Some(510);
        }
        587 => {
            return Some(588);
        }
        588 => {
            return Some(589);
        }
        589 => {
            return Some(590);
        }
        590 => {
            let _ = ((l.v374.wrapping_add(0_i64)), l.v372);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            l.v188 = 0_i64;
            return Some(591);
        }
        591 => {
            let _ = (((l.v375 as i64).wrapping_add(0_i64)), l.v188);
            let _ = (((l.v375 as i64).wrapping_add(1_i64)), 0_i64);
            l.v221 = 0_i64;
            return Some(605);
        }
        592 => {
            let _ = ((l.v372.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v372.wrapping_add(1_i64)), 0_i64);
            l.v25 = l.v380;
            return Some(if (((l.v380 != -1_i64) && ((l.v381.wrapping_add(1_i64)) > 0_i64)) || ((({ let _ = ({ let _ = (l.v372.wrapping_add(0_i64)); 0_i64 }); ({ let _ = ({ let _ = (l.v372.wrapping_add(1_i64)); 0_i64 }); ({ let _ = ({ l.v3 = (l.v382.wrapping_add(0_i64)); (l.v3 as i64) }); ((l.v382.wrapping_add(0_i64)) != -1_i64) }) }) }) && (0_i64 > 0_i64)) || (({ let _ = ({ let _ = (l.v372.wrapping_add(0_i64)); 0_i64 }); ({ let _ = ({ let _ = (l.v372.wrapping_add(1_i64)); 0_i64 }); (l.v384 != -1_i64) }) }) && ((l.v386 as i64) >= 65537_i64)))) { 593 } else { 595 });
        }
        593 => {
            let _ = ((l.v374.wrapping_add(0_i64)), l.v372);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            l.v188 = 0_i64;
            return Some(591);
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(if ((l.v382.wrapping_add(0_i64)) == -1_i64) { 596 } else { 597 });
        }
        596 => {
            l.v7 = 0_i64;
            return Some(598);
        }
        597 => {
            l.v7 = 0_i64;
            return Some(598);
        }
        598 => {
            return Some(if (l.v384 == -1_i64) { 599 } else { 600 });
        }
        599 => {
            l.v317 = (0_i64 as u64);
            return Some(601);
        }
        _ => None,
    }
}

// split-helper 16/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part15(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v317 = ((l.v386 as i64) as u64);
            return Some(601);
        }
        601 => {
            l.v284 = ((if ((l.v7.wrapping_add((l.v317 as i64))) < 131073_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v8 = l.v384;
            return Some(if ((l.v284 as i64) != 0_i64) { 602 } else { 604 });
        }
        602 => {
            return Some(510);
        }
        603 => {
            return Some(604);
        }
        604 => {
            let _ = ((l.v374.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            l.v221 = 0_i64;
            return Some(605);
        }
        605 => {
            l.v7 = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v222 = (l.v389.wrapping_add(0_i64));
            return Some(if ((l.v389.wrapping_add(0_i64)) != -1_i64) { 606 } else { 615 });
        }
        606 => {
            let _ = (l.v371, (l.v389.wrapping_add(1_i64)));
            return Some(607);
        }
        607 => {
            return Some(if (l.v380 > 0_i64) { 608 } else { 609 });
        }
        608 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(609);
        }
        609 => {
            return Some(if ((l.v382.wrapping_add(0_i64)) > 0_i64) { 610 } else { 611 });
        }
        610 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(611);
        }
        611 => {
            return Some(if (l.v384 > 0_i64) { 612 } else { 613 });
        }
        612 => {
            let _ = free(&[l.ptr]);
            return Some(613);
        }
        613 => {
            l.v223 = l.v393;
            let _ = (l.v393, l.v222);
            let _ = ((l.v223.wrapping_add(8_i64)), l.v371);
            return None;
        }
        614 => {
            return Some(615);
        }
        615 => {
            l.v25 = l.v380;
            l.v3 = (l.v382.wrapping_add(0_i64));
            l.v8 = l.v384;
            return Some(510);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(618);
        }
        618 => {
            let _ = free(&[0_i64]);
            return Some(502);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v70 = l.v384;
            return Some(if (l.v384 <= 0_i64) { 621 } else { 623 });
        }
        621 => {
            return Some(500);
        }
        622 => {
            return Some(623);
        }
        623 => {
            l.v71 = l.ptr;
            return Some(624);
        }
        624 => {
            return Some(625);
        }
        625 => {
            let _ = free(&[0_i64]);
            return Some(500);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(if (l.v396 == 1_i64) { 629 } else { 637 });
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[l.v392]), -1_i64])]) != 0_i64) { 631 } else { 636 });
        }
        631 => {
            l.v176 = ((l.v164.wrapping_add((l.v395 as i64))) as i8);
            return Some(if ((l.v176 as i64) >= 0_i64) { 632 } else { 633 });
        }
        632 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v164])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v395 = (0_i64 as u64);
            l.v176 = ((l.v164.wrapping_add(0_i64)) as i8);
            return Some(633);
        }
        633 => {
            l.v177 = ((l.v395 as i64) as u64);
            l.v178 = (l.v163 & ((l.v395 as i64).wrapping_sub(16_i64)));
            let _ = ((l.v164.wrapping_add((l.v395 as i64))), (l.v165 as i64));
            let _ = (((l.v164.wrapping_add(1_i64)).wrapping_add(l.v178)), (l.v165 as i64));
            let _ = (0_i64, _mm_sub_epi64(&[_mm_loadu_si128(&[0_i64]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v176 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v179 = (1152921504606846973_i64.wrapping_mul((l.v177 as i64)));
            let _ = (((l.v164.wrapping_add((l.v179.wrapping_sub(2_i64)))).wrapping_add(0_i64)), (l.v398 as i64));
            let _ = ((l.v164.wrapping_add((l.v179.wrapping_sub(3_i64)))), _mm_loadu_si128(&[(l.s1 as i64)]));
            let _ = (((l.v164.wrapping_add((l.v179.wrapping_sub(1_i64)))).wrapping_sub(1_i64)), l.v379);
            let _ = (((l.v164.wrapping_add((l.v179.wrapping_sub(1_i64)))).wrapping_add(0_i64)), l.v370);
            let _ = (((l.v164.wrapping_add((l.v179.wrapping_sub(1_i64)))).wrapping_add(1_i64)), l.s);
            return Some(634);
        }
        634 => {
            l.v56 = l.srcd;
            return Some(473);
        }
        635 => {
            return Some(636);
        }
        636 => {
            l.v396 = 1_i64;
            return Some(641);
        }
        637 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v392])]));
            return Some(if (0_i64 != 0_i64) { 638 } else { 640 });
        }
        638 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v395 = ((l.v163 & ((l.v168 as i64).wrapping_add(0_i64))) as u64);
            return Some(630);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part16(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v396 = 0_i64;
            return Some(641);
        }
        641 => {
            l.v162 = ((l.v399.wrapping_add(((l.v168 as i64).wrapping_add(16_i64)))) as u64);
            let _ = (0_i64, (l.v399.wrapping_add(16_i64)));
            l.v399 = (l.v399 as i64).wrapping_add(16_i64);
            l.v167 = (_mm_load_si128(&[l.v404]) as i128);
            return Some(455);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(644);
        }
        644 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(645);
        }
        645 => {
            return Some(647);
        }
        646 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(647);
        }
        647 => {
            return Some(649);
        }
        648 => {
            return Some(23);
        }
        649 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(644);
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(652);
        }
        652 => {
            l.v25 = -2_i64;
            return Some(if (l.srca == 0_i64) { 653 } else { 655 });
        }
        653 => {
            l.v357 = (-1_i64 as i8);
            l.srcg = -1_i64;
            return Some(515);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.srca = (l.srca as i64).wrapping_sub(1_i64) as i64;
            l.v8 = ((l.size as i64).wrapping_add(((8_i64.wrapping_mul(l.v20)).wrapping_add(632_i64))));
            return Some(8);
        }
        656 => {
            return Some(657);
        }
        657 => {
            return Some(if (l.a3 != 5_i64) { 658 } else { 660 });
        }
        658 => {
            return Some(517);
        }
        659 => {
            return Some(660);
        }
        660 => {
            l.src = (l.a3.wrapping_add(8_i64));
            return Some(if (l.src == 0_i64) { 661 } else { 663 });
        }
        661 => {
            return Some(517);
        }
        662 => {
            return Some(663);
        }
        663 => {
            l.sizea = ((l.a3.wrapping_add(16_i64)) as u64);
            l.v350 = ((l.sizea as i64) as u64);
            l.v9 = (l.a3.wrapping_add(8_i64));
            return Some(664);
        }
        664 => {
            l.v10 = (l.v9.wrapping_add(180_i64));
            let _ = ((l.v371.wrapping_add(0_i64)), l.v9);
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v9.wrapping_add(313_i64)));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v366.wrapping_add(0_i64)) as u32) as i64)))));
            l.v12 = -1_i64;
            return Some(665);
        }
        665 => {
            return Some(if (l.v11 == 0_i64) { 666 } else { 672 });
        }
        666 => {
            l.v12 = (l.v366.wrapping_add(0_i64));
            return Some(667);
        }
        667 => {
            return Some(if ((l.v350 as i64) == 0_i64) { 668 } else { 670 });
        }
        668 => {
            return Some(517);
        }
        669 => {
            return Some(670);
        }
        670 => {
            l.v350 = (l.v350 as i64).wrapping_sub(1_i64) as u64;
            l.v9 = ((l.v371.wrapping_add(0_i64)).wrapping_add((l.v12.wrapping_add(79_i64))));
            return Some(664);
        }
        671 => {
            return Some(672);
        }
        672 => {
            l.v13 = (l.v10.wrapping_add(12_i64));
            l.v14 = ((l.v10.wrapping_add(2_i64)) as u64);
            l.v15 = (((l.v14 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v14 as i64) >= 4_i64) { 673 } else { 674 });
        }
        673 => {
            l.v14 = (4_i64 as u64);
            return Some(674);
        }
        674 => {
            l.v16 = ((l.v15 as i64).wrapping_neg());
            l.v17 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v10.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 675 } else { 676 });
        }
        675 => {
            l.v16 = (l.v17 as i64);
            return Some(676);
        }
        676 => {
            l.v18 = (((if (l.v16 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v16 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v12 = (l.v12 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v10 = l.v13;
            return Some(if ((l.v18 as i64) == 1_i64) { 665 } else { 677 });
        }
        677 => {
            return Some(if ((l.v18 as i64) != 0_i64) { 678 } else { 680 });
        }
        678 => {
            return Some(667);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part17(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v26 = ((32_i64.wrapping_mul(l.v12)) as u64);
            let _ = ((l.v372.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v372.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v371.wrapping_add(0_i64)).wrapping_add((l.v26 as i64))) != 5_i64) { 681 } else { 688 });
        }
        681 => {
            l.v182 = malloc(&[0_i64]);
            return Some(if (l.v182 == 0_i64) { 682 } else { 683 });
        }
        682 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(683);
        }
        683 => {
            l.v183 = l.v182;
            l.v184 = malloc(&[0_i64]);
            return Some(if (l.v184 != 0_i64) { 684 } else { 686 });
        }
        684 => {
            let _ = (l.v184, _mm_loadu_si128(&[0_i64]));
            l.v8 = 8386658438686384238_i64;
            let _ = ((l.v184.wrapping_add(14_i64)), 8386658438686384238_i64);
            let _ = (l.v183, 22_i64);
            let _ = ((l.v183.wrapping_add(1_i64)), l.v184);
            let _ = ((l.v183.wrapping_add(2_i64)), 22_i64);
            let _ = ((l.v183.wrapping_add(3_i64)), 1_i64);
            let _ = ((l.v183.wrapping_add(2_i64)), 0_i64);
            l.v186 = (0_i64.wrapping_add(1_i64));
            l.v187 = 1_i64;
            return Some(961);
        }
        685 => {
            return Some(686);
        }
        686 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(578);
        }
        687 => {
            return Some(688);
        }
        688 => {
            let _ = ((l.v371.wrapping_add(0_i64)), ((l.v371.wrapping_add(0_i64)).wrapping_add((l.v26 as i64))));
            let _ = ((l.v366.wrapping_add(0_i64)), 0_i64);
            l.v27 = l.src;
            return Some(689);
        }
        689 => {
            l.v28 = (l.v27.wrapping_add(180_i64));
            l.srcb = l.v27;
            l.v352 = (l.v27.wrapping_add(313_i64));
            l.v29 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v352))));
            l.v30 = -1_i64;
            return Some(690);
        }
        690 => {
            return Some(if (l.v29 == 0_i64) { 691 } else { 700 });
        }
        691 => {
            l.v30 = l.v352;
            return Some(692);
        }
        692 => {
            return Some(if ((l.sizea as i64) == 0_i64) { 693 } else { 698 });
        }
        693 => {
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), 8_i64);
            l.v192 = ((l.v371.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v192 != 0_i64) { 694 } else { 696 });
        }
        694 => {
            return Some(725);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(746);
        }
        697 => {
            return Some(698);
        }
        698 => {
            l.sizea = (l.sizea as i64).wrapping_sub(1_i64) as u64;
            l.v27 = (l.srcb.wrapping_add(((4_i64.wrapping_mul(l.v30)).wrapping_add(316_i64))));
            return Some(689);
        }
        699 => {
            return Some(700);
        }
        700 => {
            l.v31 = (l.v28.wrapping_add(12_i64));
            l.v32 = ((l.v28.wrapping_add(2_i64)) as u64);
            l.v33 = (((l.v32 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v32 as i64) >= 7_i64) { 701 } else { 702 });
        }
        701 => {
            l.v32 = (7_i64 as u64);
            return Some(702);
        }
        702 => {
            l.v34 = ((l.v33 as i64).wrapping_neg());
            l.v35 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v28.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v35 as i64) != 0_i64) { 703 } else { 704 });
        }
        703 => {
            l.v34 = (l.v35 as i64);
            return Some(704);
        }
        704 => {
            l.v36 = (((if (l.v34 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v34 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v30 = (l.v30 as i64).wrapping_add(1_i64) as i64;
            l.v29 = (l.v29 as i64).wrapping_sub(24_i64);
            l.v28 = l.v31;
            return Some(if ((l.v36 as i64) == 1_i64) { 690 } else { 705 });
        }
        705 => {
            return Some(if ((l.v36 as i64) != 0_i64) { 706 } else { 708 });
        }
        706 => {
            return Some(692);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v189 = (16_i64.wrapping_mul(l.v30));
            l.v190 = (((l.srcb.wrapping_add(l.v189)) as u8) as i64);
            l.v191 = (l.v371.wrapping_add(0_i64));
            return Some(if ((((l.srcb.wrapping_add(l.v189)) as u8) as i64) == 0_i64) { 709 } else { 711 });
        }
        709 => {
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), 8_i64);
            return Some(716);
        }
        710 => {
            return Some(711);
        }
        711 => {
            return Some(if ((l.v190 != 5_i64) || ((l.srcb.wrapping_add((l.v189.wrapping_add(12_i64)))) != 0_i64)) { 712 } else { 721 });
        }
        712 => {
            l.v246 = malloc(&[0_i64]);
            return Some(if (l.v246 == 0_i64) { 713 } else { 715 });
        }
        713 => {
            return Some(579);
        }
        714 => {
            return Some(715);
        }
        715 => {
            l.v248 = l.v246;
            let _ = qmemcpy(&[(l.v246.wrapping_add(1_i64)), 0_i64, 0_i64, 48_i64]);
            let _ = (l.v246, _mm_loadu_si128(&[0_i64]));
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            l.v249 = (l.v372.wrapping_add(1_i64));
            let _ = ((l.v372.wrapping_add(1_i64)), 64_i64);
            let _ = ((l.v249.wrapping_add(1_i64)), l.v248);
            let _ = ((l.v249.wrapping_add(2_i64)), 64_i64);
            let _ = ((l.v249.wrapping_add(3_i64)), 1_i64);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), l.v249);
            let _ = ((l.v249.wrapping_add(2_i64)), 0_i64);
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), 1_i64);
            l.v190 = 1_i64;
            return Some(716);
        }
        716 => {
            let _ = ((l.v366.wrapping_add(0_i64)), l.v190);
            l.v192 = (l.v191.wrapping_add(1_i64));
            return Some(if (l.v192 == 0_i64) { 717 } else { 719 });
        }
        717 => {
            return Some(746);
        }
        718 => {
            return Some(719);
        }
        719 => {
            return Some(725);
        }
        _ => None,
    }
}

// split-helper 19/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part18(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), 8_i64);
            let _ = ((l.v366.wrapping_add(0_i64)), 0_i64);
            l.v192 = ((l.v371.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v192 == 0_i64) { 722 } else { 724 });
        }
        722 => {
            return Some(746);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(725);
        }
        725 => {
            l.v355 = ((l.v371.wrapping_add(0_i64)).wrapping_add(2_i64));
            l.v369 = l.v355;
            l.srce = l.v192;
            return Some(726);
        }
        726 => {
            l.v193 = (l.v192.wrapping_add(180_i64));
            l.sizeb = (l.v192 as u64);
            l.s = (l.v192.wrapping_add(313_i64));
            l.v194 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s))));
            l.v195 = -1_i64;
            return Some(727);
        }
        727 => {
            return Some(if (l.v194 == 0_i64) { 728 } else { 734 });
        }
        728 => {
            l.v195 = l.s;
            return Some(729);
        }
        729 => {
            return Some(if (l.v369 == 0_i64) { 730 } else { 732 });
        }
        730 => {
            return Some(746);
        }
        731 => {
            return Some(732);
        }
        732 => {
            l.v369 = (l.v369 as i64).wrapping_sub(1_i64) as i64;
            l.v192 = ((l.sizeb as i64).wrapping_add(((8_i64.wrapping_mul(l.v195)).wrapping_add(632_i64))));
            return Some(726);
        }
        733 => {
            return Some(734);
        }
        734 => {
            l.v196 = (l.v193.wrapping_add(12_i64));
            l.v197 = ((l.v193.wrapping_add(2_i64)) as u64);
            l.v198 = (((l.v197 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v197 as i64) >= 3_i64) { 735 } else { 736 });
        }
        735 => {
            l.v197 = (3_i64 as u64);
            return Some(736);
        }
        736 => {
            l.v199 = ((l.v198 as i64).wrapping_neg());
            l.v200 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v193.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v200 as i64) != 0_i64) { 737 } else { 738 });
        }
        737 => {
            l.v199 = (l.v200 as i64);
            return Some(738);
        }
        738 => {
            l.v201 = (((if (l.v199 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v199 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v195 = (l.v195 as i64).wrapping_add(1_i64) as i64;
            l.v194 = (l.v194 as i64).wrapping_sub(24_i64);
            l.v193 = l.v196;
            return Some(if ((l.v201 as i64) == 1_i64) { 727 } else { 739 });
        }
        739 => {
            return Some(if ((l.v201 as i64) != 0_i64) { 740 } else { 742 });
        }
        740 => {
            return Some(729);
        }
        741 => {
            return Some(742);
        }
        742 => {
            l.v202 = (32_i64.wrapping_mul(l.v195));
            l.v203 = l.srce;
            return Some(if ((((l.sizeb as i64).wrapping_add(l.v202)) == 3_i64) && (((l.v202.wrapping_add(((l.sizeb as i64).wrapping_add(24_i64)))) == 3_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v202.wrapping_add(((l.sizeb as i64).wrapping_add(16_i64))))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64))) { 743 } else { 745 });
        }
        743 => {
            l.v208 = l.v355;
            return Some(752);
        }
        744 => {
            return Some(745);
        }
        745 => {
            return Some(746);
        }
        746 => {
            let _ = ((l.v374.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v205 = (l.v366.wrapping_add(0_i64));
            l.v206 = ((l.v391 as i64).wrapping_add(0_i64));
            return Some(if ((l.v366.wrapping_add(0_i64)) == (l.v372.wrapping_add(0_i64))) { 747 } else { 748 });
        }
        747 => {
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            l.v206 = (l.v372.wrapping_add(1_i64));
            return Some(748);
        }
        748 => {
            l.v207 = (48_i64.wrapping_mul((((l.v366.wrapping_add(0_i64)) as u32) as i64)));
            let _ = ((l.v206.wrapping_add((l.v207.wrapping_add(16_i64)))), (l.v381.wrapping_add(1_i64)));
            let _ = ((l.v206.wrapping_add(l.v207)), _mm_loadu_si128(&[l.v380]));
            let _ = ((l.v206.wrapping_add((l.v207.wrapping_add(24_i64)))), 1_i64);
            let _ = ((l.v206.wrapping_add((l.v207.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v366.wrapping_add(0_i64)), (l.v205.wrapping_add(1_i64)));
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), (l.v205.wrapping_add(1_i64)));
            l.v203 = ((l.v371.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v208 = ((l.v371.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(if (l.v203 == 0_i64) { 749 } else { 751 });
        }
        749 => {
            return Some(771);
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(752);
        }
        752 => {
            l.v356 = l.v208;
            return Some(753);
        }
        753 => {
            l.v209 = (l.v203.wrapping_add(180_i64));
            l.srcf = l.v203;
            l.sizec = ((l.v203.wrapping_add(313_i64)) as u64);
            l.v210 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.sizec as i64)))));
            l.v211 = -1_i64;
            return Some(754);
        }
        754 => {
            return Some(if (l.v210 == 0_i64) { 755 } else { 761 });
        }
        755 => {
            l.v211 = (l.sizec as i64);
            return Some(756);
        }
        756 => {
            return Some(if (l.v356 == 0_i64) { 757 } else { 759 });
        }
        757 => {
            return Some(771);
        }
        758 => {
            return Some(759);
        }
        759 => {
            l.v356 = (l.v356 as i64).wrapping_sub(1_i64) as i64;
            l.v203 = (l.srcf.wrapping_add(((4_i64.wrapping_mul(l.v211)).wrapping_add(316_i64))));
            return Some(753);
        }
        _ => None,
    }
}

// split-helper 20/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part19(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            l.v212 = (l.v209.wrapping_add(12_i64));
            l.v213 = ((l.v209.wrapping_add(2_i64)) as u64);
            l.v214 = (((l.v213 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v213 as i64) >= 3_i64) { 762 } else { 763 });
        }
        762 => {
            l.v213 = (3_i64 as u64);
            return Some(763);
        }
        763 => {
            l.v215 = ((l.v214 as i64).wrapping_neg());
            l.v216 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v209.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v216 as i64) != 0_i64) { 764 } else { 765 });
        }
        764 => {
            l.v215 = (l.v216 as i64);
            return Some(765);
        }
        765 => {
            l.v217 = (((if (l.v215 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v215 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v211 = (l.v211 as i64).wrapping_add(1_i64) as i64;
            l.v210 = (l.v210 as i64).wrapping_sub(24_i64);
            l.v209 = l.v212;
            return Some(if ((l.v217 as i64) == 1_i64) { 754 } else { 766 });
        }
        766 => {
            return Some(if ((l.v217 as i64) != 0_i64) { 767 } else { 769 });
        }
        767 => {
            return Some(756);
        }
        768 => {
            return Some(769);
        }
        769 => {
            l.v218 = (16_i64.wrapping_mul(l.v211));
            return Some(if (((((l.srcf.wrapping_add(l.v218)) as u8) as i64) != 2_i64) || ({ let _ = (if ({ let _ = ({ l.v219 = (l.srcf.wrapping_add(l.v218)); (l.v219 as i64) }); ((l.srcf.wrapping_add((l.v218.wrapping_add(4_i64)))) == 0_i64) }) { ({ let _ = ({ l.v219 = (l.v219.wrapping_add(2_i64)); (l.v219 as i64) }); ({ let _ = 0_i64; (if (l.v219 != 0_i64) { 1_i64 } else { 0_i64 }) }) }) } else { ({ let _ = 0_i64; 0_i64 }) }); (!(0_i64 != 0_i64)) })) { 770 } else { 778 });
        }
        770 => {
            return Some(771);
        }
        771 => {
            l.v250 = malloc(&[0_i64]);
            return Some(if (l.v250 != 0_i64) { 772 } else { 776 });
        }
        772 => {
            let _ = qmemcpy(&[(l.v250.wrapping_add(1_i64)), (" a positive integer".as_ptr() as i64), 19_i64]);
            let _ = (l.v250, _mm_loadu_si128(&[0_i64]));
            l.v252 = (l.v366.wrapping_add(0_i64));
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(if ((l.v366.wrapping_add(0_i64)) == (l.v372.wrapping_add(0_i64))) { 773 } else { 774 });
        }
        773 => {
            l.v316 = l.v250;
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            l.v250 = l.v316;
            return Some(774);
        }
        774 => {
            l.v253 = (l.v372.wrapping_add(1_i64));
            l.v254 = (48_i64.wrapping_mul((((l.v366.wrapping_add(0_i64)) as u32) as i64)));
            let _ = (((l.v372.wrapping_add(1_i64)).wrapping_add(l.v254)), 35_i64);
            let _ = ((l.v253.wrapping_add((l.v254.wrapping_add(8_i64)))), l.v250);
            let _ = ((l.v253.wrapping_add((l.v254.wrapping_add(16_i64)))), 35_i64);
            let _ = ((l.v253.wrapping_add((l.v254.wrapping_add(24_i64)))), 1_i64);
            l.v187 = (l.v252.wrapping_add(1_i64));
            let _ = ((l.v253.wrapping_add((l.v254.wrapping_add(32_i64)))), 0_i64);
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), l.v187);
            l.v8 = 2_i64;
            return Some(792);
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(580);
        }
        777 => {
            return Some(778);
        }
        778 => {
            return Some(if (l.v219 <= 2_i64) { 779 } else { 786 });
        }
        779 => {
            l.v8 = 2_i64;
            l.v187 = (l.v366.wrapping_add(0_i64));
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(if (l.v219 != 2_i64) { 780 } else { 785 });
        }
        780 => {
            let _ = ((((l.v389.wrapping_add(0_i64)) as u32) as i64), l.v219);
            l.v380 = l.v389;
            let _ = ((l.v381.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v381.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v382.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v382.wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v366.wrapping_add(0_i64)) == (l.v372.wrapping_add(0_i64))) { 781 } else { 783 });
        }
        781 => {
            return Some(788);
        }
        782 => {
            return Some(783);
        }
        783 => {
            return Some(790);
        }
        784 => {
            return Some(785);
        }
        785 => {
            return Some(791);
        }
        786 => {
            let _ = ((((l.v389.wrapping_add(0_i64)) as u32) as i64), l.v219);
            l.v380 = l.v389;
            let _ = ((l.v381.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v381.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v382.wrapping_add(0_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v187 = (l.v366.wrapping_add(0_i64));
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(if ((l.v366.wrapping_add(0_i64)) == (l.v372.wrapping_add(0_i64))) { 787 } else { 789 });
        }
        787 => {
            return Some(788);
        }
        788 => {
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            return Some(789);
        }
        789 => {
            return Some(790);
        }
        790 => {
            l.v244 = (l.v372.wrapping_add(1_i64));
            l.v245 = (48_i64.wrapping_mul(l.v187));
            let _ = (((l.v372.wrapping_add(1_i64)).wrapping_add((l.v245.wrapping_add(16_i64)))), ((l.v375 as i64).wrapping_add(0_i64)));
            let _ = ((l.v244.wrapping_add(l.v245)), _mm_loadu_si128(&[l.v374]));
            let _ = ((l.v244.wrapping_add((l.v245.wrapping_add(24_i64)))), 1_i64);
            l.v187 = (l.v187 as i64).wrapping_add(1_i64) as i64;
            let _ = ((l.v244.wrapping_add((l.v245.wrapping_add(32_i64)))), 0_i64);
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), l.v187);
            l.v8 = (((l.v389.wrapping_add(0_i64)) as u32) as i64);
            return Some(791);
        }
        791 => {
            return Some(792);
        }
        792 => {
            l.v255 = ((l.v243.wrapping_add(1_i64)) as u64);
            l.srch = (l.v8 as i32);
            return Some(if ((l.v255 as i64) != 0_i64) { 793 } else { 865 });
        }
        793 => {
            l.v256 = (l.v243.wrapping_add(3_i64));
            return Some(if (l.v256 != 0_i64) { 794 } else { 864 });
        }
        794 => {
            l.v257 = ((l.v243.wrapping_add(2_i64)) as u64);
            l.v258 = (0_i64 as u64);
            return Some(795);
        }
        795 => {
            return Some(if true { 796 } else { 856 });
        }
        796 => {
            return Some(if ((l.v258 as i64) != 0_i64) { 797 } else { 802 });
        }
        797 => {
            return Some(if ((l.v257 as i64) < ((l.v258 as i64).wrapping_add(626_i64))) { 798 } else { 800 });
        }
        798 => {
            return Some(816);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part20(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(820);
        }
        801 => {
            return Some(802);
        }
        802 => {
            return Some(if ((l.v257 as i64) == 0_i64) { 803 } else { 805 });
        }
        803 => {
            l.v258 = ((l.v255 as i64) as u64);
            return Some(814);
        }
        804 => {
            return Some(805);
        }
        805 => {
            l.v258 = ((l.v255 as i64) as u64);
            return Some(if (((l.v257 as i64) & 7_i64) == 0_i64) { 806 } else { 808 });
        }
        806 => {
            return Some(856);
        }
        807 => {
            return Some(808);
        }
        808 => {
            l.v263 = 0_i64;
            return Some(809);
        }
        809 => {
            l.v258 = (((l.v258 as i64).wrapping_add(632_i64)) as u64);
            l.v263 = (l.v263 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v257 as i64) & 7_i64) != l.v263) { 809 } else { 810 });
        }
        810 => {
            l.v264 = (((l.v257 as i64).wrapping_sub(l.v263)) as u64);
            return Some(if ((l.v257 as i64) >= 8_i64) { 811 } else { 813 });
        }
        811 => {
            return Some(861);
        }
        812 => {
            return Some(813);
        }
        813 => {
            return Some(814);
        }
        814 => {
            l.v257 = (0_i64 as u64);
            l.v255 = (0_i64 as u64);
            return Some(if (((l.v258 as i64).wrapping_add(626_i64)) != 0_i64) { 815 } else { 818 });
        }
        815 => {
            return Some(816);
        }
        816 => {
            l.v261 = ((l.v258 as i64) as u64);
            l.v262 = ((l.v257 as i64) as u64);
            return Some(824);
        }
        817 => {
            return Some(818);
        }
        818 => {
            return Some(819);
        }
        819 => {
            return Some(820);
        }
        820 => {
            l.v261 = (((l.v258 as i64).wrapping_add(352_i64)) as u64);
            return Some(if ((l.v261 as i64) == 0_i64) { 821 } else { 822 });
        }
        821 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(822);
        }
        822 => {
            l.v255 = (l.v255 as i64).wrapping_add(1_i64) as u64;
            l.v262 = (((l.v258 as i64).wrapping_add(624_i64)) as u64);
            l.v258 = (((l.v258 as i64).wrapping_add(352_i64)) as u64);
            return Some(if ((l.v262 as i64) >= ((l.v261 as i64).wrapping_add(626_i64))) { 819 } else { 823 });
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(if ((l.v255 as i64) != 0_i64) { 825 } else { 840 });
        }
        825 => {
            l.v265 = ((l.v261 as i64).wrapping_add(((8_i64.wrapping_mul((l.v262 as i64))).wrapping_add(640_i64))));
            return Some(if (((l.v255 as i64) & 7_i64) != 0_i64) { 826 } else { 834 });
        }
        826 => {
            l.v266 = 0_i64;
            return Some(827);
        }
        827 => {
            l.v258 = (l.v265 as u64);
            l.v265 = (l.v265.wrapping_add(632_i64));
            l.v266 = (l.v266 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v255 as i64) & 7_i64) != l.v266) { 827 } else { 828 });
        }
        828 => {
            l.v267 = (((l.v255 as i64).wrapping_sub(l.v266)) as u64);
            return Some(if ((l.v255 as i64) >= 8_i64) { 829 } else { 833 });
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(831);
        }
        831 => {
            l.v258 = ((((((((l.v265.wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)) as u64);
            l.v265 = ((l.v258 as i64).wrapping_add(632_i64));
            l.v267 = ((l.v267 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v267 as i64) != 0_i64) { 830 } else { 832 });
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(838);
        }
        834 => {
            l.v267 = ((l.v255 as i64) as u64);
            return Some(if ((l.v255 as i64) >= 8_i64) { 835 } else { 837 });
        }
        835 => {
            return Some(831);
        }
        836 => {
            return Some(837);
        }
        837 => {
            return Some(838);
        }
        838 => {
            l.v257 = (0_i64 as u64);
            return Some(841);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part21(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            l.v257 = (((l.v262 as i64).wrapping_add(1_i64)) as u64);
            l.v258 = ((l.v261 as i64) as u64);
            return Some(841);
        }
        841 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v261 as i64).wrapping_add(((24_i64.wrapping_mul((l.v262 as i64))).wrapping_add(360_i64)))));
            l.v268 = ((l.v261 as i64).wrapping_add(((24_i64.wrapping_mul((l.v262 as i64))).wrapping_add(368_i64))));
            l.v269 = ((l.v261 as i64).wrapping_add(((24_i64.wrapping_mul((l.v262 as i64))).wrapping_add(376_i64))));
            return Some(if (l.v269 == 3_i64) { 842 } else { 848 });
        }
        842 => {
            return Some(if ((bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) && (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64)) { 843 } else { 847 });
        }
        843 => {
            return Some(844);
        }
        844 => {
            let _ = ((l.v374.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v374.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v187 == (l.v372.wrapping_add(0_i64))) { 845 } else { 846 });
        }
        845 => {
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            return Some(846);
        }
        846 => {
            l.v260 = (l.v372.wrapping_add(1_i64));
            l.v8 = (48_i64.wrapping_mul(l.v187));
            let _ = (((l.v372.wrapping_add(1_i64)).wrapping_add((l.v8.wrapping_add(16_i64)))), (l.v381.wrapping_add(1_i64)));
            let _ = ((l.v260.wrapping_add(l.v8)), _mm_loadu_si128(&[l.v380]));
            let _ = ((l.v260.wrapping_add((l.v8.wrapping_add(24_i64)))), 1_i64);
            let _ = ((l.v260.wrapping_add((l.v8.wrapping_add(32_i64)))), 0_i64);
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(847);
        }
        847 => {
            return Some(852);
        }
        848 => {
            return Some(if ((l.v269 != 6_i64) || ((bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) && ((bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) && (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64)))) { 849 } else { 851 });
        }
        849 => {
            return Some(844);
        }
        850 => {
            return Some(851);
        }
        851 => {
            return Some(852);
        }
        852 => {
            l.v255 = (0_i64 as u64);
            l.v256 = (l.v256 as i64).wrapping_sub(1_i64) as i64;
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(if (l.v256 == 0_i64) { 853 } else { 855 });
        }
        853 => {
            return Some(866);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(795);
        }
        856 => {
            l.v264 = ((l.v257 as i64) as u64);
            return Some(if ((l.v257 as i64) < 8_i64) { 857 } else { 859 });
        }
        857 => {
            return Some(814);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(860);
        }
        860 => {
            return Some(861);
        }
        861 => {
            l.v258 = ((((((((((l.v258 as i64).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)) as u64);
            l.v264 = ((l.v264 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v264 as i64) != 0_i64) { 860 } else { 862 });
        }
        862 => {
            return Some(814);
        }
        863 => {
            return Some(864);
        }
        864 => {
            return Some(865);
        }
        865 => {
            return Some(866);
        }
        866 => {
            l.v387 = (((((l.v387 as i64) >> 32) << 32) | (((l.srch as i64) as u32) as i64)));
            l.v380 = -1_i64;
            let _ = ((l.v382.wrapping_add(0_i64)), -1_i64);
            l.v384 = -1_i64;
            let _ = ((((((l.v389.wrapping_add(2_i64)) as u64) >> 16) as u8) as i64), 1_i64);
            let _ = ((((l.v389.wrapping_add(2_i64)) as u16) as i64), 2_i64);
            l.j = (0_i64 as u64);
            return Some(867);
        }
        867 => {
            return Some(if ((l.j as i64) != 3_i64) { 868 } else { 946 });
        }
        868 => {
            l.v185 = (l.v243.wrapping_add(1_i64));
            return Some(if (l.v185 == 0_i64) { 870 } else { 872 });
        }
        869 => {
            l.j = (l.j as i64).wrapping_add(1_i64) as u64;
            return Some(867);
        }
        870 => {
            return Some(867);
        }
        871 => {
            return Some(872);
        }
        872 => {
            let _ = ((l.v366.wrapping_add(0_i64)), l.v187);
            l.sizee = ((l.j as i64) as u64);
            l.v369 = ((l.v389.wrapping_add(2_i64)).wrapping_add((l.j as i64)));
            l.v272 = l.v185;
            l.v273 = (0_i64.wrapping_add((0_i64.wrapping_add(l.v369))));
            l.v274 = (l.v243.wrapping_add(2_i64));
            return Some(873);
        }
        873 => {
            l.v275 = (l.v272.wrapping_add(180_i64));
            l.srci = l.v272;
            l.v358 = (l.v272.wrapping_add(313_i64));
            l.v276 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v358))));
            l.v277 = -1_i64;
            return Some(874);
        }
        874 => {
            return Some(if (l.v276 == 0_i64) { 875 } else { 881 });
        }
        875 => {
            l.v277 = l.v358;
            l.v8 = l.srci;
            l.v284 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v284 as i64) != 0_i64) { 876 } else { 878 });
        }
        876 => {
            return Some(944);
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(879);
        }
        879 => {
            l.v272 = (l.v8.wrapping_add(((8_i64.wrapping_mul(l.v277)).wrapping_add(632_i64))));
            return Some(873);
        }
        _ => None,
    }
}

// split-helper 23/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part22(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e94500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            l.v278 = (l.v275.wrapping_add(12_i64));
            l.v279 = ((l.v275.wrapping_add(2_i64)) as u64);
            l.v280 = (((l.v279 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v279 as i64) >= 6_i64) { 882 } else { 883 });
        }
        882 => {
            l.v279 = (6_i64 as u64);
            return Some(883);
        }
        883 => {
            l.v281 = ((l.v280 as i64).wrapping_neg());
            l.v282 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v275.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v282 as i64) != 0_i64) { 884 } else { 885 });
        }
        884 => {
            l.v281 = (l.v282 as i64);
            return Some(885);
        }
        885 => {
            l.v283 = (((if (l.v281 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v281 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v277 = (l.v277 as i64).wrapping_add(1_i64) as i64;
            l.v276 = (l.v276 as i64).wrapping_sub(24_i64);
            l.v275 = l.v278;
            return Some(if ((l.v283 as i64) == 1_i64) { 874 } else { 886 });
        }
        886 => {
            return Some(if ((l.v283 as i64) != 0_i64) { 887 } else { 891 });
        }
        887 => {
            l.v8 = l.srci;
            l.v284 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v284 as i64) != 0_i64)) { 888 } else { 890 });
        }
        888 => {
            return Some(879);
        }
        889 => {
            return Some(890);
        }
        890 => {
            return Some(943);
        }
        891 => {
            l.v285 = (16_i64.wrapping_mul(l.v277));
            l.v8 = l.srci;
            return Some(if ((((l.srci.wrapping_add(l.v285)) as u8) as i64) != 3_i64) { 892 } else { 903 });
        }
        892 => {
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(if ((((l.srci.wrapping_add(l.v285)) as u8) as i64) != 0_i64) { 893 } else { 901 });
        }
        893 => {
            l.v286 = (0_i64.wrapping_add(l.v369));
            l.v287 = malloc(&[0_i64]);
            l.v289 = (l.v366.wrapping_add(0_i64));
            l.j = ((l.sizee as i64) as u64);
            return Some(if (l.v287 == 0_i64) { 894 } else { 897 });
        }
        894 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(895);
        }
        895 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(896);
        }
        896 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(897);
        }
        897 => {
            let _ = (l.v287, _mm_loadu_si128(&[0_i64]));
            return Some(if (l.v289 == (l.v372.wrapping_add(0_i64))) { 898 } else { 899 });
        }
        898 => {
            l.v290 = l.v287;
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            l.v287 = l.v290;
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(899);
        }
        899 => {
            l.v271 = (0_i64.wrapping_add(l.v286));
            l.v8 = (l.v372.wrapping_add(1_i64));
            l.v185 = (48_i64.wrapping_mul(l.v289));
            let _ = (((l.v372.wrapping_add(1_i64)).wrapping_add(l.v185)), 16_i64);
            let _ = ((l.v8.wrapping_add((l.v185.wrapping_add(8_i64)))), l.v287);
            let _ = ((l.v8.wrapping_add((l.v185.wrapping_add(16_i64)))), 16_i64);
            return Some(928);
        }
        900 => {
            return Some(901);
        }
        901 => {
            return Some(934);
        }
        902 => {
            return Some(903);
        }
        903 => {
            l.v8 = (l.srci.wrapping_add(l.v285));
            l.v185 = (l.srci.wrapping_add((l.v285.wrapping_add(12_i64))));
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(if (l.v185 == 0_i64) { 904 } else { 906 });
        }
        904 => {
            return Some(934);
        }
        905 => {
            return Some(906);
        }
        906 => {
            l.v291 = (l.v8.wrapping_add(16_i64));
            l.v292 = 0_i64;
            l.v293 = 2305992542795080704_i64;
            return Some(907);
        }
        907 => {
            l.v294 = ((l.v291.wrapping_add(l.v292)) as u32);
            l.v295 = ((if ((l.v294 as i64) < 123_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v296 = ((if (((l.v294 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v294 as i64) >= 65_i64) { 908 } else { 909 });
        }
        908 => {
            l.v296 = ((if ((l.v294 as i64) < 91_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(909);
        }
        909 => {
            return Some(if ((l.v294 as i64) < 97_i64) { 910 } else { 911 });
        }
        910 => {
            l.v295 = ((l.v296 as i64) != 0_i64);
            return Some(911);
        }
        911 => {
            return Some(if ((!((l.v295 as i64) != 0_i64)) && (((l.v294 as i64) > 61_i64) || (!(_bittest64(&[l.v293, (l.v291.wrapping_add(l.v292))]) != 0_i64)))) { 912 } else { 914 });
        }
        912 => {
            return Some(922);
        }
        913 => {
            return Some(914);
        }
        914 => {
            l.v292 = (l.v292 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v185 != l.v292) { 907 } else { 915 });
        }
        915 => {
            let _ = sub_e94500(&[0_i64, 0_i64, 0_i64]);
            l.v297 = (l.v374.wrapping_add(0_i64));
            return Some(if ((l.v374.wrapping_add(0_i64)) == -1_i64) { 916 } else { 918 });
        }
        916 => {
            return Some(922);
        }
        917 => {
            return Some(918);
        }
        918 => {
            l.v298 = (l.v374.wrapping_add(1_i64));
            l.v299 = ((l.v375 as i64).wrapping_add(0_i64));
            let _ = sub_34ea90(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64))]);
            return Some(if ((((l.v374.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 919 } else { 930 });
        }
        919 => {
            return Some(if (l.v297 != 0_i64) { 920 } else { 921 });
        }
        _ => None,
    }
}

// split-helper 24/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part23(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c2360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            let _ = free(&[0_i64]);
            return Some(921);
        }
        921 => {
            return Some(922);
        }
        922 => {
            l.v300 = (0_i64.wrapping_add(l.v369));
            l.v301 = malloc(&[0_i64]);
            return Some(if (l.v301 == 0_i64) { 923 } else { 925 });
        }
        923 => {
            return Some(895);
        }
        924 => {
            return Some(925);
        }
        925 => {
            let _ = (l.v301, _mm_loadu_si128(&[0_i64]));
            let _ = (((l.v301.wrapping_add(1_i64)).wrapping_add(0_i64)), 4047968968095327333_i64);
            l.v289 = (l.v366.wrapping_add(0_i64));
            l.j = ((l.sizee as i64) as u64);
            return Some(if ((l.v366.wrapping_add(0_i64)) == (l.v372.wrapping_add(0_i64))) { 926 } else { 927 });
        }
        926 => {
            l.v304 = l.v301;
            let _ = sub_1c2360(&[0_i64, 0_i64]);
            l.v301 = l.v304;
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(927);
        }
        927 => {
            l.v271 = (0_i64.wrapping_add(l.v300));
            l.v8 = (l.v372.wrapping_add(1_i64));
            l.v185 = (48_i64.wrapping_mul((l.v366.wrapping_add(0_i64))));
            let _ = (((l.v372.wrapping_add(1_i64)).wrapping_add(l.v185)), 24_i64);
            let _ = ((l.v8.wrapping_add((l.v185.wrapping_add(8_i64)))), l.v301);
            let _ = ((l.v8.wrapping_add((l.v185.wrapping_add(16_i64)))), 24_i64);
            return Some(928);
        }
        928 => {
            let _ = ((l.v8.wrapping_add((l.v185.wrapping_add(24_i64)))), l.v271);
            let _ = ((l.v8.wrapping_add((l.v185.wrapping_add(32_i64)))), 6_i64);
            let _ = ((l.v8.wrapping_add((l.v185.wrapping_add(40_i64)))), 0_i64);
            l.v187 = (l.v289.wrapping_add(1_i64));
            let _ = (((l.v373 as i64).wrapping_add(0_i64)), l.v187);
            return Some(867);
        }
        929 => {
            return Some(930);
        }
        930 => {
            let _ = sub_a05910(&[0_i64, 0_i64]);
            return Some(if (l.v185 == 0_i64) { 931 } else { 936 });
        }
        931 => {
            return Some(if (l.v297 != 0_i64) { 932 } else { 933 });
        }
        932 => {
            let _ = free(&[0_i64]);
            return Some(933);
        }
        933 => {
            return Some(934);
        }
        934 => {
            l.v187 = (l.v366.wrapping_add(0_i64));
            return Some(945);
        }
        935 => {
            return Some(936);
        }
        936 => {
            l.v303 = l.v382;
            return Some(if (l.v369 != 0_i64) { 937 } else { 940 });
        }
        937 => {
            l.v303 = l.v384;
            return Some(if (l.v369 != 1_i64) { 938 } else { 939 });
        }
        938 => {
            l.v303 = l.v380;
            return Some(939);
        }
        939 => {
            return Some(940);
        }
        940 => {
            return Some(if (l.v303 > 0_i64) { 941 } else { 942 });
        }
        941 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(942);
        }
        942 => {
            let _ = (l.v303, l.v297);
            let _ = ((l.v303.wrapping_add(1_i64)), l.v298);
            let _ = ((l.v303.wrapping_add(2_i64)), l.v299);
            return Some(943);
        }
        943 => {
            return Some(944);
        }
        944 => {
            l.v187 = (l.v366.wrapping_add(0_i64));
            l.v243 = (l.v371.wrapping_add(0_i64));
            return Some(945);
        }
        945 => {
            l.j = ((l.sizee as i64) as u64);
            return Some(867);
        }
        946 => {
            return Some(if (l.v187 != 0_i64) { 947 } else { 955 });
        }
        947 => {
            l.v186 = (l.v372.wrapping_add(0_i64));
            l.v183 = (l.v372.wrapping_add(1_i64));
            return Some(if (l.v380 > 0_i64) { 948 } else { 949 });
        }
        948 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(949);
        }
        949 => {
            return Some(if ((l.v382.wrapping_add(0_i64)) > 0_i64) { 950 } else { 951 });
        }
        950 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(951);
        }
        951 => {
            return Some(if (l.v384 > 0_i64) { 952 } else { 953 });
        }
        952 => {
            let _ = free(&[l.ptr]);
            return Some(953);
        }
        953 => {
            return Some(959);
        }
        954 => {
            return Some(955);
        }
        955 => {
            l.v8 = l.v380;
            l.v183 = (l.v381.wrapping_add(1_i64));
            l.v186 = (l.v381.wrapping_add(0_i64));
            l.v187 = (l.v382.wrapping_add(0_i64));
            l.v305 = (l.v382.wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            l.v3 = l.v384;
            l.s = l.ptr;
            l.size = ((l.v386 as i64) as u64);
            l.srcg = l.v387;
            l.v306 = l.v380;
            return Some(if ((l.v372.wrapping_add(0_i64)) != 0_i64) { 956 } else { 957 });
        }
        956 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v8 = l.v306;
            return Some(957);
        }
        957 => {
            return Some(if (l.v8 == -3_i64) { 958 } else { 974 });
        }
        958 => {
            return Some(959);
        }
        959 => {
            return Some(if (l.v187 != 0_i64) { 960 } else { 972 });
        }
        _ => None,
    }
}

// split-helper 25/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part24(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6ca30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6cb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            let _ = ((l.v371.wrapping_add(0_i64)), l.v186);
            l.v307 = l.v187;
            l.v380 = 0_i64;
            let _ = (l.v381, 1_i64);
            return Some(if (sub_e6ca30(&[0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 962 } else { 970 });
        }
        962 => {
            l.srcj = l.v380;
            l.v308 = (l.v381 as u128);
            l.v309 = (l.v183.wrapping_add(8_i64));
            return Some(963);
        }
        963 => {
            return Some(if ((l.v309.wrapping_sub(1_i64)) != 0_i64) { 964 } else { 965 });
        }
        964 => {
            let _ = free(&[0_i64]);
            return Some(965);
        }
        965 => {
            l.v309 = (l.v309 as i64).wrapping_add(6_i64);
            l.v307 = (l.v307 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v307 != 0_i64) { 963 } else { 966 });
        }
        966 => {
            return Some(if ((l.v371.wrapping_add(0_i64)) != 0_i64) { 967 } else { 968 });
        }
        967 => {
            let _ = free(&[0_i64]);
            return Some(968);
        }
        968 => {
            l.v310 = l.srcj;
            return Some(1050);
        }
        969 => {
            return Some(970);
        }
        970 => {
            return Some(971);
        }
        971 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(972);
        }
        972 => {
            return Some(973);
        }
        973 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(974);
        }
        974 => {
            let _ = ((l.v392.wrapping_add(0_i64)), l.v305);
            return Some(if (l.v8 == -2_i64) { 975 } else { 977 });
        }
        975 => {
            return Some(517);
        }
        976 => {
            return Some(977);
        }
        977 => {
            l.v370 = l.v183;
            let _ = ((l.v371.wrapping_add(0_i64)), l.v186);
            let _ = ((l.v366.wrapping_add(0_i64)), l.v187);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), l.v3);
            return Some(if (l.v8 == -1_i64) { 978 } else { 980 });
        }
        978 => {
            return Some(993);
        }
        979 => {
            return Some(980);
        }
        980 => {
            let _ = sub_e6cb60(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v312 = (l.v381.wrapping_add(0_i64));
            l.v313 = ((l.v381.wrapping_add(0_i64)).wrapping_add((48_i64.wrapping_mul((l.v381.wrapping_add(1_i64))))));
            return Some(if ((l.v381.wrapping_add(1_i64)) != 0_i64) { 981 } else { 982 });
        }
        981 => {
            l.v314 = ((l.v381.wrapping_add(0_i64)).wrapping_add(48_i64));
            l.v315 = (l.v381.wrapping_add(0_i64));
            let _ = ((l.v376 as i64), ((l.v381.wrapping_add(0_i64)).wrapping_add(5_i64)));
            l.v375 = (((l.v381.wrapping_add(0_i64)).wrapping_add(24_i64)) as i128);
            let _ = (l.v374, _mm_loadu_si128(&[((l.v381.wrapping_add(0_i64)).wrapping_add(8_i64))]));
            return Some(983);
        }
        982 => {
            l.v315 = -1_i64;
            l.v314 = (l.v381.wrapping_add(0_i64));
            return Some(983);
        }
        983 => {
            l.v318 = l.v380;
            l.v319 = ((-6148914691236517205_i64.wrapping_mul((l.v313.wrapping_sub(l.v314)))) as u128);
            l.v320 = ((if (l.v313 == l.v314) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v8 = l.v306;
            return Some(if (!((l.v320 as i64) != 0_i64)) { 984 } else { 989 });
        }
        984 => {
            l.v321 = (((l.v319 as i64).wrapping_add(1_i64)).wrapping_shr((5_i64 as u32)));
            l.v322 = (l.v314.wrapping_add(8_i64));
            return Some(985);
        }
        985 => {
            return Some(if ((l.v322.wrapping_sub(1_i64)) != 0_i64) { 986 } else { 987 });
        }
        986 => {
            let _ = free(&[0_i64]);
            l.v8 = l.v306;
            return Some(987);
        }
        987 => {
            l.v322 = (l.v322 as i64).wrapping_add(6_i64);
            l.v321 = (l.v321 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v321 != 0_i64) { 985 } else { 988 });
        }
        988 => {
            return Some(989);
        }
        989 => {
            return Some(if (l.v318 != 0_i64) { 990 } else { 991 });
        }
        990 => {
            let _ = free(&[0_i64]);
            l.v8 = l.v306;
            return Some(991);
        }
        991 => {
            l.v323 = l.v315;
            l.v3 = ((l.v391 as i64).wrapping_add(0_i64));
            return Some(if (l.v315 == -1_i64) { 992 } else { 1038 });
        }
        992 => {
            return Some(993);
        }
        993 => {
            return Some(if ((l.v366.wrapping_add(0_i64)) == -1_i64) { 994 } else { 996 });
        }
        994 => {
            return Some(1009);
        }
        995 => {
            return Some(996);
        }
        996 => {
            let _ = sub_e6cb60(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v324 = (l.v381.wrapping_add(0_i64));
            l.v325 = ((l.v381.wrapping_add(0_i64)).wrapping_add((48_i64.wrapping_mul((l.v381.wrapping_add(1_i64))))));
            return Some(if ((l.v381.wrapping_add(1_i64)) != 0_i64) { 997 } else { 998 });
        }
        997 => {
            l.v326 = ((l.v381.wrapping_add(0_i64)).wrapping_add(48_i64));
            l.v369 = (l.v381.wrapping_add(0_i64));
            let _ = ((l.v376 as i64), ((l.v381.wrapping_add(0_i64)).wrapping_add(5_i64)));
            l.v375 = (((l.v381.wrapping_add(0_i64)).wrapping_add(24_i64)) as i128);
            let _ = (l.v374, _mm_loadu_si128(&[((l.v381.wrapping_add(0_i64)).wrapping_add(8_i64))]));
            return Some(999);
        }
        998 => {
            l.v369 = -1_i64;
            l.v326 = (l.v381.wrapping_add(0_i64));
            return Some(999);
        }
        999 => {
            l.v327 = l.v380;
            l.v319 = ((-6148914691236517205_i64.wrapping_mul((l.v325.wrapping_sub(l.v326)))) as u128);
            l.v320 = ((if (l.v325 == l.v326) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v8 = l.v306;
            return Some(if (!((l.v320 as i64) != 0_i64)) { 1000 } else { 1005 });
        }
        _ => None,
    }
}

// split-helper 26/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part25(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6ca30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e6cb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v328 = (((l.v319 as i64).wrapping_add(1_i64)).wrapping_shr((5_i64 as u32)));
            l.v329 = (l.v326.wrapping_add(8_i64));
            return Some(1001);
        }
        1001 => {
            return Some(if ((l.v329.wrapping_sub(1_i64)) != 0_i64) { 1002 } else { 1003 });
        }
        1002 => {
            let _ = free(&[0_i64]);
            l.v8 = l.v306;
            return Some(1003);
        }
        1003 => {
            l.v329 = (l.v329 as i64).wrapping_add(6_i64);
            l.v328 = (l.v328 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v328 != 0_i64) { 1001 } else { 1004 });
        }
        1004 => {
            return Some(1005);
        }
        1005 => {
            return Some(if (l.v327 != 0_i64) { 1006 } else { 1007 });
        }
        1006 => {
            let _ = free(&[0_i64]);
            l.v8 = l.v306;
            return Some(1007);
        }
        1007 => {
            l.v323 = l.v369;
            l.v3 = ((l.v391 as i64).wrapping_add(0_i64));
            return Some(if (l.v369 == -1_i64) { 1008 } else { 1037 });
        }
        1008 => {
            return Some(1009);
        }
        1009 => {
            return Some(if (l.v3 == -1_i64) { 1010 } else { 1012 });
        }
        1010 => {
            return Some(1025);
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            let _ = sub_e6cb60(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v330 = (l.v381.wrapping_add(0_i64));
            l.v331 = ((l.v381.wrapping_add(0_i64)).wrapping_add((48_i64.wrapping_mul((l.v381.wrapping_add(1_i64))))));
            return Some(if ((l.v381.wrapping_add(1_i64)) != 0_i64) { 1013 } else { 1014 });
        }
        1013 => {
            l.v332 = ((l.v381.wrapping_add(0_i64)).wrapping_add(48_i64));
            l.v333 = (l.v381.wrapping_add(0_i64));
            let _ = ((l.v376 as i64), ((l.v381.wrapping_add(0_i64)).wrapping_add(5_i64)));
            l.v375 = (((l.v381.wrapping_add(0_i64)).wrapping_add(24_i64)) as i128);
            let _ = (l.v374, _mm_loadu_si128(&[((l.v381.wrapping_add(0_i64)).wrapping_add(8_i64))]));
            return Some(1015);
        }
        1014 => {
            l.v333 = -1_i64;
            l.v332 = (l.v381.wrapping_add(0_i64));
            return Some(1015);
        }
        1015 => {
            l.v334 = l.v380;
            l.v319 = ((-6148914691236517205_i64.wrapping_mul((l.v331.wrapping_sub(l.v332)))) as u128);
            l.v320 = ((if (l.v331 == l.v332) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v8 = l.v306;
            return Some(if (!((l.v320 as i64) != 0_i64)) { 1016 } else { 1021 });
        }
        1016 => {
            l.v335 = (((l.v319 as i64).wrapping_add(1_i64)).wrapping_shr((5_i64 as u32)));
            l.v336 = (l.v332.wrapping_add(8_i64));
            return Some(1017);
        }
        1017 => {
            return Some(if ((l.v336.wrapping_sub(1_i64)) != 0_i64) { 1018 } else { 1019 });
        }
        1018 => {
            let _ = free(&[0_i64]);
            l.v8 = l.v306;
            return Some(1019);
        }
        1019 => {
            l.v336 = (l.v336 as i64).wrapping_add(6_i64);
            l.v335 = (l.v335 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v335 != 0_i64) { 1017 } else { 1020 });
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            return Some(if (l.v334 != 0_i64) { 1022 } else { 1023 });
        }
        1022 => {
            let _ = free(&[0_i64]);
            l.v8 = l.v306;
            return Some(1023);
        }
        1023 => {
            l.v323 = l.v333;
            l.v3 = ((l.v391 as i64).wrapping_add(0_i64));
            return Some(if (l.v333 == -1_i64) { 1024 } else { 1036 });
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            return Some(if (l.v8 == -3_i64) { 1026 } else { 1028 });
        }
        1026 => {
            l.v310 = (l.v371.wrapping_add(0_i64));
            l.v308 = (__PAIR128__(&[(l.v366.wrapping_add(0_i64)), l.v370]) as u128);
            return Some(1050);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            l.v25 = (l.v366.wrapping_add(0_i64));
            l.v5 = (l.v371.wrapping_add(0_i64));
            let _ = (0_i64, l.v370);
            return Some(if ((l.v8 != -2_i64) && ((l.v3 & (l.v8 & (l.v366.wrapping_add(0_i64)))) != -1_i64)) { 1029 } else { 1034 });
        }
        1029 => {
            return Some(if ((l.v366.wrapping_add(0_i64)) == -3_i64) { 1030 } else { 1032 });
        }
        1030 => {
            l.v310 = (l.v392.wrapping_add(0_i64));
            l.v308 = (__PAIR128__(&[l.v3, 0_i64]) as u128);
            return Some(1050);
        }
        1031 => {
            return Some(1032);
        }
        1032 => {
            l.v357 = (0_i64 as i8);
            return Some(515);
        }
        1033 => {
            return Some(1034);
        }
        1034 => {
            return Some(517);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            return Some(1037);
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            l.v380 = l.v323;
            l.v337 = (_mm_load_si128(&[(l.v375 as i64)]) as i128);
            let _ = (l.v381, _mm_load_si128(&[l.v374]));
            let _ = (l.v382, (l.v337 as i64));
            let _ = (0_i64, (l.v376 as i64));
            let _ = ((l.v389.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v389.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v389.wrapping_add(2_i64)), 0_i64);
            return Some(if (sub_e6ca30(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v319 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]) != 0_i64) { 1039 } else { 1041 });
        }
        1039 => {
            return Some(971);
        }
        _ => None,
    }
}

// split-helper 27/27 | addr=0x1051290 | source=crates/kr-script/src/delivery.rs:114 | blocks=1040..1051
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1051290_part26(l: &mut Locals1051290, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            return Some(1041);
        }
        1041 => {
            l.v310 = (l.v389.wrapping_add(0_i64));
            l.v308 = ((l.v389.wrapping_add(1_i64)) as u128);
            return Some(if (l.v323 != 0_i64) { 1042 } else { 1043 });
        }
        1042 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(1043);
        }
        1043 => {
            return Some(if (l.v306 > 0_i64) { 1044 } else { 1045 });
        }
        1044 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(1045);
        }
        1045 => {
            return Some(if ((l.v366.wrapping_add(0_i64)) > 0_i64) { 1046 } else { 1047 });
        }
        1046 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(1047);
        }
        1047 => {
            return Some(if (l.v3 > 0_i64) { 1048 } else { 1049 });
        }
        1048 => {
            let _ = free(&[0_i64]);
            return Some(1049);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            l.v311 = l.v393;
            let _ = (l.v393, l.v310);
            let _ = ((l.v311.wrapping_add(8_i64)), (l.v308 as i64));
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1051290 | size=15279B | source=crates/kr-script/src/delivery.rs:114
// attributed_module=kr_script::delivery | attr_crate=kr-script | attr_source=crates/kr-script/src/delivery.rs:114 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1051290(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut l = Locals1051290 {
        a1,
        a2,
        a3,
        i: 0_i64,
        j: 0_u64,
        ptr: 0_i64,
        s: 0_i64,
        s1: 0_i128,
        si128: 0_i128,
        size: 0_u64,
        sizea: 0_u64,
        sizeb: 0_u64,
        sizec: 0_u64,
        sized: 0_u64,
        sizee: 0_u64,
        src: 0_i64,
        srca: 0_i64,
        srcb: 0_i64,
        srcc: 0_i64,
        srcd: 0_i64,
        srce: 0_i64,
        srcf: 0_i64,
        srcg: 0_i64,
        srch: 0_i32,
        srci: 0_i64,
        srcj: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i8,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i128,
        v108: 0.0_f64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i32,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_u64,
        v115: 0_i64,
        v116: 0_i128,
        v119: 0_u64,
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
        v132: 0_i64,
        v133: 0_i8,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i8,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_u64,
        v14: 0_u64,
        v140: 0_i64,
        v142: 0_i128,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_u64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_u64,
        v150: false,
        v151: 0_i64,
        v152: 0_i32,
        v153: 0_i32,
        v154: 0_i8,
        v155: 0_i32,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_u64,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_i32,
        v170: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i8,
        v177: 0_u64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i8,
        v180: 0_i128,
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
        v197: 0_u64,
        v198: 0_u64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i32,
        v201: 0_i8,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_u64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_i32,
        v217: 0_i8,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_u64,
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
        v230: 0_u64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i32,
        v240: 0_i64,
        v241: 0_i64,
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
        v255: 0_u64,
        v256: 0_i64,
        v257: 0_u64,
        v258: 0_u64,
        v259: 0_i64,
        v26: 0_u64,
        v260: 0_i64,
        v261: 0_u64,
        v262: 0_u64,
        v263: 0_i64,
        v264: 0_u64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_u64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_u64,
        v28: 0_i64,
        v280: 0_u64,
        v281: 0_i64,
        v282: 0_i32,
        v283: 0_i8,
        v284: false,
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
        v294: 0_u32,
        v295: false,
        v296: false,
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
        v308: 0_u128,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_u64,
        v318: 0_i64,
        v319: 0_u128,
        v32: 0_u64,
        v320: false,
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
        v336: 0_i64,
        v337: 0_i128,
        v338: 0_i64,
        v34: 0_i64,
        v35: 0_i32,
        v350: 0_u64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i8,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i8,
        v358: 0_i64,
        v36: 0_i8,
        v366: 0_i64,
        v368: 0_i8,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i128,
        v374: 0_i64,
        v375: 0_i128,
        v376: 0_i128,
        v377: 0_i64,
        v378: 0_i8,
        v379: 0_i64,
        v38: 0_u64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v384: 0_i64,
        v386: 0_u64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i8,
        v391: 0_i128,
        v392: 0_i64,
        v393: 0_i64,
        v395: 0_u64,
        v396: 0_i64,
        v398: 0_i32,
        v399: 0_i64,
        v40: 0_i64,
        v400: 0_i128,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i32,
        v48: 0_i8,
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
        v59: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i8,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v78: 0_i8,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_u64,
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
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1051290_part0(&mut l, _pc),
            1 => sub_1051290_part1(&mut l, _pc),
            2 => sub_1051290_part2(&mut l, _pc),
            3 => sub_1051290_part3(&mut l, _pc),
            4 => sub_1051290_part4(&mut l, _pc),
            5 => sub_1051290_part5(&mut l, _pc),
            6 => sub_1051290_part6(&mut l, _pc),
            7 => sub_1051290_part7(&mut l, _pc),
            8 => sub_1051290_part8(&mut l, _pc),
            9 => sub_1051290_part9(&mut l, _pc),
            10 => sub_1051290_part10(&mut l, _pc),
            11 => sub_1051290_part11(&mut l, _pc),
            12 => sub_1051290_part12(&mut l, _pc),
            13 => sub_1051290_part13(&mut l, _pc),
            14 => sub_1051290_part14(&mut l, _pc),
            15 => sub_1051290_part15(&mut l, _pc),
            16 => sub_1051290_part16(&mut l, _pc),
            17 => sub_1051290_part17(&mut l, _pc),
            18 => sub_1051290_part18(&mut l, _pc),
            19 => sub_1051290_part19(&mut l, _pc),
            20 => sub_1051290_part20(&mut l, _pc),
            21 => sub_1051290_part21(&mut l, _pc),
            22 => sub_1051290_part22(&mut l, _pc),
            23 => sub_1051290_part23(&mut l, _pc),
            24 => sub_1051290_part24(&mut l, _pc),
            25 => sub_1051290_part25(&mut l, _pc),
            26 => sub_1051290_part26(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
