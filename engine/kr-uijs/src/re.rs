// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-uijs/src/re.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=793 | chunks=20
#[allow(dead_code)]
struct Locals1398D50 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u32,
    dest: i64,
    i: i64,
    n: i64,
    na: f64,
    nb: f64,
    nc: i64,
    nd: i64,
    ne: i64,
    nf: i64,
    ng: i64,
    ptr: i64,
    s1: i64,
    s1a: i32,
    s1b: i32,
    s1c: i32,
    s1d: i32,
    s1e: i32,
    s1f: i32,
    s1g: i32,
    s1h: i32,
    s1i: i32,
    s1j: i32,
    s1k: i32,
    si128: i128,
    size: i64,
    src: i64,
    v10: i8,
    v100: i64,
    v101: i64,
    v102: i32,
    v103: i32,
    v105: i128,
    v106: i128,
    v107: i8,
    v108: i64,
    v109: i32,
    v11: i128,
    v110: u32,
    v111: u8,
    v112: f64,
    v113: i64,
    v114: i64,
    v115: i8,
    v116: i64,
    v117: i128,
    v118: i64,
    v119: i8,
    v120: i128,
    v121: i128,
    v122: i128,
    v123: i8,
    v124: i32,
    v125: i64,
    v126: u64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: u64,
    v132: i32,
    v133: i32,
    v134: i32,
    v135: i32,
    v136: u8,
    v137: i64,
    v138: u64,
    v139: i64,
    v14: i128,
    v140: u32,
    v141: u32,
    v142: u32,
    v143: u64,
    v144: u64,
    v145: u64,
    v146: u64,
    v147: i32,
    v148: u64,
    v149: i64,
    v15: u64,
    v150: i64,
    v151: u64,
    v152: u64,
    v153: i64,
    v154: i8,
    v155: u32,
    v156: i32,
    v157: i64,
    v158: u64,
    v159: i8,
    v16: i64,
    v160: i64,
    v161: u64,
    v162: i64,
    v163: u64,
    v164: u64,
    v165: i64,
    v166: u64,
    v167: u64,
    v168: u64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: u64,
    v172: u64,
    v173: u64,
    v174: u64,
    v175: i64,
    v176: u64,
    v177: u64,
    v178: i64,
    v179: u64,
    v18: i64,
    v180: u64,
    v181: u64,
    v182: u64,
    v183: u64,
    v184: u64,
    v185: i64,
    v186: u64,
    v187: u64,
    v188: i64,
    v189: u64,
    v19: i64,
    v190: u64,
    v191: i64,
    v192: u64,
    v193: u64,
    v194: u64,
    v195: i8,
    v196: u32,
    v197: i8,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i32,
    v201: u64,
    v202: i32,
    v203: i64,
    v204: i8,
    v205: u32,
    v206: i8,
    v207: i32,
    v208: i64,
    v209: i32,
    v21: i64,
    v210: i64,
    v211: i32,
    v212: i64,
    v213: i32,
    v214: i64,
    v215: u64,
    v216: u32,
    v217: i32,
    v218: i64,
    v219: u64,
    v22: i64,
    v220: u32,
    v221: u64,
    v222: i32,
    v223: i64,
    v224: u64,
    v225: u32,
    v226: i32,
    v227: i64,
    v228: i32,
    v229: i64,
    v23: i64,
    v230: u64,
    v231: i32,
    v232: i64,
    v233: u64,
    v234: u64,
    v235: i128,
    v236: i64,
    v237: i64,
    v238: f64,
    v239: i128,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v245: i128,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: u64,
    v250: i64,
    v251: i128,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i128,
    v258: i64,
    v259: i64,
    v26: u64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v266: i128,
    v268: i64,
    v269: i64,
    v27: u64,
    v270: i64,
    v271: i128,
    v272: i128,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i32,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i128,
    v29: u64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v295: i128,
    v297: i64,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i128,
    v302: i128,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: u64,
    v310: i64,
    v311: u64,
    v32: i64,
    v33: i64,
    v333: i64,
    v335: i64,
    v336: i64,
    v337: i128,
    v338: i128,
    v339: i128,
    v34: u64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i128,
    v344: i64,
    v345: i64,
    v347: i64,
    v348: i128,
    v349: i64,
    v35: u64,
    v350: i8,
    v351: i128,
    v352: i64,
    v354: i64,
    v355: i128,
    v357: i128,
    v358: i128,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i128,
    v363: i64,
    v365: i128,
    v366: i64,
    v367: i128,
    v368: i128,
    v369: i128,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v376: i64,
    v377: i128,
    v378: i128,
    v379: i128,
    v38: i64,
    v380: i128,
    v381: i128,
    v382: i128,
    v383: i64,
    v384: i128,
    v385: i128,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: u64,
    v390: i64,
    v391: i64,
    v392: i128,
    v393: i128,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i128,
    v40: u64,
    v400: i64,
    v401: i64,
    v402: i8,
    v404: i64,
    v405: i128,
    v406: i128,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i128,
    v412: i128,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: u64,
    v50: u64,
    v51: i64,
    v52: i64,
    v53: u64,
    v55: i64,
    v56: i64,
    v57: i128,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i128,
    v61: u64,
    v62: i128,
    v64: i64,
    v65: i32,
    v66: bool,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: f64,
    v71: f64,
    v72: i64,
    v74: i64,
    v75: f64,
    v76: i64,
    v77: u8,
    v78: f64,
    v79: u64,
    v8: u64,
    v80: u64,
    v81: u64,
    v82: u64,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: u64,
    v89: i64,
    v9: u64,
    v90: i128,
    v91: i128,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i128,
    v99: u64,
    _ret: i64,
}

// split-helper 1/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part0(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_136d550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m512i v356;
            // __m256i v403;
            let _ = sub_136d550(&[0_i64, 0_i64]);
            l.v10 = ((l.v402 as i64) as i8);
            return Some(if ((l.v402 as i64) != -1_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v404.wrapping_add(23_i64)));
            l.v11 = (_mm_loadu_si128(&[l.v404]) as i128);
            let _ = ((l.a1.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(33_i64)), (l.v11 as i64));
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v404.wrapping_add(15_i64)));
            let _ = (l.a1, (l.v10 as i64));
            l._ret = l.a1;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v13 = ((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64));
            l.v374 = ((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64));
            let _ = (l.v373, ((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)));
            l.v14 = (_mm_loadu_si128(&[((0_i64.wrapping_add(3_i64)).wrapping_add(7_i64))]) as i128);
            let _ = (l.ptr, (l.v14 as i64));
            l.v15 = ((l.v404.wrapping_add(15_i64)) as u64);
            l.v376 = (l.v404.wrapping_add(15_i64));
            l.v16 = (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)).wrapping_add(8_i64));
            return Some(if ((((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)).wrapping_add(8_i64)) < 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(475);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v370 = l.a3;
            l.v363 = l.a1;
            l.v17 = (l.v373.wrapping_add(1_i64));
            l.v18 = (l.ptr.wrapping_add(1_i64));
            l.n = ((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64));
            return Some(if (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)) == -8_i64) { 7 } else { 8 });
        }
        7 => {
            l.v19 = (0_i64.wrapping_add(1_i64));
            return Some(12);
        }
        8 => {
            l.v19 = malloc(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64))]); 0_i64 }).wrapping_add(8_i64))]);
            return Some(if (l.v19 == 0_i64) { 9 } else { 11 });
        }
        9 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(193);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v13 = l.n;
            return Some(12);
        }
        12 => {
            l.v20 = -9187201950435737472_i64;
            let _ = ((l.v333.wrapping_add(0_i64)), l.v16);
            let _ = ((l.v333.wrapping_add(1_i64)), l.v19);
            let _ = ((l.size.wrapping_add(0_i64)), 0_i64);
            l.v352 = 0_i64;
            l.src = (0_i64.wrapping_add(1_i64));
            let _ = (l.v354, 0_i64);
            return Some(if ((l.v15 as i64) <= 15_i64) { 13 } else { 38 });
        }
        13 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(167);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v21 = 0_i64;
            l.v22 = 0_i64;
            return Some(17);
        }
        17 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(l.v22)) != 105_i64) { 18 } else { 22 });
        }
        18 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 19 } else { 21 });
        }
        19 => {
            l.v6 = 1_i64;
            return Some(25);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(17);
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = (0_i64.wrapping_add(1_i64));
            l.v13 = l.n;
            l.v6 = l.src;
            let _ = (l.src, 105_i64);
            let _ = (l.v354, 1_i64);
            return Some(if ((l.v15 as i64) <= 15_i64) { 24 } else { 33 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v23 = 0_i64;
            return Some(26);
        }
        26 => {
            return Some(if ((l.v18.wrapping_add(l.v23)) != 109_i64) { 27 } else { 31 });
        }
        27 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(111);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(26);
        }
        31 => {
            return Some(108);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v24 = ((l.v18.wrapping_add(7_i64)) & -8_i64);
            l.v25 = ((l.v24.wrapping_sub(l.v18)) as u64);
            return Some(if (l.v24 != l.v18) { 34 } else { 36 });
        }
        34 => {
            return Some(71);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(85);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v24 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(7_i64)) & -8_i64);
            l.v25 = ((l.v24.wrapping_sub((l.ptr.wrapping_add(1_i64)))) as u64);
            return Some(if (l.v24 != (l.ptr.wrapping_add(1_i64))) { 39 } else { 50 });
        }
        39 => {
            l.v28 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part1(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(l.v28)) != 105_i64) { 41 } else { 48 });
        }
        41 => {
            return Some(if ((l.v25 as i64) == 0_i64) { 42 } else { 47 });
        }
        42 => {
            l.v26 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            l.v27 = (((((l.ptr.wrapping_add(1_i64)).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.ptr.wrapping_add(1_i64)))) as u64);
            return Some(if ((l.v25 as i64) > ((l.v15 as i64).wrapping_sub(16_i64))) { 43 } else { 45 });
        }
        43 => {
            return Some(57);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(52);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(40);
        }
        48 => {
            return Some(23);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v26 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            l.v27 = (0_i64 as u64);
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v9 = ((((l.ptr.wrapping_add(1_i64)).wrapping_add(((l.v27 as i64).wrapping_add(8_i64)))) ^ 7595718147998050665_i64) as u64);
            return Some(if ((((l.v9 as i64) | (72340172838076672_i64.wrapping_sub((l.v9 as i64)))) & ((((l.ptr.wrapping_add(1_i64)).wrapping_add((l.v27 as i64))) | (72340172838076672_i64.wrapping_sub((((l.ptr.wrapping_add(1_i64)).wrapping_add((l.v27 as i64))) ^ 7595718147998050665_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(56);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v27 = ((l.v27 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v27 as i64) <= (l.v26 as i64)) { 51 } else { 56 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v6 = 1_i64;
            l.v29 = (((l.v15 as i64).wrapping_sub((l.v27 as i64))) as u64);
            return Some(if ((l.v15 as i64) != (l.v27 as i64)) { 58 } else { 69 });
        }
        58 => {
            l.v32 = ((l.ptr.wrapping_add(1_i64)).wrapping_add((l.v27 as i64)));
            l.v21 = 0_i64;
            l.v9 = (0_i64 as u64);
            return Some(59);
        }
        59 => {
            return Some(if ((l.v32.wrapping_add((l.v9 as i64))) != 105_i64) { 60 } else { 67 });
        }
        60 => {
            return Some(if ((l.v29 as i64) == 0_i64) { 61 } else { 66 });
        }
        61 => {
            return Some(if (l.v24 != (l.ptr.wrapping_add(1_i64))) { 62 } else { 64 });
        }
        62 => {
            return Some(71);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(85);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(59);
        }
        67 => {
            return Some(23);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v21 = 0_i64;
            return Some(if (l.v24 != (l.ptr.wrapping_add(1_i64))) { 70 } else { 84 });
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v8 = ((l.v25 as i64) as u64);
            return Some(if ((l.v15 as i64) < (l.v25 as i64)) { 72 } else { 73 });
        }
        72 => {
            l.v8 = ((l.v15 as i64) as u64);
            return Some(73);
        }
        73 => {
            l.v7 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if ((l.v18.wrapping_add(l.v7)) != 109_i64) { 75 } else { 82 });
        }
        75 => {
            return Some(if ((l.v8 as i64) == 0_i64) { 76 } else { 81 });
        }
        76 => {
            l.v30 = l.v21;
            l.v31 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v8 as i64) > ((l.v15 as i64).wrapping_sub(16_i64))) { 77 } else { 79 });
        }
        77 => {
            return Some(92);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(86);
        }
        _ => None,
    }
}

// split-helper 3/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part2(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(74);
        }
        82 => {
            return Some(108);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v30 = l.v21;
            l.v31 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            l.v8 = (0_i64 as u64);
            return Some(86);
        }
        86 => {
            l.v9 = (7885078839350357357_i64 as u64);
            return Some(87);
        }
        87 => {
            return Some(if (((((l.v18.wrapping_add(((l.v8 as i64).wrapping_add(8_i64)))) ^ 7885078839350357357_i64) | (72340172838076672_i64.wrapping_sub(((l.v18.wrapping_add(((l.v8 as i64).wrapping_add(8_i64)))) ^ 7885078839350357357_i64)))) & (((l.v18.wrapping_add((l.v8 as i64))) | (72340172838076672_i64.wrapping_sub(((l.v18.wrapping_add((l.v8 as i64))) ^ 7885078839350357357_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(91);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v8 = ((l.v8 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v8 as i64) <= (l.v31 as i64)) { 87 } else { 91 });
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v7 = ((l.v15 as i64).wrapping_sub((l.v8 as i64)));
            return Some(if ((l.v15 as i64) == (l.v8 as i64)) { 93 } else { 98 });
        }
        93 => {
            l.v13 = l.n;
            l.v21 = l.v30;
            return Some(if (l.v24 != l.v18) { 94 } else { 96 });
        }
        94 => {
            return Some(122);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(136);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v8 = ((l.v8 as i64).wrapping_add(l.v18) as u64);
            l.v9 = (0_i64 as u64);
            l.v13 = l.n;
            l.v21 = l.v30;
            return Some(99);
        }
        99 => {
            return Some(if (((l.v8 as i64).wrapping_add((l.v9 as i64))) != 109_i64) { 100 } else { 107 });
        }
        100 => {
            return Some(if (l.v7 == 0_i64) { 101 } else { 106 });
        }
        101 => {
            return Some(if (l.v24 != l.v18) { 102 } else { 104 });
        }
        102 => {
            return Some(122);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(136);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(99);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if (l.v352 == l.v21) { 109 } else { 110 });
        }
        109 => {
            l.v308 = l.v21;
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = l.v308;
            l.v13 = l.n;
            l.v6 = l.src;
            return Some(110);
        }
        110 => {
            let _ = ((l.v21.wrapping_add(l.v6)), 109_i64);
            l.v21 = (l.v21.wrapping_add(1_i64));
            let _ = (l.v354, l.v21);
            return Some(111);
        }
        111 => {
            return Some(if ((l.v15 as i64) <= 15_i64) { 112 } else { 120 });
        }
        112 => {
            l.v38 = 0_i64;
            return Some(113);
        }
        113 => {
            return Some(if ((l.v18.wrapping_add(l.v38)) != 115_i64) { 114 } else { 118 });
        }
        114 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(145);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(113);
        }
        118 => {
            return Some(157);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part3(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v25 = ((((l.v18.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v18)) as u64);
            return Some(if (((l.v18.wrapping_add(7_i64)) & -8_i64) != l.v18) { 121 } else { 135 });
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(if ((l.v15 as i64) < (l.v25 as i64)) { 123 } else { 124 });
        }
        123 => {
            l.v25 = ((l.v15 as i64) as u64);
            return Some(124);
        }
        124 => {
            l.v33 = 0_i64;
            return Some(125);
        }
        125 => {
            return Some(if ((l.v18.wrapping_add(l.v33)) != 115_i64) { 126 } else { 133 });
        }
        126 => {
            return Some(if ((l.v25 as i64) == 0_i64) { 127 } else { 132 });
        }
        127 => {
            l.v34 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v25 as i64) > ((l.v15 as i64).wrapping_sub(16_i64))) { 128 } else { 130 });
        }
        128 => {
            return Some(143);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(137);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(125);
        }
        133 => {
            return Some(157);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v34 = (((l.v15 as i64).wrapping_sub(16_i64)) as u64);
            l.v25 = (0_i64 as u64);
            return Some(137);
        }
        137 => {
            l.v6 = 8319119876378817395_i64;
            return Some(138);
        }
        138 => {
            l.v8 = (((l.v18.wrapping_add(((l.v25 as i64).wrapping_add(8_i64)))) ^ 8319119876378817395_i64) as u64);
            l.v7 = ((l.v8 as i64) | (72340172838076672_i64.wrapping_sub((l.v8 as i64))));
            l.v9 = ((l.v7 & (((l.v18.wrapping_add((l.v25 as i64))) | (72340172838076672_i64.wrapping_sub(((l.v18.wrapping_add((l.v25 as i64))) ^ 8319119876378817395_i64)))) & -9187201950435737472_i64)) as u64);
            return Some(if ((l.v9 as i64) != -9187201950435737472_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(142);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v25 = ((l.v25 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v25 as i64) <= (l.v34 as i64)) { 138 } else { 142 });
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v35 = (((l.v15 as i64).wrapping_sub((l.v25 as i64))) as u64);
            return Some(if ((l.v35 as i64) == 0_i64) { 144 } else { 150 });
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(if (l.v21 == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(167);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(160);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v36 = (l.v18.wrapping_add((l.v25 as i64)));
            l.v37 = 0_i64;
            return Some(151);
        }
        151 => {
            return Some(if ((l.v36.wrapping_add(l.v37)) != 115_i64) { 152 } else { 156 });
        }
        152 => {
            return Some(if ((l.v35 as i64) == 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(145);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(151);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if (l.v352 == l.v21) { 158 } else { 159 });
        }
        158 => {
            l.v307 = l.v21;
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = l.v307;
            return Some(159);
        }
        159 => {
            let _ = ((l.v21.wrapping_add(l.src)), 115_i64);
            l.v21 = (l.v21.wrapping_add(1_i64));
            let _ = (l.v354, l.v21);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part4(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v39 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(1_i64))) { 161 } else { 162 });
        }
        161 => {
            l.v304 = l.v21;
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = l.v304;
            l.v39 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(162);
        }
        162 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v39 as i64))), 16168_i64);
            l.v40 = (((l.v39 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v40 as i64));
            l.v41 = l.src;
            l.v42 = (l.v333.wrapping_add(0_i64));
            return Some(if (l.v21 > ((l.v333.wrapping_add(0_i64)).wrapping_sub((l.v40 as i64)))) { 163 } else { 164 });
        }
        163 => {
            l.v305 = l.src;
            l.v306 = l.v21;
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = l.v306;
            l.v41 = l.v305;
            l.v42 = (l.v333.wrapping_add(0_i64));
            l.v40 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(164);
        }
        164 => {
            l.v43 = (l.v333.wrapping_add(1_i64));
            l.v20 = l.v21;
            let _ = memcpy(&[((0_i64.wrapping_add(1_i64)).wrapping_add((l.v40 as i64))), 0_i64, 0_i64]);
            l.v44 = ((l.v20.wrapping_add((l.v40 as i64))) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v44 as i64));
            return Some(if (l.v42 == (l.v44 as i64)) { 165 } else { 166 });
        }
        165 => {
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v43 = (l.v333.wrapping_add(1_i64));
            return Some(166);
        }
        166 => {
            let _ = ((l.v43.wrapping_add((l.v44 as i64))), 41_i64);
            let _ = ((l.size.wrapping_add(0_i64)), ((l.v44 as i64).wrapping_add(1_i64)));
            l.v13 = l.n;
            return Some(167);
        }
        167 => {
            return Some(if (l.v13 == 0_i64) { 168 } else { 174 });
        }
        168 => {
            l.v47 = (l.v333.wrapping_add(0_i64));
            l.v48 = (l.v333.wrapping_add(1_i64));
            l.v49 = ((l.size.wrapping_add(0_i64)) as u64);
            l.na = (l.size as f64);
            return Some(if (l.v352 == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(442);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            let _ = free(&[0_i64]);
            let _ = ((l.v49 as i64), (l.na as i64));
            return Some(442);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v45 = (l.v17.wrapping_add(l.v13));
            l.a3 = l.v17;
            return Some(if ((l.a3 & 128_i64) != 0_i64) { 175 } else { 182 });
        }
        175 => {
            l.v109 = ((l.a3 & 31_i64) as i32);
            l.v6 = ((l.v17.wrapping_add(1_i64)) & 63_i64);
            return Some(if (l.a3 <= 223_i64) { 176 } else { 177 });
        }
        176 => {
            l.v46 = (l.v17.wrapping_add(2_i64));
            l.a3 = (l.v6 | ((l.v109 as i64).wrapping_shl((6_i64 as u32))));
            return Some(181);
        }
        177 => {
            l.v6 = (l.v6.wrapping_shl((6_i64 as u32)));
            l.v110 = ((l.v6 | ((l.v17.wrapping_add(2_i64)) & 63_i64)) as u32);
            return Some(if (l.a3 < 240_i64) { 178 } else { 179 });
        }
        178 => {
            l.v46 = (l.v17.wrapping_add(3_i64));
            l.a3 = (((l.v109 as i64).wrapping_shl((12_i64 as u32))) | (l.v110 as i64));
            return Some(180);
        }
        179 => {
            l.v111 = ((l.v17.wrapping_add(3_i64)) as u8);
            l.v46 = (l.v17.wrapping_add(4_i64));
            l.a3 = ((((l.v109 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v110 as i64).wrapping_shl((6_i64 as u32))) | ((l.v111 as i64) & 63_i64)));
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(183);
        }
        182 => {
            l.v46 = (l.v17.wrapping_add(1_i64));
            return Some(183);
        }
        183 => {
            l.v125 = ((l.v45.wrapping_sub(l.v46)) & 3_i64);
            l.v126 = ((((l.v45.wrapping_sub(l.v46)).wrapping_shr((2_i64 as u32))).wrapping_sub(((if (l.v125 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))) as u64);
            l.v127 = 3_i64;
            return Some(if ((l.v126 as i64) >= 4_i64) { 184 } else { 185 });
        }
        184 => {
            l.v127 = (((l.v45.wrapping_sub(l.v46)).wrapping_shr((2_i64 as u32))).wrapping_sub(((if (l.v125 == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64))));
            return Some(185);
        }
        185 => {
            l.v16 = ((4_i64.wrapping_mul(l.v127)).wrapping_add(4_i64));
            return Some(if (((l.v126 as i64) > 4611686018427387902_i64) || (l.v16 > 9223372036854775804_i64)) { 186 } else { 188 });
        }
        186 => {
            return Some(475);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(if ((4_i64.wrapping_mul(l.v127)) == -4_i64) { 189 } else { 191 });
        }
        189 => {
            l.v130 = 0_i64;
            l.v20 = 0_i64;
            return Some(196);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v128 = l.v45;
            l.v129 = malloc(&[((0_i64.wrapping_mul(l.v127)).wrapping_add(4_i64))]);
            return Some(if (l.v129 == 0_i64) { 192 } else { 195 });
        }
        192 => {
            return Some(193);
        }
        193 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(481);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v130 = l.v129;
            l.v20 = (l.v127.wrapping_add(1_i64));
            l.v45 = l.v128;
            return Some(196);
        }
        196 => {
            let _ = (l.v130, l.a3);
            let _ = (l.dest, l.v20);
            let _ = ((l.dest.wrapping_add(8_i64)), l.v130);
            let _ = ((l.dest.wrapping_add(16_i64)), 1_i64);
            l.v131 = (1_i64 as u64);
            return Some(if (l.v46 == l.v45) { 197 } else { 198 });
        }
        197 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(212);
        }
        198 => {
            l.v20 = l.dest;
            return Some(199);
        }
        199 => {
            l.v132 = (l.v46 as i32);
            return Some(if (((l.v132 as i64) & 128_i64) == 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part5(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v46 = (l.v46 as i64).wrapping_add(1_i64) as i64;
            return Some(208);
        }
        201 => {
            l.v133 = (((l.v132 as i64) & 31_i64) as i32);
            l.v134 = (((l.v46.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v132 as i64) <= 223_i64) { 202 } else { 203 });
        }
        202 => {
            l.v46 = (l.v46 as i64).wrapping_add(2_i64);
            l.v132 = (((l.v134 as i64) | ((l.v133 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(207);
        }
        203 => {
            l.v135 = ((((l.v134 as i64).wrapping_shl((6_i64 as u32))) | ((l.v46.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v132 as i64) < 240_i64) { 204 } else { 205 });
        }
        204 => {
            l.v46 = (l.v46 as i64).wrapping_add(3_i64);
            l.v132 = ((((l.v133 as i64).wrapping_shl((12_i64 as u32))) | (l.v135 as i64)) as i32);
            return Some(206);
        }
        205 => {
            l.v136 = ((l.v46.wrapping_add(3_i64)) as u8);
            l.v46 = (l.v46 as i64).wrapping_add(4_i64);
            l.v132 = (((((l.v133 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v135 as i64).wrapping_shl((6_i64 as u32))) | ((l.v136 as i64) & 63_i64))) as i32);
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(if ((l.v131 as i64) == l.dest) { 209 } else { 210 });
        }
        209 => {
            l.v137 = l.v45;
            let _ = sub_1e5100(&[0_i64, 0_i64, ({ let _ = ((({ let _ = (0_i64, [((l.v45.wrapping_sub(l.v46)).wrapping_shr((2_i64 as u32)))]); 0_i64 }).wrapping_sub(((if (((l.v45.wrapping_sub(l.v46)) & 3_i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub(1_i64)))).wrapping_add(1_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) })]);
            l.v45 = l.v137;
            l.v130 = (l.dest.wrapping_add(8_i64));
            return Some(210);
        }
        210 => {
            let _ = ((l.v130.wrapping_add(0_i64)), (l.v132 as i64));
            let _ = ((l.dest.wrapping_add(16_i64)), (l.v131 as i64));
            return Some(if (l.v46 != l.v45) { 199 } else { 211 });
        }
        211 => {
            l.v130 = (l.dest.wrapping_add(8_i64));
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | (((if (l.dest == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(212);
        }
        212 => {
            l.v138 = (0_i64 as u64);
            l.v139 = l.dest;
            l.v140 = (0_i64 as u32);
            return Some(213);
        }
        213 => {
            l.v141 = ((l.v130.wrapping_add((l.v138 as i64))) as u32);
            return Some(if (((l.v141 as i64) == 92_i64) && (((l.v138 as i64).wrapping_add(1_i64)) < (l.v131 as i64))) { 214 } else { 334 });
        }
        214 => {
            l.v142 = ((l.v130.wrapping_add(((l.v138 as i64).wrapping_add(1_i64)))) as u32);
            l.v143 = ((l.v8 as i64) as u64);
            l.v8 = ((l.v130.wrapping_add((l.v138 as i64))) as u64);
            return Some(match (l.v142 as i64) {
                0_i64 => 216, /* unrecovered variant at 0x1398d50 */
                _ => 307, /* unrecovered default arm at 0x1398d50 */
            });
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v144 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(1_i64))) { 217 } else { 218 });
        }
        217 => {
            l.v217 = (l.v7 as i32);
            l.v218 = l.v139;
            l.v20 = (l.v140 as i64);
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (l.v20 as u32);
            l.v139 = l.v218;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v217 as i64) as u32) as i64)));
            l.v144 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(218);
        }
        218 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v144 as i64))), 11612_i64);
            return Some(251);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v172 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v333.wrapping_add(0_i64)) == (l.size.wrapping_add(0_i64))) { 221 } else { 222 });
        }
        221 => {
            l.s1f = (l.v7 as i32);
            l.v219 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v20 = l.v139;
            l.v220 = ((l.v140 as i64) as u32);
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = ((l.v220 as i64) as u32);
            l.v139 = l.v20;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1f as i64) as u32) as i64)));
            l.v172 = ((l.v219 as i64) as u64);
            return Some(222);
        }
        222 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v172 as i64))), 47_i64);
            l.v49 = (((l.v172 as i64).wrapping_add(1_i64)) as u64);
            return Some(331);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v171 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(3_i64))) { 225 } else { 226 });
        }
        225 => {
            l.v211 = (l.v7 as i32);
            l.v212 = l.v139;
            l.v20 = (l.v140 as i64);
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (l.v20 as u32);
            l.v139 = l.v212;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v211 as i64) as u32) as i64)));
            l.v171 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(226);
        }
        226 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v171 as i64))), 808482908_i64);
            l.v49 = (((l.v171 as i64).wrapping_add(4_i64)) as u64);
            return Some(331);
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
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(246);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part6(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_139c9b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (((l.v140 as i64) & 1_i64) == 0_i64) { 241 } else { 245 });
        }
        241 => {
            l.v182 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(1_i64))) { 242 } else { 243 });
        }
        242 => {
            l.v226 = (l.v7 as i32);
            l.v227 = l.v139;
            l.v20 = (l.v140 as i64);
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (l.v20 as u32);
            l.v139 = l.v227;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v226 as i64) as u32) as i64)));
            l.v182 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(243);
        }
        243 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v182 as i64))), 24155_i64);
            l.v183 = (((l.v182 as i64).wrapping_add(2_i64)) as u64);
            return Some(260);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v144 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v333.wrapping_add(0_i64)) == (l.size.wrapping_add(0_i64))) { 247 } else { 248 });
        }
        247 => {
            l.s1b = (l.v7 as i32);
            l.v20 = (l.size.wrapping_add(0_i64));
            l.v198 = l.v139;
            let _ = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v140 as i64));
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64) as u32);
            l.v139 = l.v198;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1b as i64) as u32) as i64)));
            l.v144 = (l.v20 as u64);
            return Some(248);
        }
        248 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v144 as i64))), 92_i64);
            l.v8 = (((l.v144 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), ((l.v144 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v333.wrapping_add(0_i64)) == ((l.v144 as i64).wrapping_add(1_i64))) { 249 } else { 250 });
        }
        249 => {
            l.s1c = (l.v7 as i32);
            l.v20 = (l.v144 as i64);
            l.v199 = l.v139;
            let _ = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v140 as i64));
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64) as u32);
            l.v139 = l.v199;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1c as i64) as u32) as i64)));
            l.v144 = (l.v20 as u64);
            return Some(250);
        }
        250 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add(((l.v144 as i64).wrapping_add(1_i64)))), (l.v142 as i64));
            return Some(251);
        }
        251 => {
            l.v49 = (((l.v144 as i64).wrapping_add(2_i64)) as u64);
            return Some(331);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(if (((l.v140 as i64) & 1_i64) != 0_i64) { 254 } else { 257 });
        }
        254 => {
            l.v164 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(5_i64))) { 255 } else { 256 });
        }
        255 => {
            l.v222 = (l.v7 as i32);
            l.v223 = l.v139;
            l.v20 = (l.v140 as i64);
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (l.v20 as u32);
            l.v139 = l.v223;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v222 as i64) as u32) as i64)));
            l.v164 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(256);
        }
        256 => {
            l.v165 = (l.v333.wrapping_add(1_i64));
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add(((l.v164 as i64).wrapping_add(78_i64)))), 0_i64);
            let _ = qmemcpy(&[(l.v165.wrapping_add(((l.v164 as i64).wrapping_add(16_i64)))), ("x{A0}\\x{1680}\\x{2000}-\\x{200A}\\x{2028}\\x{2029}\\x{202F}\\x{205F}\\x".as_ptr() as i64), 64_i64]);
            l.v14 = (_mm_loadu_si128(&[0_i64]) as i128);
            let _ = ((l.v165.wrapping_add((l.v164 as i64))), (l.v14 as i64));
            l.v49 = (((l.v164 as i64).wrapping_add(94_i64)) as u64);
            return Some(265);
        }
        257 => {
            l.v184 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v333.wrapping_add(0_i64)) == (l.size.wrapping_add(0_i64))) { 258 } else { 259 });
        }
        258 => {
            l.s1g = (l.v7 as i32);
            l.v224 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v20 = l.v139;
            l.v225 = ((l.v140 as i64) as u32);
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = ((l.v225 as i64) as u32);
            l.v139 = l.v20;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1g as i64) as u32) as i64)));
            l.v184 = ((l.v224 as i64) as u64);
            return Some(259);
        }
        259 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v184 as i64))), 91_i64);
            l.v183 = (((l.v184 as i64).wrapping_add(1_i64)) as u64);
            return Some(260);
        }
        260 => {
            let _ = ((l.size.wrapping_add(0_i64)), (l.v183 as i64));
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.v183 as i64))) <= (0_i64.wrapping_add(5_i64))) { 261 } else { 262 });
        }
        261 => {
            l.v213 = (l.v7 as i32);
            l.v214 = l.v139;
            l.v20 = (l.v140 as i64);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (l.v20 as u32);
            l.v139 = l.v214;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v213 as i64) as u32) as i64)));
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            l.v183 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(262);
        }
        262 => {
            l.v185 = (l.v333.wrapping_add(1_i64));
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add(((l.v183 as i64).wrapping_add(78_i64)))), 0_i64);
            let _ = qmemcpy(&[(l.v185.wrapping_add(((l.v183 as i64).wrapping_add(16_i64)))), ("x{A0}\\x{1680}\\x{2000}-\\x{200A}\\x{2028}\\x{2029}\\x{202F}\\x{205F}\\x".as_ptr() as i64), 64_i64]);
            l.v14 = (_mm_loadu_si128(&[0_i64]) as i128);
            let _ = ((l.v185.wrapping_add((l.v183 as i64))), (l.v14 as i64));
            let _ = ((l.size.wrapping_add(0_i64)), ((l.v183 as i64).wrapping_add(94_i64)));
            return Some(if ((l.v8 as i64) == ((l.v183 as i64).wrapping_add(94_i64))) { 263 } else { 264 });
        }
        263 => {
            l.s1h = (l.v7 as i32);
            l.v215 = ((l.v183 as i64) as u64);
            l.v20 = l.v139;
            l.v216 = ((l.v140 as i64) as u32);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = ((l.v216 as i64) as u32);
            l.v139 = l.v20;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1h as i64) as u32) as i64)));
            l.v183 = ((l.v215 as i64) as u64);
            l.v185 = (l.v333.wrapping_add(1_i64));
            return Some(264);
        }
        264 => {
            let _ = ((l.v185.wrapping_add(((l.v183 as i64).wrapping_add(94_i64)))), 93_i64);
            l.v49 = (((l.v183 as i64).wrapping_add(95_i64)) as u64);
            return Some(265);
        }
        265 => {
            return Some(331);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(if ((((l.v138 as i64).wrapping_add(5_i64)) >= (l.v131 as i64)) || (((l.v8 as i64).wrapping_add(8_i64)) == 123_i64)) { 268 } else { 270 });
        }
        268 => {
            return Some(308);
        }
        269 => {
            return Some(270);
        }
        270 => {
            let _ = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v140 as i64));
            l.s1a = (l.v7 as i32);
            let _ = sub_139c9b0(&[0_i64, (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(((l.v138 as i64).wrapping_add(6_i64))))]);
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            l.v187 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(2_i64))) { 271 } else { 272 });
        }
        271 => {
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            l.v187 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(272);
        }
        272 => {
            l.v188 = (l.v333.wrapping_add(1_i64));
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add(((l.v187 as i64).wrapping_add(2_i64)))), 123_i64);
            let _ = ((l.v188.wrapping_add((l.v187 as i64))), 30812_i64);
            l.v189 = (((l.v187 as i64).wrapping_add(3_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v189 as i64));
            l.v20 = (l.dest.wrapping_add(8_i64));
            l.v190 = ((l.dest.wrapping_add(16_i64)) as u64);
            return Some(if ((l.dest.wrapping_add(16_i64)) > ((l.v8 as i64).wrapping_sub((l.v189 as i64)))) { 273 } else { 274 });
        }
        273 => {
            let _ = sub_1e5100(&[0_i64, 0_i64, (0_i64.wrapping_add(16_i64)), 0_i64, 0_i64, 0_i64]);
            l.v189 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            l.v188 = (l.v333.wrapping_add(1_i64));
            return Some(278);
        }
        274 => {
            return Some(if ((l.dest.wrapping_add(16_i64)) == 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(279);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v345 = (l.v8 as i64);
            l.v191 = l.v20;
            l.nd = l.v20;
            l.v192 = ((l.v189 as i64) as u64);
            let _ = memcpy(&[(0_i64.wrapping_add((l.v189 as i64))), 0_i64, 0_i64]);
            l.v8 = (l.v345 as u64);
            l.v189 = ((l.v192 as i64) as u64);
            l.v20 = l.nd;
            return Some(279);
        }
        279 => {
            l.v193 = (((l.v190 as i64).wrapping_add((l.v189 as i64))) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v193 as i64));
            return Some(if ((l.v8 as i64) == (l.v193 as i64)) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part7(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_139c9b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v233 = ((l.v193 as i64) as u64);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v193 = ((l.v233 as i64) as u64);
            l.v188 = (l.v333.wrapping_add(1_i64));
            return Some(281);
        }
        281 => {
            let _ = ((l.v188.wrapping_add((l.v193 as i64))), 125_i64);
            l.v49 = (((l.v193 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            return Some(if (l.dest != 0_i64) { 282 } else { 283 });
        }
        282 => {
            l.v194 = ((l.v49 as i64) as u64);
            let _ = free(&[0_i64]);
            l.v49 = ((l.v194 as i64) as u64);
            return Some(283);
        }
        283 => {
            l.v138 = ((l.v138 as i64).wrapping_add(6_i64) as u64);
            return Some(305);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v166 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(3_i64))) { 286 } else { 287 });
        }
        286 => {
            l.v209 = (l.v7 as i32);
            l.v210 = l.v139;
            l.v20 = (l.v140 as i64);
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (l.v20 as u32);
            l.v139 = l.v210;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v209 as i64) as u32) as i64)));
            l.v166 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(287);
        }
        287 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v166 as i64))), 1110472796_i64);
            l.v49 = (((l.v166 as i64).wrapping_add(4_i64)) as u64);
            return Some(331);
        }
        288 => {
            return Some(289);
        }
        289 => {
            let _ = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v140 as i64));
            l.s1a = (l.v7 as i32);
            l.v138 = ((l.v138 as i64).wrapping_add(4_i64) as u64);
            l.v173 = ((l.v138 as i64) as u64);
            return Some(if ((l.v131 as i64) < (l.v138 as i64)) { 290 } else { 291 });
        }
        290 => {
            l.v173 = ((l.v131 as i64) as u64);
            return Some(291);
        }
        291 => {
            let _ = sub_139c9b0(&[0_i64, (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add((l.v173 as i64)))]);
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            l.v174 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) < (0_i64.wrapping_add(3_i64))) { 292 } else { 293 });
        }
        292 => {
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            l.v174 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(293);
        }
        293 => {
            l.v175 = (l.v333.wrapping_add(1_i64));
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add(((l.v174 as i64).wrapping_add(2_i64)))), 123_i64);
            let _ = ((l.v175.wrapping_add((l.v174 as i64))), 30812_i64);
            l.v176 = (((l.v174 as i64).wrapping_add(3_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v176 as i64));
            l.v20 = (l.dest.wrapping_add(8_i64));
            l.v177 = ((l.dest.wrapping_add(16_i64)) as u64);
            return Some(if ((l.dest.wrapping_add(16_i64)) > ((l.v8 as i64).wrapping_sub((l.v176 as i64)))) { 294 } else { 295 });
        }
        294 => {
            let _ = sub_1e5100(&[0_i64, 0_i64, (0_i64.wrapping_add(16_i64)), 0_i64, 0_i64, 0_i64]);
            l.v176 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v8 = ((l.v333.wrapping_add(0_i64)) as u64);
            l.v175 = (l.v333.wrapping_add(1_i64));
            return Some(299);
        }
        295 => {
            return Some(if ((l.dest.wrapping_add(16_i64)) == 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(300);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v345 = (l.v8 as i64);
            l.v178 = l.v20;
            l.nc = l.v20;
            l.v179 = ((l.v176 as i64) as u64);
            let _ = memcpy(&[(0_i64.wrapping_add((l.v176 as i64))), 0_i64, 0_i64]);
            l.v8 = (l.v345 as u64);
            l.v176 = ((l.v179 as i64) as u64);
            l.v20 = l.nc;
            return Some(300);
        }
        300 => {
            l.v180 = (((l.v177 as i64).wrapping_add((l.v176 as i64))) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v180 as i64));
            return Some(if ((l.v8 as i64) == (l.v180 as i64)) { 301 } else { 302 });
        }
        301 => {
            l.v221 = ((l.v180 as i64) as u64);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v180 = ((l.v221 as i64) as u64);
            l.v175 = (l.v333.wrapping_add(1_i64));
            return Some(302);
        }
        302 => {
            let _ = ((l.v175.wrapping_add((l.v180 as i64))), 125_i64);
            l.v49 = (((l.v180 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            return Some(if (l.dest != 0_i64) { 303 } else { 304 });
        }
        303 => {
            l.v181 = ((l.v49 as i64) as u64);
            let _ = free(&[0_i64]);
            l.v49 = ((l.v181 as i64) as u64);
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1a as i64) as u32) as i64)));
            l.v9 = (0_i64 as u64);
            l.v139 = l.dest;
            l.v140 = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64) as u32);
            return Some(333);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v8 = ((l.v143 as i64) as u64);
            return Some(308);
        }
        308 => {
            l.v167 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v333.wrapping_add(0_i64)) == (l.size.wrapping_add(0_i64))) { 309 } else { 310 });
        }
        309 => {
            l.s1e = (l.v7 as i32);
            l.v20 = l.v139;
            let _ = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v140 as i64));
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64) as u32);
            l.v139 = l.v20;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1e as i64) as u32) as i64)));
            return Some(310);
        }
        310 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v167 as i64))), 92_i64);
            l.v168 = (((l.v167 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v168 as i64));
            l.v169 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v142 as i64) >= 128_i64) { 311 } else { 314 });
        }
        311 => {
            l.v169 = (0_i64.wrapping_add(2_i64));
            return Some(if ((l.v142 as i64) >= 2048_i64) { 312 } else { 313 });
        }
        312 => {
            l.v169 = (4_i64.wrapping_sub((if ((l.v142 as i64) < 0_i64) { 1_i64 } else { 0_i64 })));
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(if (l.v169 > ((l.v333.wrapping_add(0_i64)).wrapping_sub((l.v168 as i64)))) { 315 } else { 320 });
        }
        315 => {
            l.s1k = (l.v7 as i32);
            l.ng = l.v169;
            l.v20 = l.v139;
            let _ = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v140 as i64));
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64) as u32);
            l.v139 = l.v20;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1k as i64) as u32) as i64)));
            l.v169 = l.ng;
            l.v170 = (l.v333.wrapping_add(1_i64));
            return Some(if ((l.v142 as i64) < 128_i64) { 316 } else { 319 });
        }
        316 => {
            return Some(317);
        }
        317 => {
            let _ = ((l.v170.wrapping_add((l.v168 as i64))), (l.v142 as i64));
            l.v49 = ((l.v169.wrapping_add((l.v168 as i64))) as u64);
            return Some(331);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(324);
        }
        _ => None,
    }
}

// split-helper 9/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part8(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v170 = (l.v333.wrapping_add(1_i64));
            return Some(if ((l.v142 as i64) < 128_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(317);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v204 = ((((l.v142 as i64) & 63_i64) | 128_i64) as i8);
            l.v205 = (((l.v142 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v142 as i64) >= 2048_i64) { 325 } else { 329 });
        }
        325 => {
            l.v206 = ((((l.v205 as i64) & 63_i64) | 128_i64) as i8);
            l.v8 = (((l.v142 as i64).wrapping_shr((12_i64 as u32))) as u64);
            return Some(if ((l.v142 as i64) > 65535_i64) { 326 } else { 327 });
        }
        326 => {
            l.v8 = ((((((l.v8 as i64) >> 8) << 8) | (((((l.v8 as i64) & 63_i64) | 128_i64) as u8) as i64))) as u64);
            let _ = ((l.v170.wrapping_add((l.v168 as i64))), (((l.v142 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v170.wrapping_add(((l.v168 as i64).wrapping_add(1_i64)))), (l.v8 as i64));
            let _ = ((l.v170.wrapping_add(((l.v168 as i64).wrapping_add(2_i64)))), (l.v206 as i64));
            let _ = ((l.v170.wrapping_add(((l.v168 as i64).wrapping_add(3_i64)))), (l.v204 as i64));
            return Some(328);
        }
        327 => {
            l.v8 = ((((((l.v8 as i64) >> 8) << 8) | ((((l.v8 as i64) | 224_i64) as u8) as i64))) as u64);
            let _ = ((l.v170.wrapping_add((l.v168 as i64))), (l.v8 as i64));
            let _ = ((l.v170.wrapping_add(((l.v168 as i64).wrapping_add(1_i64)))), (l.v206 as i64));
            let _ = ((l.v170.wrapping_add(((l.v168 as i64).wrapping_add(2_i64)))), (l.v204 as i64));
            return Some(328);
        }
        328 => {
            l.v49 = ((l.v169.wrapping_add((l.v168 as i64))) as u64);
            return Some(330);
        }
        329 => {
            let _ = ((l.v170.wrapping_add((l.v168 as i64))), ((l.v205 as i64) | 192_i64));
            let _ = ((l.v170.wrapping_add(((l.v168 as i64).wrapping_add(1_i64)))), (l.v204 as i64));
            l.v49 = ((l.v169.wrapping_add((l.v168 as i64))) as u64);
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v138 = ((l.v138 as i64).wrapping_add(2_i64) as u64);
            return Some(333);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(435);
        }
        334 => {
            return Some(if (((l.v140 as i64) & 1_i64) != 0_i64) { 335 } else { 380 });
        }
        335 => {
            return Some(if ((l.v141 as i64) > 92_i64) { 336 } else { 371 });
        }
        336 => {
            return Some(if ((l.v141 as i64) == 126_i64) { 337 } else { 341 });
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v152 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v333.wrapping_add(0_i64)) == (l.size.wrapping_add(0_i64))) { 339 } else { 340 });
        }
        339 => {
            l.s1d = (l.v7 as i32);
            l.v20 = l.v139;
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v139 = l.v20;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1d as i64) as u32) as i64)));
            return Some(340);
        }
        340 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v152 as i64))), 92_i64);
            l.v151 = (((l.v152 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v151 as i64));
            l.v150 = (0_i64.wrapping_add(1_i64));
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v140 = ((((((l.v140 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            return Some(352);
        }
        341 => {
            return Some(if ((l.v141 as i64) == 93_i64) { 342 } else { 343 });
        }
        342 => {
            l.v150 = (0_i64.wrapping_add(1_i64));
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v151 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v140 = (0_i64 as u32);
            return Some(351);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v151 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v140 = ((((((l.v140 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            return Some(if ((l.v141 as i64) >= 128_i64) { 345 } else { 349 });
        }
        345 => {
            return Some(if ((l.v141 as i64) >= 2048_i64) { 346 } else { 347 });
        }
        346 => {
            l.v150 = (4_i64.wrapping_sub((if ((l.v141 as i64) < 0_i64) { 1_i64 } else { 0_i64 })));
            return Some(348);
        }
        347 => {
            l.v150 = (0_i64.wrapping_add(2_i64));
            return Some(348);
        }
        348 => {
            l.v20 = 0_i64;
            return Some(350);
        }
        349 => {
            l.v150 = (0_i64.wrapping_add(1_i64));
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(350);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(if (l.v150 > ((l.v333.wrapping_add(0_i64)).wrapping_sub((l.v151 as i64)))) { 353 } else { 357 });
        }
        353 => {
            l.s1i = (l.v7 as i32);
            l.ne = l.v150;
            let _ = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v140 as i64));
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v140 = (((((l.v343 as i64).wrapping_add(0_i64)) as u32) as i64) as u32);
            l.v139 = l.dest;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1i as i64) as u32) as i64)));
            l.v150 = l.ne;
            l.v153 = (l.v333.wrapping_add(1_i64));
            return Some(if (l.v20 == 0_i64) { 354 } else { 356 });
        }
        354 => {
            return Some(359);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(368);
        }
        357 => {
            l.v153 = (l.v333.wrapping_add(1_i64));
            return Some(if (l.v20 == 0_i64) { 358 } else { 367 });
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v154 = ((((l.v141 as i64) & 63_i64) | 128_i64) as i8);
            l.v155 = (((l.v141 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v141 as i64) >= 2048_i64) { 360 } else { 364 });
        }
        _ => None,
    }
}

// split-helper 10/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part9(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v159 = ((((l.v155 as i64) & 63_i64) | 128_i64) as i8);
            l.v8 = (((l.v141 as i64).wrapping_shr((12_i64 as u32))) as u64);
            return Some(if ((l.v141 as i64) > 65535_i64) { 361 } else { 362 });
        }
        361 => {
            l.v8 = ((((((l.v8 as i64) >> 8) << 8) | (((((l.v8 as i64) & 63_i64) | 128_i64) as u8) as i64))) as u64);
            let _ = ((l.v153.wrapping_add((l.v151 as i64))), (((l.v141 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v153.wrapping_add(((l.v151 as i64).wrapping_add(1_i64)))), (l.v8 as i64));
            let _ = ((l.v153.wrapping_add(((l.v151 as i64).wrapping_add(2_i64)))), (l.v159 as i64));
            let _ = ((l.v153.wrapping_add(((l.v151 as i64).wrapping_add(3_i64)))), (l.v154 as i64));
            return Some(363);
        }
        362 => {
            l.v8 = ((((((l.v8 as i64) >> 8) << 8) | ((((l.v8 as i64) | 224_i64) as u8) as i64))) as u64);
            let _ = ((l.v153.wrapping_add((l.v151 as i64))), (l.v8 as i64));
            let _ = ((l.v153.wrapping_add(((l.v151 as i64).wrapping_add(1_i64)))), (l.v159 as i64));
            let _ = ((l.v153.wrapping_add(((l.v151 as i64).wrapping_add(2_i64)))), (l.v154 as i64));
            return Some(363);
        }
        363 => {
            return Some(365);
        }
        364 => {
            let _ = ((l.v153.wrapping_add((l.v151 as i64))), ((l.v155 as i64) | 192_i64));
            let _ = ((l.v153.wrapping_add(((l.v151 as i64).wrapping_add(1_i64)))), (l.v154 as i64));
            return Some(365);
        }
        365 => {
            return Some(369);
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(368);
        }
        368 => {
            let _ = ((l.v153.wrapping_add((l.v151 as i64))), (l.v141 as i64));
            return Some(369);
        }
        369 => {
            l.v49 = ((l.v150.wrapping_add((l.v151 as i64))) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v138 = (l.v138 as i64).wrapping_add(1_i64) as u64;
            return Some(213);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(if ((l.v141 as i64) == 38_i64) { 372 } else { 374 });
        }
        372 => {
            return Some(338);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(if ((l.v141 as i64) != 91_i64) { 375 } else { 377 });
        }
        375 => {
            return Some(344);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v145 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(1_i64))) { 378 } else { 379 });
        }
        378 => {
            l.v20 = (l.v9 as i64);
            l.v202 = (l.v7 as i32);
            l.v203 = l.v139;
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v139 = l.v203;
            l.v9 = (l.v20 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v202 as i64) as u32) as i64)));
            l.v145 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(379);
        }
        379 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v145 as i64))), 23388_i64);
            l.v49 = (((l.v145 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v138 = (l.v138 as i64).wrapping_add(1_i64) as u64;
            l.v140 = ((((((l.v140 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            return Some(434);
        }
        380 => {
            return Some(if ((l.v141 as i64) == 40_i64) { 381 } else { 387 });
        }
        381 => {
            return Some(if ((((l.v138 as i64).wrapping_add(1_i64)) >= (l.v131 as i64)) || (((l.v130.wrapping_add(((l.v138 as i64).wrapping_add(1_i64)))) != 63_i64) || ((((l.v138 as i64).wrapping_add(2_i64)) >= (l.v131 as i64)) || (((l.v130.wrapping_add(((l.v138 as i64).wrapping_add(2_i64)))) != 60_i64) || (({ let _ = ({ l.v20 = ((l.v138 as i64).wrapping_add(3_i64)); (l.v20 as i64) }); (((l.v138 as i64).wrapping_add(3_i64)) < (l.v131 as i64)) }) && ((({ l.v156 = ((l.v130.wrapping_add(((l.v138 as i64).wrapping_add(3_i64)))) as i32); (l.v156 as i64) }) == 33_i64) || ((l.v156 as i64) == 61_i64))))))) { 382 } else { 384 });
        }
        382 => {
            l.v157 = (0_i64.wrapping_add(1_i64));
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v158 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(395);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v186 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= (0_i64.wrapping_add(3_i64))) { 385 } else { 386 });
        }
        385 => {
            l.v230 = ((l.v9 as i64) as u64);
            l.v231 = (l.v7 as i32);
            l.v232 = l.v139;
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v139 = l.v232;
            l.v9 = ((l.v230 as i64) as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v231 as i64) as u32) as i64)));
            l.v186 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(386);
        }
        386 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v186 as i64))), 1011892008_i64);
            l.v49 = (((l.v186 as i64).wrapping_add(4_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v140 = (0_i64 as u32);
            l.v138 = (l.v20 as u64);
            return Some(433);
        }
        387 => {
            return Some(if ((l.v141 as i64) != 91_i64) { 388 } else { 415 });
        }
        388 => {
            l.v158 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v141 as i64) >= 128_i64) { 389 } else { 393 });
        }
        389 => {
            return Some(if ((l.v141 as i64) >= 2048_i64) { 390 } else { 391 });
        }
        390 => {
            l.v157 = (4_i64.wrapping_sub((if ((l.v141 as i64) < 0_i64) { 1_i64 } else { 0_i64 })));
            return Some(392);
        }
        391 => {
            l.v157 = (0_i64.wrapping_add(2_i64));
            return Some(392);
        }
        392 => {
            l.v20 = 0_i64;
            return Some(394);
        }
        393 => {
            l.v157 = (0_i64.wrapping_add(1_i64));
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(394);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(if (l.v157 > ((l.v333.wrapping_add(0_i64)).wrapping_sub((l.v158 as i64)))) { 396 } else { 401 });
        }
        396 => {
            l.s1j = (l.v7 as i32);
            l.nf = l.v157;
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v139 = l.dest;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.s1j as i64) as u32) as i64)));
            l.v157 = l.nf;
            l.v160 = (l.v333.wrapping_add(1_i64));
            return Some(if (l.v20 == 0_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(405);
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

// split-helper 11/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part10(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = ((l.v160.wrapping_add((l.v158 as i64))), (l.v141 as i64));
            return Some(412);
        }
        401 => {
            l.v160 = (l.v333.wrapping_add(1_i64));
            return Some(if (l.v20 != 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(400);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v195 = ((((l.v141 as i64) & 63_i64) | 128_i64) as i8);
            l.v196 = (((l.v141 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v141 as i64) >= 2048_i64) { 406 } else { 410 });
        }
        406 => {
            l.v197 = ((((l.v196 as i64) & 63_i64) | 128_i64) as i8);
            l.v8 = (((l.v141 as i64).wrapping_shr((12_i64 as u32))) as u64);
            return Some(if ((l.v141 as i64) > 65535_i64) { 407 } else { 408 });
        }
        407 => {
            l.v8 = ((((((l.v8 as i64) >> 8) << 8) | (((((l.v8 as i64) & 63_i64) | 128_i64) as u8) as i64))) as u64);
            let _ = ((l.v160.wrapping_add((l.v158 as i64))), (((l.v141 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v160.wrapping_add(((l.v158 as i64).wrapping_add(1_i64)))), (l.v8 as i64));
            let _ = ((l.v160.wrapping_add(((l.v158 as i64).wrapping_add(2_i64)))), (l.v197 as i64));
            let _ = ((l.v160.wrapping_add(((l.v158 as i64).wrapping_add(3_i64)))), (l.v195 as i64));
            return Some(409);
        }
        408 => {
            l.v8 = ((((((l.v8 as i64) >> 8) << 8) | ((((l.v8 as i64) | 224_i64) as u8) as i64))) as u64);
            let _ = ((l.v160.wrapping_add((l.v158 as i64))), (l.v8 as i64));
            let _ = ((l.v160.wrapping_add(((l.v158 as i64).wrapping_add(1_i64)))), (l.v197 as i64));
            let _ = ((l.v160.wrapping_add(((l.v158 as i64).wrapping_add(2_i64)))), (l.v195 as i64));
            return Some(409);
        }
        409 => {
            return Some(411);
        }
        410 => {
            let _ = ((l.v160.wrapping_add((l.v158 as i64))), ((l.v196 as i64) | 192_i64));
            let _ = ((l.v160.wrapping_add(((l.v158 as i64).wrapping_add(1_i64)))), (l.v195 as i64));
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v49 = ((l.v157.wrapping_add((l.v158 as i64))) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v138 = (l.v138 as i64).wrapping_add(1_i64) as u64;
            return Some(413);
        }
        413 => {
            l.v140 = (0_i64 as u32);
            return Some(213);
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v146 = (((l.v138 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v138 as i64).wrapping_add(1_i64)) < (l.v131 as i64)) { 416 } else { 430 });
        }
        416 => {
            l.v147 = ((l.v130.wrapping_add(((l.v138 as i64).wrapping_add(1_i64)))) as i32);
            return Some(if ((l.v147 as i64) == 94_i64) { 417 } else { 423 });
        }
        417 => {
            return Some(if ((((l.v138 as i64).wrapping_add(2_i64)) < (l.v131 as i64)) && ((l.v130.wrapping_add(((l.v138 as i64).wrapping_add(2_i64)))) == 93_i64)) { 418 } else { 422 });
        }
        418 => {
            l.v161 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= 0_i64) { 419 } else { 420 });
        }
        419 => {
            l.v20 = (l.v9 as i64);
            l.v228 = (l.v7 as i32);
            l.v229 = l.v139;
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v139 = l.v229;
            l.v9 = (l.v20 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v228 as i64) as u32) as i64)));
            l.v161 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(420);
        }
        420 => {
            l.v162 = (l.v333.wrapping_add(1_i64));
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add(((l.v161 as i64).wrapping_add(4_i64)))), 23891_i64);
            let _ = ((l.v162.wrapping_add((l.v161 as i64))), 1551064155_i64);
            l.v49 = (((l.v161 as i64).wrapping_add(6_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v138 = ((l.v138 as i64).wrapping_add(3_i64) as u64);
            return Some(413);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(429);
        }
        423 => {
            return Some(if ((l.v147 as i64) == 93_i64) { 424 } else { 428 });
        }
        424 => {
            l.v148 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v333.wrapping_add(0_i64)).wrapping_sub((l.size.wrapping_add(0_i64)))) <= 0_i64) { 425 } else { 426 });
        }
        425 => {
            l.v20 = (l.v9 as i64);
            l.v207 = (l.v7 as i32);
            l.v208 = l.v139;
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v139 = l.v208;
            l.v9 = (l.v20 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v207 as i64) as u32) as i64)));
            l.v148 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(426);
        }
        426 => {
            l.v149 = (l.v333.wrapping_add(1_i64));
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add(((l.v148 as i64).wrapping_add(3_i64)))), 1565744243_i64);
            let _ = ((l.v149.wrapping_add((l.v148 as i64))), 1935433307_i64);
            l.v49 = (((l.v148 as i64).wrapping_add(7_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v138 = ((l.v138 as i64).wrapping_add(2_i64) as u64);
            return Some(413);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v163 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v333.wrapping_add(0_i64)) == (l.size.wrapping_add(0_i64))) { 431 } else { 432 });
        }
        431 => {
            l.v200 = (l.v7 as i32);
            l.v201 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v20 = l.v139;
            let _ = sub_1e5100(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v139 = l.v20;
            l.v9 = (0_i64 as u64);
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v200 as i64) as u32) as i64)));
            l.v163 = ((l.v201 as i64) as u64);
            return Some(432);
        }
        432 => {
            let _ = (((l.v333.wrapping_add(1_i64)).wrapping_add((l.v163 as i64))), 91_i64);
            l.v49 = (((l.v163 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v49 as i64));
            l.v140 = ((((((l.v140 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            l.v138 = ((l.v146 as i64) as u64);
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(if ((l.v138 as i64) < (l.v131 as i64)) { 213 } else { 436 });
        }
        436 => {
            l.v47 = (l.v333.wrapping_add(0_i64));
            l.v48 = (l.v333.wrapping_add(1_i64));
            return Some(if (l.v7 == 0_i64) { 437 } else { 438 });
        }
        437 => {
            l.v234 = ((l.v49 as i64) as u64);
            let _ = free(&[0_i64]);
            l.v49 = ((l.v234 as i64) as u64);
            return Some(438);
        }
        438 => {
            l.na = ((l.v49 as i64) as f64);
            return Some(if (l.v352 != 0_i64) { 439 } else { 441 });
        }
        439 => {
            return Some(172);
        }
        _ => None,
    }
}

// split-helper 12/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part11(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bd83c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v50 = ((__readfsqword(&[0_i64]).wrapping_sub(544_i64)) as u64);
            l.v51 = (l.v50 as i64);
            return Some(if (__readfsbyte(&[4294966808_i64]) != 1_i64) { 443 } else { 447 });
        }
        443 => {
            l.v303 = sub_1e5bb0(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(544_i64))]);
            let _ = ((l.v49 as i64), (l.na as i64));
            l.v51 = l.v303;
            return Some(if (l.v303 == 0_i64) { 444 } else { 446 });
        }
        444 => {
            return Some(726);
        }
        445 => {
            return Some(446);
        }
        446 => {
            return Some(447);
        }
        447 => {
            let _ = (((l.v343 as i64).wrapping_add(0_i64)), (l.v50 as i64));
            l.v345 = l.v47;
            l.v52 = (l.v51.wrapping_add(0_i64));
            return Some(if ((l.v51.wrapping_add(0_i64)) >= 0_i64) { 448 } else { 449 });
        }
        448 => {
            let _ = sub_172700(&[0_i64]);
            return Some(449);
        }
        449 => {
            let _ = ((l.v51.wrapping_add(0_i64)), (l.v52.wrapping_add(1_i64)));
            l.s1 = l.v48;
            return Some(if (((l.v51.wrapping_add(2_i64)).wrapping_add(0_i64)) != 0_i64) { 450 } else { 470 });
        }
        450 => {
            l.v53 = (sub_a15f70(&[((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(3_i64)).wrapping_add(0_i64)), 0_i64, 0_i64]) as u64);
            let _ = (0_i64, ((l.v53 as i64).wrapping_shr((57_i64 as u32))));
            l.v55 = (l.v51.wrapping_add(1_i64));
            l.v56 = ((l.v51.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v57 = (_mm_cvtsi32_si128(&[((l.v53 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v58 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v57 as i64), (l.v57 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v59 = 0_i64;
            l.v60 = (-1_i64 as i128);
            l.v20 = 0_i64;
            return Some(451);
        }
        451 => {
            return Some(if true { 452 } else { 469 });
        }
        452 => {
            l.v61 = ((l.v56 & (l.v53 as i64)) as u64);
            l.v62 = (_mm_loadu_si128(&[(l.v55.wrapping_add((l.v61 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v62 as i64), (l.v58 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 453 } else { 465 });
        }
        453 => {
            let _ = ((l.v367 as i64), (l.v61 as i64));
            l.v369 = ((l.v58 as i64) as i128);
            let _ = ((l.v368 as i64), l.v59);
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), l.v56);
            l.v357 = ((l.v62 as i64) as i128);
            return Some(454);
        }
        454 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v56 & ((l.v61 as i64).wrapping_add(0_i64))))));
            l.v64 = (l.v55.wrapping_sub(0_i64));
            return Some(if (((l.na as i64) == (l.v55.wrapping_sub((0_i64.wrapping_sub(16_i64))))) && (bcmp(&[l.s1, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v64.wrapping_sub(24_i64))]); 0_i64 }), 0_i64]) == 0_i64)) { 455 } else { 463 });
        }
        455 => {
            l.v105 = (_mm_unpacklo_ps(&[(l.v64.wrapping_sub(8_i64)), 0_i64]) as i128);
            let _ = ((l.v51.wrapping_add(0_i64)), l.v52);
            l.v106 = (_mm_sub_pd(&[(l.v105 as i64), 0_i64]) as i128);
            l.v343 = ((l.v106 as i64) as i128);
            return Some(if (l.v345 != 0_i64) { 456 } else { 457 });
        }
        456 => {
            let _ = free(&[0_i64]);
            l.v106 = ((l.v343 as i64) as i128);
            return Some(457);
        }
        457 => {
            l.nb = ((_mm_unpackhi_pd(&[(l.v106 as i64), (l.v106 as i64)]).wrapping_add(0_i64)) as f64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 458 } else { 459 });
        }
        458 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            let _ = (((l.v106 as i64).wrapping_add(0_i64)), ((l.v343 as i64).wrapping_add(0_i64)));
            return Some(459);
        }
        459 => {
            l.na = (((l.nb as i64).wrapping_add(((l.v106 as i64).wrapping_add(0_i64)))) as f64);
            l.v107 = (1_i64 as i8);
            l.v108 = -1_i64;
            return Some(if ((l.v373.wrapping_add(0_i64)) != 0_i64) { 460 } else { 461 });
        }
        460 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(461);
        }
        461 => {
            return Some(772);
        }
        462 => {
            return Some(463);
        }
        463 => {
            l.v65 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v65 = ((((((l.v65 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v66 = ((if ((l.v65 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v65 as i64));
            l.v61 = ((l.v367 as i64) as u64);
            l.v58 = (_mm_load_si128(&[(l.v369 as i64)]) as i128);
            l.v59 = (l.v368 as i64);
            l.v60 = (-1_i64 as i128);
            l.v56 = ((l.v348 as i64).wrapping_add(0_i64));
            l.v62 = (_mm_load_si128(&[(l.v357 as i64)]) as i128);
            return Some(if (!((l.v66 as i64) != 0_i64)) { 454 } else { 464 });
        }
        464 => {
            return Some(465);
        }
        465 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v62 as i64), (l.v60 as i64)])]));
            let _ = ((l.v49 as i64), (l.na as i64));
            l.v48 = l.s1;
            return Some(if (0_i64 != 0_i64) { 466 } else { 468 });
        }
        466 => {
            return Some(469);
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v53 = ((l.v59.wrapping_add(((l.v61 as i64).wrapping_add(16_i64)))) as u64);
            l.v59 = (l.v59 as i64).wrapping_add(16_i64);
            return Some(451);
        }
        469 => {
            return Some(470);
        }
        470 => {
            let _ = ((l.v51.wrapping_add(0_i64)), l.v52);
            l.a3 = (l.v49 as i64);
            let _ = sub_15bd83c(&[0_i64, 0_i64, 0_i64]);
            l.v72 = l.v408;
            l.v6 = l.v410;
            return Some(if (l.v408 != 0_i64) { 471 } else { 473 });
        }
        471 => {
            let _ = (0_i64, l.v409);
            l.v392 = ((l.v411 as i64) as i128);
            l.v393 = ((l.v412 as i64) as i128);
            l.v74 = -1_i64;
            l.v75 = (l.a3 as f64);
            return Some(706);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(if (l.a3 < 0_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(475);
        }
        475 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(476);
        }
        476 => {
            l.v390 = l.v410;
            l.v389 = l.v409;
            return Some(if (l.a3 != 0_i64) { 477 } else { 484 });
        }
        477 => {
            l.v113 = malloc(&[0_i64]);
            return Some(if (l.v113 != 0_i64) { 478 } else { 480 });
        }
        478 => {
            l.v114 = l.v113;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(485);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part12(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bb750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bca90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bfc80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(482);
        }
        482 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(483);
        }
        483 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(484);
        }
        484 => {
            l.v114 = (0_i64.wrapping_add(1_i64));
            return Some(485);
        }
        485 => {
            let _ = ((l.v398.wrapping_add(8_i64)), l.a3);
            let _ = ((l.v398.wrapping_add(16_i64)), l.v114);
            let _ = (((l.v399 as i64).wrapping_add(0_i64)), l.a3);
            l.v400 = 4311744512_i64;
            let _ = (((l.v399 as i64).wrapping_add(1_i64)), 42949673210_i64);
            l.v401 = 0_i64;
            l.v395 = 0_i64;
            l.v397 = 0_i64;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 486 } else { 487 });
        }
        486 => {
            let _ = (((l.v235 as i64).wrapping_add(0_i64)), __readfsqword(&[4294967272_i64]));
            let _ = (((l.v235 as i64).wrapping_add(1_i64)), __readfsqword(&[4294967280_i64]));
            return Some(488);
        }
        487 => {
            let _ = (((l.v235 as i64).wrapping_add(0_i64)), sub_1846ab0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]));
            l.a3 = (l.na as i64);
            let _ = __writefsqword(&[4294967280_i64, ((l.v235 as i64).wrapping_add(1_i64))]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(488);
        }
        488 => {
            let _ = __writefsqword(&[4294967272_i64, (((l.v235 as i64).wrapping_add(0_i64)).wrapping_add(1_i64))]);
            l.v335 = l.v114;
            l.v336 = l.a3;
            let _ = ((l.v333.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v333.wrapping_add(1_i64)), 0_i64);
            let _ = (l.size, 0_i64);
            l.v341 = (((((l.v341 as i64) >> 32) << 32) | ((32_i64 as u32) as i64)));
            l.v337 = (0_i64 as i128);
            l.v338 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v339 = ((l.v235 as i64) as i128);
            let _ = (((((l.v341 as u64) >> 32) as u8) as i64), 0_i64);
            l.v340 = 0_i64;
            let _ = sub_3bfc80(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v236 = l.dest;
            l.v51 = (l.dest.wrapping_add(8_i64));
            l.v377 = ((l.dest.wrapping_add(16_i64)) as i128);
            l.v378 = ((l.dest.wrapping_add(32_i64)) as i128);
            let _ = ((l.v379 as i64), (l.dest.wrapping_add(48_i64)));
            return Some(if (l.dest != -3_i64) { 489 } else { 491 });
        }
        489 => {
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v347.wrapping_add(8_i64)));
            l.v239 = (_mm_loadu_si128(&[(l.dest.wrapping_add(88_i64))]) as i128);
            let _ = ((0_i64.wrapping_add(4_i64)), _mm_loadu_si128(&[(l.dest.wrapping_add(104_i64))]));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v239 as i64));
            let _ = (0_i64, (l.dest.wrapping_add(72_i64)));
            l.v355 = ((l.dest.wrapping_add(56_i64)) as i128);
            let _ = (l.v354, _mm_load_si128(&[(l.v377 as i64)]));
            let _ = ((l.v354.wrapping_add(16_i64)), (l.v378 as i64));
            let _ = ((l.v354.wrapping_add(32_i64)), (l.v379 as i64));
            l.v352 = l.dest;
            l.src = (l.dest.wrapping_add(8_i64));
            l.v238 = (l.a3 as f64);
            return Some(665);
        }
        490 => {
            return Some(491);
        }
        491 => {
            let _ = ((l.dest.wrapping_add(32_i64)), (l.v379 as i64));
            let _ = ((l.dest.wrapping_add(16_i64)), (l.v378 as i64));
            let _ = (l.dest, (l.v377 as i64));
            return Some(if (l.v51 >= l.a3) { 492 } else { 661 });
        }
        492 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.dest.wrapping_add(32_i64)));
            l.v355 = ((l.dest.wrapping_add(16_i64)) as i128);
            let _ = ((l.v354.wrapping_add(24_i64)), l.dest);
            l.v251 = (_mm_loadu_si128(&[(l.v339 as i64)]) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), _mm_loadu_si128(&[(l.v337 as i64)]));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v338 as i64));
            let _ = ((0_i64.wrapping_add(5_i64)), (l.v251 as i64));
            l.src = 0_i64;
            let _ = (l.v354, 4_i64);
            let _ = ((l.v354.wrapping_add(8_i64)), 0_i64);
            l.v361 = l.v114;
            return Some(if ((l.v333.wrapping_add(0_i64)) != 0_i64) { 493 } else { 494 });
        }
        493 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(494);
        }
        494 => {
            l.v51 = 0_i64;
            return Some(495);
        }
        495 => {
            let _ = (((l.v358 as i64).wrapping_add(0_i64)), l.v51);
            l.v20 = l.v354;
            l.v367 = ((l.v354.wrapping_add(8_i64)) as i128);
            l.v384 = ((l.v354.wrapping_add(24_i64)) as i128);
            l.v369 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v368 = ((0_i64.wrapping_add(3_i64)) as i128);
            l.v348 = (_mm_loadu_si128(&[(0_i64.wrapping_add(5_i64))]) as i128);
            l.v405 = ((l.v354.wrapping_add(24_i64)) as i128);
            l.v406 = ((l.v355 as i64) as i128);
            l.v407 = (0_i64.wrapping_add(0_i64));
            l.v252 = malloc(&[0_i64]);
            return Some(if (l.v252 == 0_i64) { 496 } else { 497 });
        }
        496 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(497);
        }
        497 => {
            l.v253 = l.v252;
            l.v254 = malloc(&[0_i64]);
            return Some(if ((l.v254 == 0_i64) || ({ let _ = ({ l.v255 = l.v254; (l.v255 as i64) }); ({ let _ = ({ let _ = l.v254; -9223372036854775807_i64 }); ({ let _ = ({ let _ = (l.v254.wrapping_add(8_i64)); 1_i64 }); (({ l.v256 = malloc(&[0_i64]); (l.v256 as i64) }) == 0_i64) }) }) })) { 498 } else { 499 });
        }
        498 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(499);
        }
        499 => {
            let _ = (((l.v256.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v407);
            l.v257 = ((l.v405 as i64) as i128);
            let _ = ((l.v256.wrapping_add(1_i64)), (l.v406 as i64));
            let _ = (l.v256, (l.v257 as i64));
            let _ = (l.v253, -9223372036854775800_i64);
            let _ = ((l.v253.wrapping_add(1_i64)), l.v255);
            let _ = ((l.v253.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v253.wrapping_add(3_i64)), -1_i64);
            let _ = ((l.v253.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v253.wrapping_add(5_i64)), -9223372036854775802_i64);
            let _ = ((l.v253.wrapping_add(6_i64)), l.v256);
            let _ = ((l.v354.wrapping_add(16_i64)), -9223372036854775804_i64);
            let _ = ((l.v354.wrapping_add(24_i64)), 2_i64);
            let _ = ((l.v354.wrapping_add(32_i64)), l.v253);
            let _ = (((l.v355 as i64).wrapping_add(0_i64)), 2_i64);
            l.v352 = ((l.v358 as i64).wrapping_add(0_i64));
            l.src = l.v20;
            let _ = (l.v354, (l.v367 as i64));
            let _ = (0_i64, (l.v369 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v368 as i64));
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v348 as i64));
            l.v384 = (l.v352 as i128);
            let _ = sub_3bb750(&[0_i64, 0_i64, (0_i64.wrapping_add(16_i64))]);
            l.v51 = (l.dest.wrapping_add(8_i64));
            l.v258 = (l.dest.wrapping_add(24_i64));
            let _ = (l.v333, (l.dest.wrapping_add(40_i64)));
            let _ = (l.size, (l.dest.wrapping_add(56_i64)));
            return Some(if (l.dest != -3_i64) { 500 } else { 518 });
        }
        500 => {
            l.v344 = (l.dest.wrapping_add(32_i64));
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), l.dest);
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), (l.dest.wrapping_add(16_i64)));
            l.v360 = (l.dest.wrapping_add(24_i64));
            l.v20 = (l.dest.wrapping_add(80_i64));
            l.v366 = (l.dest.wrapping_add(72_i64));
            l.v351 = ((l.dest.wrapping_add(88_i64)) as i128);
            l.v342 = (l.dest.wrapping_add(104_i64));
            l.v362 = (l.v347 as i128);
            l.v349 = (l.v347.wrapping_add(16_i64));
            l.si128 = (_mm_load_si128(&[l.v333]) as i128);
            l.v365 = (l.size as i128);
            let _ = sub_3bca90(&[(0_i64.wrapping_add(16_i64))]);
            return Some(if (l.v352 != 0_i64) { 501 } else { 502 });
        }
        501 => {
            let _ = free(&[0_i64]);
            return Some(502);
        }
        502 => {
            l.v261 = (0_i64.wrapping_add(1_i64));
            l.v238 = ((l.na as i64) as f64);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 503 } else { 516 });
        }
        503 => {
            let _ = (((l.v358 as i64).wrapping_add(0_i64)), l.v51);
            l.v359 = l.v20;
            l.v262 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 504 } else { 513 });
        }
        504 => {
            l.v263 = (0_i64.wrapping_add(0_i64));
            l.v264 = ((0_i64.wrapping_add(0_i64)).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[(0_i64.wrapping_add(0_i64))])])));
            return Some(505);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(if (0_i64 == 0_i64) { 507 } else { 509 });
        }
        507 => {
            l.v266 = (_mm_load_si128(&[l.v264]) as i128);
            l.v263 = (l.v263 as i64).wrapping_sub(512_i64);
            l.v264 = (l.v264 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v266 as i64)]));
            return Some(506);
        }
        508 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(506);
        }
        509 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v268 = (l.v263.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v268.wrapping_sub(32_i64)) != 0_i64) { 510 } else { 511 });
        }
        510 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v268.wrapping_sub(24_i64))]); 0_i64 })]);
            return Some(511);
        }
        511 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v262 = (l.v262 as i64).wrapping_sub(1_i64) as i64;
            l.v238 = ((l.na as i64) as f64);
            return Some(if (l.v262 != 0_i64) { 505 } else { 512 });
        }
        512 => {
            return Some(513);
        }
        513 => {
            l.v48 = l.s1;
            l.v20 = l.v359;
            l.v51 = ((l.v358 as i64).wrapping_add(0_i64));
            return Some(if ((33_i64.wrapping_mul(l.v261)) != -49_i64) { 514 } else { 515 });
        }
        514 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(0_i64)).wrapping_sub(((32_i64.wrapping_mul(l.v261)).wrapping_sub(32_i64))))]); 0_i64 })]);
            l.v238 = ((l.na as i64) as f64);
            return Some(515);
        }
        515 => {
            return Some(516);
        }
        516 => {
            l.v114 = l.v361;
            return Some(560);
        }
        517 => {
            return Some(518);
        }
        518 => {
            l.v377 = ((l.dest.wrapping_add(8_i64)) as i128);
            l.v378 = ((l.dest.wrapping_add(24_i64)) as i128);
            l.v379 = (l.v333 as i128);
            l.v380 = (l.size as i128);
            return Some(if ((l.dest.wrapping_add(24_i64)) < 2_i64) { 519 } else { 521 });
        }
        519 => {
            return Some(483);
        }
        _ => None,
    }
}

// split-helper 14/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part13(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_3bca90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bcbc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bd3b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bd5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            return Some(if (((l.dest.wrapping_add(16_i64)).wrapping_add(80_i64)) == 0_i64) { 522 } else { 523 });
        }
        522 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(523);
        }
        523 => {
            return Some(if ((((l.dest.wrapping_add(16_i64)).wrapping_add(72_i64)).wrapping_add(57_i64)) == 0_i64) { 524 } else { 563 });
        }
        524 => {
            let _ = ((l.v333.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v333.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.size.wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v354.wrapping_add(16_i64)) != -9223372036854775804_i64) { 525 } else { 526 });
        }
        525 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(526);
        }
        526 => {
            return Some(if (((l.v355 as i64).wrapping_add(0_i64)) <= 0_i64) { 527 } else { 528 });
        }
        527 => {
            let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(528);
        }
        528 => {
            l.v20 = 4311744512_i64;
            return Some(if (((l.v354.wrapping_add(32_i64)).wrapping_add(40_i64)) != -9223372036854775802_i64) { 529 } else { 530 });
        }
        529 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(530);
        }
        530 => {
            let _ = sub_3bcbc0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v354.wrapping_add(32_i64)).wrapping_add(48_i64))]); 0_i64 }), 0_i64, 0_i64]);
            let _ = sub_3bd3b0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v269 = l.dest;
            l.v51 = (l.dest.wrapping_add(8_i64));
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), (l.dest.wrapping_add(16_i64)));
            return Some(if (l.dest == -3_i64) { 531 } else { 535 });
        }
        531 => {
            let _ = (((l.v351 as i64).wrapping_add(1_i64)), (l.dest.wrapping_add(8_i64)));
            l.v270 = malloc(&[0_i64]);
            return Some(if (l.v270 == 0_i64) { 532 } else { 534 });
        }
        532 => {
            return Some(579);
        }
        533 => {
            return Some(534);
        }
        534 => {
            let _ = ((l.v270.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v270.wrapping_add(1_i64)), 1_i64);
            l.v271 = (0_i64 as i128);
            l.v272 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v270.wrapping_add(3_i64)), _mm_loadu_si128(&[(0_i64.wrapping_add(4_i64))]));
            let _ = ((l.v270.wrapping_add(2_i64)), (l.v272 as i64));
            l.v349 = l.v270;
            let _ = ((l.v270.wrapping_add(1_i64)), (l.v271 as i64));
            let _ = (0_i64, l.v396);
            l.si128 = (l.v398 as i128);
            l.v365 = (_mm_loadu_si128(&[(l.v398.wrapping_add(16_i64))]) as i128);
            l.v366 = ((l.v399 as i64).wrapping_add(1_i64));
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), -3_i64);
            l.v51 = (0_i64.wrapping_add(2_i64));
            let _ = ((l.v351 as i64), 0_i64);
            l.v249 = 0_i64;
            l.v342 = ((l.v348 as i64).wrapping_add(0_i64));
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(536);
        }
        535 => {
            let _ = (0_i64, (l.dest.wrapping_add(24_i64)));
            l.v249 = (l.dest.wrapping_add(32_i64));
            l.si128 = ((l.dest.wrapping_add(40_i64)) as i128);
            l.v365 = (_mm_loadu_si128(&[(l.dest.wrapping_add(56_i64))]) as i128);
            l.v366 = (l.dest.wrapping_add(72_i64));
            l.v351 = ((l.dest.wrapping_add(88_i64)) as i128);
            l.v20 = (l.dest.wrapping_add(80_i64));
            l.v342 = (l.dest.wrapping_add(104_i64));
            l.v362 = (l.v347 as i128);
            l.v349 = (l.v347.wrapping_add(16_i64));
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), l.dest);
            return Some(536);
        }
        536 => {
            return Some(if ((l.v333.wrapping_add(0_i64)) != 0_i64) { 537 } else { 538 });
        }
        537 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(538);
        }
        538 => {
            let _ = sub_3bd5a0(&[0_i64]);
            let _ = sub_3bca90(&[(0_i64.wrapping_add(16_i64))]);
            return Some(if (l.v352 != 0_i64) { 539 } else { 540 });
        }
        539 => {
            let _ = free(&[0_i64]);
            return Some(540);
        }
        540 => {
            return Some(if (l.v269 == -3_i64) { 541 } else { 543 });
        }
        541 => {
            return Some(688);
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v344 = l.v249;
            return Some(544);
        }
        544 => {
            l.v238 = ((l.na as i64) as f64);
            l.v290 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 545 } else { 547 });
        }
        545 => {
            l.v114 = l.v361;
            return Some(561);
        }
        546 => {
            return Some(547);
        }
        547 => {
            l.v360 = 0_i64;
            let _ = (((l.v358 as i64).wrapping_add(0_i64)), l.v51);
            l.v359 = l.v20;
            l.v291 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 548 } else { 557 });
        }
        548 => {
            l.v292 = (0_i64.wrapping_add(0_i64));
            l.v293 = ((0_i64.wrapping_add(0_i64)).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[(0_i64.wrapping_add(0_i64))])])));
            return Some(549);
        }
        549 => {
            return Some(550);
        }
        550 => {
            return Some(if (0_i64 == 0_i64) { 551 } else { 553 });
        }
        551 => {
            l.v295 = (_mm_load_si128(&[l.v293]) as i128);
            l.v292 = (l.v292 as i64).wrapping_sub(512_i64);
            l.v293 = (l.v293 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v295 as i64)]));
            return Some(550);
        }
        552 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(550);
        }
        553 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v297 = (l.v292.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v297.wrapping_sub(32_i64)) != 0_i64) { 554 } else { 555 });
        }
        554 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v297.wrapping_sub(24_i64))]); 0_i64 })]);
            return Some(555);
        }
        555 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v291 = (l.v291 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v291 != 0_i64) { 549 } else { 556 });
        }
        556 => {
            return Some(557);
        }
        557 => {
            l.v114 = l.v361;
            return Some(if ((33_i64.wrapping_mul(l.v290)) != -49_i64) { 558 } else { 559 });
        }
        558 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((0_i64.wrapping_add(0_i64)).wrapping_sub(((32_i64.wrapping_mul(l.v290)).wrapping_sub(32_i64))))]); 0_i64 })]);
            return Some(559);
        }
        559 => {
            l.v238 = ((l.na as i64) as f64);
            l.v48 = l.s1;
            l.v20 = l.v359;
            l.v51 = ((l.v358 as i64).wrapping_add(0_i64));
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part14(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_177690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bca90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bd5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bd740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3beb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            let _ = (0_i64, l.v360);
            return Some(561);
        }
        561 => {
            l.v250 = l.v342;
            l.v249 = l.v344;
            return Some(685);
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v387 = ((l.v379 as i64).wrapping_add(1_i64));
            let _ = (((l.v339 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v339 as i64).wrapping_add(1_i64)), 8_i64);
            l.v340 = 0_i64;
            l.v341 = (2_i64.wrapping_mul(((l.v379 as i64).wrapping_add(1_i64))));
            let _ = ((l.v333.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.size.wrapping_add(0_i64)), 0_i64);
            l.v335 = 0_i64;
            l.v336 = (0_i64.wrapping_add(1_i64));
            let _ = (((l.v337 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v338 as i64), 4311744512_i64);
            let _ = (((l.v337 as i64).wrapping_add(1_i64)), 42949673210_i64);
            let _ = (((l.v338 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_3bd740(&[l.dest]);
            return Some(if (l.dest == -3_i64) { 564 } else { 584 });
        }
        564 => {
            l.v259 = l.v340;
            return Some(if (l.v340 == ((l.v339 as i64).wrapping_add(0_i64))) { 565 } else { 566 });
        }
        565 => {
            let _ = sub_177690(&[0_i64]);
            return Some(566);
        }
        566 => {
            let _ = ((((l.v339 as i64).wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul(l.v259)))), 0_i64);
            let _ = (0_i64, (l.v259.wrapping_add(1_i64)));
            l.v340 = 0_i64;
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), ((l.v339 as i64).wrapping_add(1_i64)));
            l.v51 = ((l.v339 as i64).wrapping_add(0_i64));
            l.v260 = l.v341;
            return Some(if (l.v335 == 0_i64) { 567 } else { 569 });
        }
        567 => {
            l.v344 = l.v341;
            return Some(573);
        }
        568 => {
            return Some(569);
        }
        569 => {
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), -3_i64);
            return Some(570);
        }
        570 => {
            let _ = free(&[0_i64]);
            return Some(571);
        }
        571 => {
            l.v344 = l.v260;
            return Some(if (((l.v357 as i64).wrapping_add(0_i64)) == -3_i64) { 572 } else { 580 });
        }
        572 => {
            return Some(573);
        }
        573 => {
            l.v72 = l.v396;
            l.v249 = l.v398;
            l.v300 = malloc(&[0_i64]);
            return Some(if (l.v300 != 0_i64) { 574 } else { 578 });
        }
        574 => {
            let _ = ((l.v300.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v300.wrapping_add(1_i64)), 1_i64);
            l.v301 = (0_i64 as i128);
            l.v302 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v300.wrapping_add(3_i64)), _mm_loadu_si128(&[(0_i64.wrapping_add(4_i64))]));
            let _ = ((l.v300.wrapping_add(2_i64)), (l.v302 as i64));
            l.v349 = l.v300;
            let _ = ((l.v300.wrapping_add(1_i64)), (l.v301 as i64));
            l.v365 = ((l.v399 as i64) as i128);
            l.v366 = l.v400;
            l.si128 = ((l.v398.wrapping_add(8_i64)) as i128);
            let _ = sub_3bd5a0(&[0_i64]);
            let _ = sub_3bca90(&[(0_i64.wrapping_add(16_i64))]);
            return Some(if (l.v352 != 0_i64) { 575 } else { 576 });
        }
        575 => {
            let _ = free(&[0_i64]);
            return Some(576);
        }
        576 => {
            l.v342 = 0_i64;
            l.v381 = ((l.si128 as i64) as i128);
            l.v382 = ((l.v365 as i64) as i128);
            l.v383 = l.v366;
            l.v20 = 0_i64;
            l.v74 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v69 = l.v387;
            return Some(705);
        }
        577 => {
            return Some(578);
        }
        578 => {
            return Some(579);
        }
        579 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(580);
        }
        580 => {
            l.v366 = l.v386;
            l.v289 = (_mm_load_si128(&[(l.v384 as i64)]) as i128);
            l.v365 = ((l.v385 as i64) as i128);
            l.si128 = ((l.v289 as i64) as i128);
            let _ = sub_3bd5a0(&[0_i64]);
            let _ = sub_3bca90(&[(0_i64.wrapping_add(16_i64))]);
            return Some(if (l.v352 != 0_i64) { 581 } else { 582 });
        }
        581 => {
            let _ = free(&[0_i64]);
            return Some(582);
        }
        582 => {
            return Some(544);
        }
        583 => {
            return Some(584);
        }
        584 => {
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), l.dest);
            l.v51 = (l.dest.wrapping_add(8_i64));
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), (l.dest.wrapping_add(16_i64)));
            let _ = (0_i64, (l.dest.wrapping_add(24_i64)));
            l.v344 = (l.dest.wrapping_add(32_i64));
            l.v384 = ((l.dest.wrapping_add(40_i64)) as i128);
            l.v385 = ((l.dest.wrapping_add(56_i64)) as i128);
            l.v386 = (l.dest.wrapping_add(72_i64));
            l.v351 = ((l.dest.wrapping_add(88_i64)) as i128);
            l.v20 = (l.dest.wrapping_add(80_i64));
            l.v342 = (l.dest.wrapping_add(104_i64));
            l.v362 = (l.v347 as i128);
            l.v349 = (l.v347.wrapping_add(16_i64));
            l.v372 = ((l.v339 as i64).wrapping_add(1_i64));
            l.v388 = l.v340;
            return Some(if (l.v340 == 0_i64) { 585 } else { 593 });
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(if (((l.v339 as i64).wrapping_add(0_i64)) != 0_i64) { 587 } else { 588 });
        }
        587 => {
            let _ = free(&[0_i64]);
            return Some(588);
        }
        588 => {
            l.v260 = l.v344;
            return Some(if (l.v335 == 0_i64) { 589 } else { 591 });
        }
        589 => {
            return Some(571);
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(570);
        }
        592 => {
            return Some(593);
        }
        593 => {
            l.v273 = 0_i64;
            l.v359 = (l.dest.wrapping_add(80_i64));
            let _ = (((l.v358 as i64).wrapping_add(0_i64)), (l.dest.wrapping_add(8_i64)));
            l.v360 = (l.dest.wrapping_add(24_i64));
            return Some(594);
        }
        594 => {
            return Some(if true { 595 } else { 660 });
        }
        595 => {
            l.v391 = l.v273;
            l.v275 = (l.v372.wrapping_add((40_i64.wrapping_mul(l.v273))));
            l.v276 = (l.v275 as i32);
            return Some(if ((l.v276 as i64) == 19_i64) { 596 } else { 651 });
        }
        596 => {
            return Some(if (_InterlockedDecrement64(&[(l.v275.wrapping_add(3_i64))]) == 0_i64) { 597 } else { 598 });
        }
        597 => {
            let _ = sub_3beb60(&[(0_i64.wrapping_add(3_i64))]);
            return Some(598);
        }
        598 => {
            l.v277 = (l.v275.wrapping_add(4_i64));
            l.v278 = (l.v277.wrapping_add(3_i64));
            l.v371 = l.v277;
            l.v279 = (l.v277.wrapping_add(4_i64));
            return Some(if (l.v279 != 0_i64) { 599 } else { 600 });
        }
        599 => {
            // (*(void (__fastcall **)(void *))v279)(a1: v278);
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part15(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1575190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bed20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(if ((l.v279.wrapping_add(8_i64)) != 0_i64) { 601 } else { 602 });
        }
        601 => {
            let _ = free(&[0_i64]);
            return Some(602);
        }
        602 => {
            l.v280 = (l.v371.wrapping_add(1_i64));
            let _ = (((l.v369 as i64).wrapping_add(0_i64)), (l.v371.wrapping_add(2_i64)));
            return Some(if (((l.v369 as i64).wrapping_add(0_i64)) != 0_i64) { 603 } else { 646 });
        }
        603 => {
            l.v281 = 0_i64;
            let _ = ((l.v368 as i64), l.v280);
            return Some(604);
        }
        604 => {
            let _ = ((l.v367 as i64), l.v281);
            l.v282 = (l.v281.wrapping_shl((6_i64 as u32)));
            l.v283 = (l.v280.wrapping_add((l.v282.wrapping_add(16_i64))));
            l.v284 = (l.v280.wrapping_add((l.v282.wrapping_add(24_i64))));
            return Some(if (l.v284 != 0_i64) { 605 } else { 642 });
        }
        605 => {
            l.i = 0_i64;
            return Some(606);
        }
        606 => {
            return Some(if (l.i != l.v284) { 607 } else { 641 });
        }
        607 => {
            l.v286 = (l.v283.wrapping_add(l.i));
            return Some(if (_InterlockedDecrement64(&[(l.v286.wrapping_add(136_i64))]) == 0_i64) { 609 } else { 610 });
        }
        608 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(606);
        }
        609 => {
            let _ = sub_1575190(&[(0_i64.wrapping_add(136_i64))]);
            return Some(610);
        }
        610 => {
            return Some(if ((l.v286.wrapping_add(132_i64)) != 0_i64) { 611 } else { 612 });
        }
        611 => {
            let _ = free(&[(0_i64.wrapping_add(133_i64))]);
            return Some(612);
        }
        612 => {
            l.v287 = (l.v286.wrapping_add(137_i64));
            return Some(if (l.v287 != -1_i64) { 613 } else { 628 });
        }
        613 => {
            return Some(if (l.v287 != 0_i64) { 614 } else { 615 });
        }
        614 => {
            let _ = free(&[(0_i64.wrapping_add(138_i64))]);
            return Some(615);
        }
        615 => {
            return Some(if ((l.v286.wrapping_add(140_i64)) != 0_i64) { 616 } else { 617 });
        }
        616 => {
            let _ = free(&[(0_i64.wrapping_add(141_i64))]);
            return Some(617);
        }
        617 => {
            return Some(if ((l.v286.wrapping_add(143_i64)) != 0_i64) { 618 } else { 619 });
        }
        618 => {
            let _ = free(&[(0_i64.wrapping_add(144_i64))]);
            return Some(619);
        }
        619 => {
            return Some(if ((l.v286.wrapping_add(147_i64)) != 0_i64) { 620 } else { 621 });
        }
        620 => {
            let _ = free(&[(0_i64.wrapping_add(148_i64))]);
            return Some(621);
        }
        621 => {
            return Some(if ((l.v286.wrapping_add(152_i64)) != 0_i64) { 622 } else { 623 });
        }
        622 => {
            let _ = free(&[(0_i64.wrapping_add(153_i64))]);
            return Some(623);
        }
        623 => {
            return Some(if ((l.v286.wrapping_add(155_i64)) != 0_i64) { 624 } else { 625 });
        }
        624 => {
            let _ = free(&[(0_i64.wrapping_add(156_i64))]);
            return Some(625);
        }
        625 => {
            return Some(if ((l.v286.wrapping_add(159_i64)) != 0_i64) { 626 } else { 627 });
        }
        626 => {
            let _ = free(&[(0_i64.wrapping_add(160_i64))]);
            return Some(627);
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v288 = (l.v286.wrapping_add(164_i64));
            return Some(if (l.v288 != -1_i64) { 629 } else { 634 });
        }
        629 => {
            return Some(if (l.v288 != 0_i64) { 630 } else { 631 });
        }
        630 => {
            let _ = free(&[(0_i64.wrapping_add(165_i64))]);
            return Some(631);
        }
        631 => {
            return Some(if ((l.v286.wrapping_add(167_i64)) != 0_i64) { 632 } else { 633 });
        }
        632 => {
            let _ = free(&[(0_i64.wrapping_add(168_i64))]);
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(if ((l.v286.wrapping_add(171_i64)) > 0_i64) { 635 } else { 636 });
        }
        635 => {
            let _ = free(&[(0_i64.wrapping_add(172_i64))]);
            return Some(636);
        }
        636 => {
            return Some(if (l.v286 != 2_i64) { 637 } else { 638 });
        }
        637 => {
            let _ = sub_3bed20(&[0_i64]);
            let _ = sub_3bed20(&[(0_i64.wrapping_add(44_i64))]);
            return Some(638);
        }
        638 => {
            return Some(if ((l.v286.wrapping_add(176_i64)) != 2_i64) { 639 } else { 640 });
        }
        639 => {
            let _ = sub_3bed20(&[(0_i64.wrapping_add(88_i64))]);
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part16(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bca90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3bebc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            let _ = free(&[0_i64]);
            return Some(606);
        }
        641 => {
            return Some(642);
        }
        642 => {
            l.v280 = (l.v368 as i64);
            return Some(if (((l.v368 as i64).wrapping_add((l.v282.wrapping_add(8_i64)))) != 0_i64) { 643 } else { 644 });
        }
        643 => {
            let _ = free(&[0_i64]);
            return Some(644);
        }
        644 => {
            l.v281 = ((l.v367 as i64).wrapping_add(1_i64));
            return Some(if (((l.v367 as i64).wrapping_add(1_i64)) != ((l.v369 as i64).wrapping_add(0_i64))) { 604 } else { 645 });
        }
        645 => {
            return Some(646);
        }
        646 => {
            l.v274 = l.v371;
            l.v51 = ((l.v358 as i64).wrapping_add(0_i64));
            return Some(if (l.v371 != 0_i64) { 647 } else { 648 });
        }
        647 => {
            let _ = free(&[0_i64]);
            return Some(648);
        }
        648 => {
            l.v48 = l.s1;
            l.v20 = l.v359;
            let _ = (0_i64, l.v360);
            return Some(if ((l.v274.wrapping_add(12_i64)) != -1_i64) { 649 } else { 650 });
        }
        649 => {
            let _ = sub_3bebc0(&[(0_i64.wrapping_add(12_i64))]);
            return Some(650);
        }
        650 => {
            return Some(655);
        }
        651 => {
            return Some(if (((l.v276 as i64) != 4_i64) || ((l.v275.wrapping_add(1_i64)) == 0_i64)) { 652 } else { 654 });
        }
        652 => {
            return Some(656);
        }
        653 => {
            return Some(654);
        }
        654 => {
            l.v274 = (l.v275.wrapping_add(2_i64));
            return Some(655);
        }
        655 => {
            let _ = free(&[0_i64]);
            return Some(656);
        }
        656 => {
            l.v273 = (l.v391.wrapping_add(1_i64));
            return Some(if ((l.v391.wrapping_add(1_i64)) == l.v388) { 657 } else { 659 });
        }
        657 => {
            return Some(586);
        }
        658 => {
            return Some(659);
        }
        659 => {
            return Some(594);
        }
        660 => {
            return Some(661);
        }
        661 => {
            l.v237 = malloc(&[0_i64]);
            return Some(if (l.v237 == 0_i64) { 662 } else { 664 });
        }
        662 => {
            return Some(482);
        }
        663 => {
            return Some(664);
        }
        664 => {
            let _ = ((l.v237.wrapping_add(9_i64)), (0_i64.wrapping_add(158_i64)));
            let _ = (l.v237, _mm_loadu_si128(&[(0_i64.wrapping_add(149_i64))]));
            l.v236 = -9223372036854775803_i64;
            l.v352 = -9223372036854775803_i64;
            l.src = 0_i64;
            let _ = (l.v354, 25_i64);
            let _ = ((l.v354.wrapping_add(8_i64)), l.v237);
            let _ = ((l.v354.wrapping_add(16_i64)), 25_i64);
            let _ = ((l.v354.wrapping_add(24_i64)), l.v51);
            let _ = sub_3bca90(&[0_i64]);
            l.v51 = 0_i64;
            l.v238 = ((l.na as i64) as f64);
            return Some(665);
        }
        665 => {
            return Some(if ((l.v333.wrapping_add(0_i64)) != 0_i64) { 666 } else { 667 });
        }
        666 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v238 = ((l.na as i64) as f64);
            return Some(667);
        }
        667 => {
            l.v240 = ((l.v337 as i64).wrapping_add(1_i64));
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), l.v236);
            return Some(if (((l.v337 as i64).wrapping_add(1_i64)) != 0_i64) { 668 } else { 684 });
        }
        668 => {
            let _ = (((l.v358 as i64).wrapping_add(0_i64)), l.v51);
            l.v361 = l.v114;
            l.v241 = ((l.v338 as i64).wrapping_add(1_i64));
            return Some(if (((l.v338 as i64).wrapping_add(1_i64)) != 0_i64) { 669 } else { 678 });
        }
        669 => {
            l.v242 = ((l.v337 as i64).wrapping_add(0_i64));
            l.v243 = (((l.v337 as i64).wrapping_add(0_i64)).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[((l.v337 as i64).wrapping_add(0_i64))])])));
            return Some(670);
        }
        670 => {
            return Some(671);
        }
        671 => {
            return Some(if (0_i64 == 0_i64) { 672 } else { 674 });
        }
        672 => {
            l.v245 = (_mm_load_si128(&[l.v243]) as i128);
            l.v242 = (l.v242 as i64).wrapping_sub(512_i64);
            l.v243 = (l.v243 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v245 as i64)]));
            return Some(671);
        }
        673 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(671);
        }
        674 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v247 = (l.v242.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v247.wrapping_sub(32_i64)) != 0_i64) { 675 } else { 676 });
        }
        675 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v247.wrapping_sub(24_i64))]); 0_i64 })]);
            l.v238 = ((l.na as i64) as f64);
            return Some(676);
        }
        676 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v241 = (l.v241 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v241 != 0_i64) { 670 } else { 677 });
        }
        677 => {
            return Some(678);
        }
        678 => {
            l.v48 = l.s1;
            l.v114 = l.v361;
            l.v51 = ((l.v358 as i64).wrapping_add(0_i64));
            l.v248 = ((l.v357 as i64).wrapping_add(0_i64));
            return Some(if ((33_i64.wrapping_mul(l.v240)) != -49_i64) { 679 } else { 683 });
        }
        679 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((l.v337 as i64).wrapping_add(0_i64)).wrapping_sub(((32_i64.wrapping_mul(l.v240)).wrapping_sub(32_i64))))]); 0_i64 })]);
            l.v238 = ((l.na as i64) as f64);
            return Some(if (l.v248 == -3_i64) { 680 } else { 682 });
        }
        _ => None,
    }
}

// split-helper 18/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part17(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1397fa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13980b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e55e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(495);
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(684);
        }
        684 => {
            let _ = (0_i64, (l.v354.wrapping_add(8_i64)));
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), l.v354);
            l.v249 = (l.v354.wrapping_add(16_i64));
            l.v384 = (_mm_loadu_si128(&[(l.v354.wrapping_add(24_i64))]) as i128);
            l.v20 = (0_i64.wrapping_add(1_i64));
            l.v351 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v362 = ((0_i64.wrapping_add(5_i64)) as i128);
            l.v250 = (0_i64.wrapping_add(4_i64));
            l.v349 = (0_i64.wrapping_add(7_i64));
            l.v366 = (0_i64.wrapping_add(0_i64));
            l.v365 = ((l.v355 as i64) as i128);
            l.si128 = ((l.v384 as i64) as i128);
            return Some(685);
        }
        685 => {
            l.v342 = l.v250;
            return Some(if ((l.v238 as i64) != ((0.0_f64).to_bits() as i64)) { 686 } else { 687 });
        }
        686 => {
            let _ = free(&[0_i64]);
            return Some(687);
        }
        687 => {
            return Some(688);
        }
        688 => {
            l.v72 = ((l.v348 as i64).wrapping_add(0_i64));
            l.v381 = ((l.si128 as i64) as i128);
            l.v382 = ((l.v365 as i64) as i128);
            l.v383 = l.v366;
            return Some(if (((l.v357 as i64).wrapping_add(0_i64)) != -3_i64) { 689 } else { 704 });
        }
        689 => {
            let _ = ((l.dest.wrapping_add(32_i64)), l.v249);
            let _ = ((l.dest.wrapping_add(40_i64)), (l.v381 as i64));
            let _ = ((l.dest.wrapping_add(56_i64)), (l.v382 as i64));
            let _ = ((l.dest.wrapping_add(72_i64)), l.v383);
            let _ = ((l.dest.wrapping_add(80_i64)), l.v20);
            let _ = ((l.dest.wrapping_add(88_i64)), (l.v351 as i64));
            let _ = ((l.dest.wrapping_add(104_i64)), l.v342);
            let _ = (l.v347, (l.v362 as i64));
            let _ = ((l.v347.wrapping_add(16_i64)), l.v349);
            let _ = (l.dest, ((l.v357 as i64).wrapping_add(0_i64)));
            let _ = ((l.dest.wrapping_add(8_i64)), l.v51);
            let _ = ((l.dest.wrapping_add(16_i64)), ((l.v348 as i64).wrapping_add(0_i64)));
            let _ = ((l.dest.wrapping_add(24_i64)), 0_i64);
            let _ = sub_1397fa0(&[0_i64]);
            let _ = ((l.v333.wrapping_add(0_i64)), l.v389);
            let _ = ((l.v333.wrapping_add(1_i64)), l.v390);
            return Some(if (0_i64 > 1_i64) { 690 } else { 695 });
        }
        690 => {
            l.v352 = l.v373;
            l.src = 0_i64;
            let _ = (l.v354, l.ptr);
            let _ = ((l.v354.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v354.wrapping_add(16_i64)), l.v333);
            let _ = ((l.v354.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(48_i64)), 2_i64);
            let _ = ((l.dest.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(64_i64)), 2_i64);
            let _ = ((l.dest.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(88_i64)), l.v352);
            let _ = (l.dest, 0_i64);
            let _ = ((l.dest.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(16_i64)), 11_i64);
            let _ = ((l.dest.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(40_i64)), 24_i64);
            let _ = ((l.dest.wrapping_add(72_i64)), 734439407617_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 691 } else { 692 });
        }
        691 => {
            let _ = (0_i64, 0_i64);
            return Some(692);
        }
        692 => {
            l.v299 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 693 } else { 694 });
        }
        693 => {
            l.v299 = 0_i64;
            return Some(694);
        }
        694 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(695);
        }
        695 => {
            let _ = (l.dest, 0_i64);
            let _ = ((l.dest.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.dest.wrapping_add(16_i64)), 0_i64);
            l.v352 = l.v333;
            l.src = 0_i64;
            return Some(if (sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 696 } else { 697 });
        }
        696 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(697);
        }
        697 => {
            l.v108 = l.dest;
            l.v20 = (l.dest.wrapping_add(8_i64));
            l.v51 = (l.dest.wrapping_add(16_i64));
            return Some(if (l.v345 != 0_i64) { 698 } else { 699 });
        }
        698 => {
            let _ = free(&[0_i64]);
            return Some(699);
        }
        699 => {
            l.v107 = (0_i64 as i8);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 700 } else { 702 });
        }
        700 => {
            return Some(767);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(769);
        }
        703 => {
            return Some(704);
        }
        704 => {
            l.v74 = l.v51;
            let _ = (((l.v348 as i64).wrapping_add(0_i64)), ((l.v351 as i64).wrapping_add(1_i64)));
            l.v69 = ((l.v362 as i64).wrapping_add(1_i64));
            l.v344 = (l.v362 as i64);
            l.v51 = (l.v351 as i64);
            return Some(705);
        }
        705 => {
            l.v394 = l.v383;
            l.v393 = (_mm_load_si128(&[(l.v382 as i64)]) as i128);
            l.v392 = ((l.v381 as i64) as i128);
            l.v6 = l.v249;
            l.v75 = ((l.na as i64) as f64);
            l.v8 = (((l.v348 as i64).wrapping_add(0_i64)) as u64);
            l.v7 = l.v349;
            l.v67 = l.v342;
            l.v68 = l.v344;
            return Some(706);
        }
        706 => {
            let _ = ((l.dest.wrapping_add(24_i64)), l.v6);
            let _ = ((l.dest.wrapping_add(32_i64)), (l.v392 as i64));
            let _ = ((l.dest.wrapping_add(48_i64)), (l.v393 as i64));
            l.v76 = l.v394;
            let _ = ((l.dest.wrapping_add(64_i64)), l.v394);
            let _ = ((l.dest.wrapping_add(72_i64)), l.v20);
            let _ = ((l.dest.wrapping_add(80_i64)), l.v51);
            let _ = ((l.dest.wrapping_add(88_i64)), (l.v8 as i64));
            let _ = ((l.dest.wrapping_add(96_i64)), l.v67);
            let _ = ((l.dest.wrapping_add(104_i64)), l.v68);
            let _ = (l.v347, l.v69);
            let _ = ((l.v347.wrapping_add(8_i64)), l.v7);
            let _ = (l.dest, l.v74);
            let _ = ((l.dest.wrapping_add(8_i64)), l.v72);
            let _ = ((l.dest.wrapping_add(16_i64)), 0_i64);
            l.v77 = (__readfsbyte(&[4294964696_i64]) as u8);
            return Some(if ((l.v77 as i64) == 0_i64) { 707 } else { 712 });
        }
        707 => {
            l.v78 = (((l.v343 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (__readfsqword(&[4294964664_i64]) == 0_i64) { 708 } else { 710 });
        }
        708 => {
            return Some(718);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(711);
        }
        711 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(712);
        }
        712 => {
            return Some(if ((l.v77 as i64) != 1_i64) { 713 } else { 714 });
        }
        713 => {
            let _ = sub_13980b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_225610(&[0_i64]);
            return Some(714);
        }
        714 => {
            let _ = sub_182f040(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(2632_i64)), 0_i64]);
            let _ = __writefsbyte(&[4294964696_i64, 0_i64]);
            l.v75 = ((l.na as i64) as f64);
            l.v78 = (((l.v343 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (__readfsqword(&[4294964664_i64]) != 0_i64) { 715 } else { 717 });
        }
        715 => {
            return Some(711);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(718);
        }
        718 => {
            let _ = __writefsqword(&[4294964664_i64, -1_i64]);
            l.v79 = (__readfsqword(&[4294964688_i64]) as u64);
            return Some(if ((l.v79 as i64) == __readfsqword(&[4294964672_i64])) { 719 } else { 720 });
        }
        719 => {
            let _ = sub_1e55e0(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(2624_i64)), 0_i64, 0_i64, 0_i64]);
            l.v75 = ((l.na as i64) as f64);
            l.v80 = ((__readfsqword(&[4294964664_i64]).wrapping_add(1_i64)) as u64);
            return Some(721);
        }
        _ => None,
    }
}

// split-helper 19/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part18(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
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
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v80 = (0_i64 as u64);
            return Some(721);
        }
        721 => {
            l.v81 = (__readfsqword(&[4294964680_i64]) as u64);
            l.v82 = (((l.v79 as i64).wrapping_shl((7_i64 as u32))) as u64);
            let _ = (((l.v81 as i64).wrapping_add(((l.v82 as i64).wrapping_add(112_i64)))), l.v347);
            let _ = (((l.v81 as i64).wrapping_add(((l.v82 as i64).wrapping_add(96_i64)))), (l.dest.wrapping_add(96_i64)));
            let _ = (((l.v81 as i64).wrapping_add(((l.v82 as i64).wrapping_add(80_i64)))), (l.dest.wrapping_add(80_i64)));
            let _ = (((l.v81 as i64).wrapping_add(((l.v82 as i64).wrapping_add(64_i64)))), (l.dest.wrapping_add(64_i64)));
            l.v83 = (_mm_loadu_si128(&[l.dest]) as i128);
            l.v84 = ((l.dest.wrapping_add(16_i64)) as i128);
            l.v85 = (_mm_loadu_si128(&[(l.dest.wrapping_add(32_i64))]) as i128);
            let _ = (((l.v81 as i64).wrapping_add(((l.v82 as i64).wrapping_add(48_i64)))), _mm_loadu_si128(&[(l.dest.wrapping_add(48_i64))]));
            let _ = (((l.v81 as i64).wrapping_add(((l.v82 as i64).wrapping_add(32_i64)))), (l.v85 as i64));
            let _ = (((l.v81 as i64).wrapping_add(((l.v82 as i64).wrapping_add(16_i64)))), (l.v84 as i64));
            let _ = (((l.v81 as i64).wrapping_add((l.v82 as i64))), (l.v83 as i64));
            let _ = __writefsqword(&[4294964688_i64, ((l.v79 as i64).wrapping_add(1_i64))]);
            let _ = __writefsqword(&[4294964664_i64, (l.v80 as i64)]);
            return Some(if (__readfsbyte(&[4294966808_i64]) != 1_i64) { 722 } else { 728 });
        }
        722 => {
            l.v309 = sub_1e5bb0(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(544_i64))]);
            l.v75 = ((l.na as i64) as f64);
            l.v78 = (l.v309 as f64);
            return Some(if (l.v309 == 0_i64) { 723 } else { 727 });
        }
        723 => {
            return Some(if (l.v345 != 0_i64) { 724 } else { 725 });
        }
        724 => {
            let _ = free(&[0_i64]);
            let _ = sub_225610(&[0_i64]);
            return Some(725);
        }
        725 => {
            return Some(726);
        }
        726 => {
            let _ = sub_225610(&[0_i64]);
            return Some(727);
        }
        727 => {
            return Some(728);
        }
        728 => {
            return Some(if ((l.v78 as i64) != 0_i64) { 729 } else { 730 });
        }
        729 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(730);
        }
        730 => {
            let _ = ((l.v78 as i64), -1_i64);
            l.v86 = ((l.v78 as i64).wrapping_add(40_i64));
            l.v87 = ((l.v78 as i64).wrapping_add(48_i64));
            l.v88 = (sub_a15f70(&[0_i64, 0_i64, 0_i64, 0_i64]) as u64);
            return Some(if (((l.v78 as i64).wrapping_add(24_i64)) == 0_i64) { 731 } else { 732 });
        }
        731 => {
            l.v310 = l.v86;
            l.v311 = ((l.v88 as i64) as u64);
            let _ = sub_176ed0(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            l.v88 = ((l.v311 as i64) as u64);
            return Some(732);
        }
        732 => {
            l.v51 = ((l.v78 as i64).wrapping_add(8_i64));
            let _ = (((l.v343 as i64).wrapping_add(0_i64)), (l.v78 as i64));
            l.v89 = ((l.v78 as i64).wrapping_add(16_i64));
            l.v20 = ((l.v88 as i64).wrapping_shr((57_i64 as u32)));
            l.v90 = (_mm_cvtsi32_si128(&[((l.v88 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v91 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v90 as i64), (l.v90 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            l.v93 = (-1_i64 as i128);
            l.v94 = 0_i64;
            l.v95 = 0_i64;
            return Some(733);
        }
        733 => {
            return Some(if (2_i64 != 0_i64) { 734 } else { 751 });
        }
        734 => {
            l.v96 = (l.v89 & (l.v88 as i64));
            l.v97 = (_mm_loadu_si128(&[(l.v51.wrapping_add(l.v96))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v97 as i64), (l.v91 as i64)])]));
            l.v99 = ((l.na as i64) as u64);
            return Some(if (0_i64 == 0_i64) { 735 } else { 749 });
        }
        735 => {
            return Some(736);
        }
        736 => {
            return Some(if (0_i64 != 1_i64) { 737 } else { 742 });
        }
        737 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v97 as i64)]));
            return Some(if (0_i64 == 0_i64) { 738 } else { 741 });
        }
        738 => {
            let _ = (0_i64, 0_i64);
            return Some(739);
        }
        739 => {
            l.v88 = ((l.v95.wrapping_add((l.v96.wrapping_add(16_i64)))) as u64);
            l.v95 = (l.v95 as i64).wrapping_add(16_i64);
            l.v93 = (-1_i64 as i128);
            return Some(733);
        }
        740 => {
            return Some(741);
        }
        741 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v89 & (l.v96.wrapping_add(0_i64))));
            return Some(742);
        }
        742 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v97 as i64), (l.v93 as i64)])]) != 0_i64) { 743 } else { 747 });
        }
        743 => {
            l.v115 = ((l.v51.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v115 as i64) >= 0_i64) { 744 } else { 745 });
        }
        744 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v51])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v115 = ((l.v51.wrapping_add(0_i64)) as i8);
            return Some(745);
        }
        745 => {
            let _ = ((l.v51.wrapping_add(0_i64)), l.v20);
            let _ = (((l.v51.wrapping_add(1_i64)).wrapping_add((l.v89 & (0_i64.wrapping_sub(16_i64))))), l.v20);
            l.v112 = (((l.v343 as i64).wrapping_add(0_i64)) as f64);
            let _ = ((((l.v343 as i64).wrapping_add(0_i64)).wrapping_add(24_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(((l.v343 as i64).wrapping_add(0_i64)).wrapping_add(24_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v115 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v116 = (l.v51.wrapping_add((-2_i64.wrapping_mul(0_i64))));
            let _ = (((l.v116.wrapping_add(-2_i64)).wrapping_add(0_i64)), l.v345);
            let _ = (((l.v116.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.s1);
            let _ = (((l.v116.wrapping_add(-1_i64)).wrapping_add(0_i64)), (l.v99 as i64));
            let _ = (((l.v116.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v79 as i64));
            return Some(765);
        }
        746 => {
            return Some(747);
        }
        747 => {
            let _ = (0_i64, 1_i64);
            return Some(739);
        }
        748 => {
            return Some(749);
        }
        749 => {
            return Some(751);
        }
        750 => {
            return Some(733);
        }
        751 => {
            let _ = (((l.v369 as i64).wrapping_add(0_i64)), l.v96);
            let _ = ((l.v368 as i64), l.v89);
            l.v348 = ((l.v91 as i64) as i128);
            let _ = ((l.v367 as i64), (l.v79 as i64));
            let _ = (((l.v357 as i64).wrapping_add(0_i64)), l.v95);
            l.v342 = 0_i64;
            l.v358 = ((l.v97 as i64) as i128);
            return Some(752);
        }
        752 => {
            return Some(if true { 753 } else { 762 });
        }
        753 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v100 = (l.v51.wrapping_add((-2_i64.wrapping_mul((l.v89 & (l.v96.wrapping_add(0_i64)))))));
            return Some(if ((l.v99 as i64) == ((l.v100.wrapping_add(-1_i64)).wrapping_add(0_i64))) { 754 } else { 758 });
        }
        754 => {
            l.v101 = l.v94;
            l.v102 = (({ let _ = (0_i64, [l.s1, ((0_i64.wrapping_add(-2_i64)).wrapping_add(1_i64)), 0_i64]); 0_i64 }) as i32);
            l.v94 = l.v101;
            l.v99 = ((l.na as i64) as u64);
            return Some(if ((l.v102 as i64) == 0_i64) { 755 } else { 757 });
        }
        755 => {
            return Some(762);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(758);
        }
        758 => {
            l.v103 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v103 = ((((((l.v103 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v66 = ((if ((l.v103 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v103 as i64));
            l.v96 = ((l.v369 as i64).wrapping_add(0_i64));
            l.v89 = (l.v368 as i64);
            l.v91 = (_mm_load_si128(&[(l.v348 as i64)]) as i128);
            l.v93 = (-1_i64 as i128);
            l.v79 = ((l.v367 as i64) as u64);
            l.v95 = ((l.v357 as i64).wrapping_add(0_i64));
            let _ = (0_i64, l.v342);
            l.v97 = (_mm_load_si128(&[(l.v358 as i64)]) as i128);
            return Some(if ((l.v66 as i64) != 0_i64) { 759 } else { 761 });
        }
        759 => {
            return Some(736);
        }
        _ => None,
    }
}

// split-helper 20/20 | addr=0x1398d50 | source=crates/kr-uijs/src/re.rs:153 | blocks=760..793
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398d50_part19(l: &mut Locals1398D50, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133dcc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d1770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            return Some(752);
        }
        762 => {
            l.v79 = ((l.v367 as i64) as u64);
            let _ = (((l.v100.wrapping_add(-1_i64)).wrapping_add(1_i64)), (l.v367 as i64));
            l.v112 = (((l.v343 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v345 != 0_i64) { 763 } else { 764 });
        }
        763 => {
            let _ = free(&[0_i64]);
            return Some(764);
        }
        764 => {
            return Some(765);
        }
        765 => {
            // ++**(_QWORD **)&v112;
            l.v117 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v79 as i64), 0_i64]), 0_i64]) as i128);
            l.na = (((_mm_unpackhi_pd(&[(l.v117 as i64), (l.v117 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v117 as i64).wrapping_add(0_i64)))) as f64);
            l.v107 = (1_i64 as i8);
            l.v108 = -1_i64;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 766 } else { 768 });
        }
        766 => {
            return Some(767);
        }
        767 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(768);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(if ((l.v373.wrapping_add(0_i64)) != 0_i64) { 770 } else { 771 });
        }
        770 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(771);
        }
        771 => {
            return Some(772);
        }
        772 => {
            return Some(if (sub_1e46ef0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v370.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) == 0_i64) { 773 } else { 775 });
        }
        773 => {
            l.a1 = l.v363;
            let _ = (l.v363, 7_i64);
            return Some(789);
        }
        774 => {
            return Some(775);
        }
        775 => {
            return Some(if ((l.v107 as i64) == 0_i64) { 776 } else { 778 });
        }
        776 => {
            l.v118 = l.v370;
            let _ = sub_1e490f0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v370.wrapping_add(8_i64))]); 0_i64 })]);
            l.a1 = l.v363;
            return Some(780);
        }
        777 => {
            return Some(778);
        }
        778 => {
            l.v352 = (((((l.v352 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            l.src = (l.na as i64);
            l.v118 = l.v370;
            let _ = sub_13d1770(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e78350(&[0_i64]);
            l.v119 = ((l.dest.wrapping_add(0_i64)) as i8);
            return Some(if ((l.dest.wrapping_add(0_i64)) == 255_i64) { 779 } else { 788 });
        }
        779 => {
            l.a1 = l.v363;
            return Some(780);
        }
        780 => {
            l.v352 = l.v108;
            l.src = l.v20;
            let _ = (l.v354, l.v51);
            return Some(if (l.v108 == -1_i64) { 781 } else { 782 });
        }
        781 => {
            let _ = sub_1e490f0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v118.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(786);
        }
        782 => {
            let _ = sub_133dcc0(&[0_i64, 0_i64, 0_i64]);
            l.v123 = ((l.dest.wrapping_add(0_i64)) as i8);
            return Some(if ((l.dest.wrapping_add(0_i64)) != 255_i64) { 783 } else { 785 });
        }
        783 => {
            let _ = ((l.a1.wrapping_add(3_i64)), (l.dest.wrapping_add(3_i64)));
            let _ = ((l.a1.wrapping_add(1_i64)), (l.dest.wrapping_add(1_i64)));
            l.v124 = ((l.dest.wrapping_add(4_i64)) as i32);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.dest.wrapping_add(24_i64)));
            let _ = ((l.a1.wrapping_add(40_i64)), (l.dest.wrapping_add(40_i64)));
            let _ = ((l.a1.wrapping_add(56_i64)), (l.dest.wrapping_add(56_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.dest.wrapping_add(8_i64)));
            let _ = (l.a1, (l.v123 as i64));
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v124 as i64));
            l._ret = l.a1;
            return None;
        }
        784 => {
            return Some(785);
        }
        785 => {
            return Some(786);
        }
        786 => {
            let _ = ((l.a1.wrapping_add(4_i64)), 2_i64);
            let _ = (l.a1, -1_i64);
            l._ret = l.a1;
            return None;
        }
        787 => {
            return Some(788);
        }
        788 => {
            l.a1 = l.v363;
            let _ = ((l.v363.wrapping_add(64_i64)), (l.dest.wrapping_add(64_i64)));
            l.v120 = ((l.dest.wrapping_add(1_i64)) as i128);
            l.v121 = ((l.dest.wrapping_add(17_i64)) as i128);
            l.v122 = (_mm_loadu_si128(&[(l.dest.wrapping_add(33_i64))]) as i128);
            let _ = ((l.a1.wrapping_add(49_i64)), _mm_loadu_si128(&[(l.dest.wrapping_add(49_i64))]));
            let _ = ((l.a1.wrapping_add(33_i64)), (l.v122 as i64));
            let _ = ((l.a1.wrapping_add(17_i64)), (l.v121 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v120 as i64));
            let _ = (l.a1, (l.v119 as i64));
            return Some(789);
        }
        789 => {
            return Some(if ((l.v108.wrapping_sub(1_i64)) <= -3_i64) { 790 } else { 791 });
        }
        790 => {
            let _ = free(&[0_i64]);
            return Some(791);
        }
        791 => {
            l._ret = l.a1;
            return None;
        }
        792 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1398d50 | size=15443B | source=crates/kr-uijs/src/re.rs:153
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1398d50(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut l = Locals1398D50 {
        a1,
        a2,
        a3,
        a4,
        dest: 0_i64,
        i: 0_i64,
        n: 0_i64,
        na: 0.0_f64,
        nb: 0.0_f64,
        nc: 0_i64,
        nd: 0_i64,
        ne: 0_i64,
        nf: 0_i64,
        ng: 0_i64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i32,
        s1b: 0_i32,
        s1c: 0_i32,
        s1d: 0_i32,
        s1e: 0_i32,
        s1f: 0_i32,
        s1g: 0_i32,
        s1h: 0_i32,
        s1i: 0_i32,
        s1j: 0_i32,
        s1k: 0_i32,
        si128: 0_i128,
        size: 0_i64,
        src: 0_i64,
        v10: 0_i8,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i32,
        v103: 0_i32,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i8,
        v108: 0_i64,
        v109: 0_i32,
        v11: 0_i128,
        v110: 0_u32,
        v111: 0_u8,
        v112: 0.0_f64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i8,
        v116: 0_i64,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i8,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i8,
        v124: 0_i32,
        v125: 0_i64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i32,
        v133: 0_i32,
        v134: 0_i32,
        v135: 0_i32,
        v136: 0_u8,
        v137: 0_i64,
        v138: 0_u64,
        v139: 0_i64,
        v14: 0_i128,
        v140: 0_u32,
        v141: 0_u32,
        v142: 0_u32,
        v143: 0_u64,
        v144: 0_u64,
        v145: 0_u64,
        v146: 0_u64,
        v147: 0_i32,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_u64,
        v152: 0_u64,
        v153: 0_i64,
        v154: 0_i8,
        v155: 0_u32,
        v156: 0_i32,
        v157: 0_i64,
        v158: 0_u64,
        v159: 0_i8,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_u64,
        v165: 0_i64,
        v166: 0_u64,
        v167: 0_u64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_u64,
        v172: 0_u64,
        v173: 0_u64,
        v174: 0_u64,
        v175: 0_i64,
        v176: 0_u64,
        v177: 0_u64,
        v178: 0_i64,
        v179: 0_u64,
        v18: 0_i64,
        v180: 0_u64,
        v181: 0_u64,
        v182: 0_u64,
        v183: 0_u64,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_u64,
        v188: 0_i64,
        v189: 0_u64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_u64,
        v193: 0_u64,
        v194: 0_u64,
        v195: 0_i8,
        v196: 0_u32,
        v197: 0_i8,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i32,
        v201: 0_u64,
        v202: 0_i32,
        v203: 0_i64,
        v204: 0_i8,
        v205: 0_u32,
        v206: 0_i8,
        v207: 0_i32,
        v208: 0_i64,
        v209: 0_i32,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i32,
        v212: 0_i64,
        v213: 0_i32,
        v214: 0_i64,
        v215: 0_u64,
        v216: 0_u32,
        v217: 0_i32,
        v218: 0_i64,
        v219: 0_u64,
        v22: 0_i64,
        v220: 0_u32,
        v221: 0_u64,
        v222: 0_i32,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_u32,
        v226: 0_i32,
        v227: 0_i64,
        v228: 0_i32,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_u64,
        v231: 0_i32,
        v232: 0_i64,
        v233: 0_u64,
        v234: 0_u64,
        v235: 0_i128,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0.0_f64,
        v239: 0_i128,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v245: 0_i128,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_u64,
        v250: 0_i64,
        v251: 0_i128,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i128,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_u64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v266: 0_i128,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_u64,
        v270: 0_i64,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i32,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i128,
        v29: 0_u64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v295: 0_i128,
        v297: 0_i64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i128,
        v302: 0_i128,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_u64,
        v310: 0_i64,
        v311: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v333: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i128,
        v338: 0_i128,
        v339: 0_i128,
        v34: 0_u64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i128,
        v344: 0_i64,
        v345: 0_i64,
        v347: 0_i64,
        v348: 0_i128,
        v349: 0_i64,
        v35: 0_u64,
        v350: 0_i8,
        v351: 0_i128,
        v352: 0_i64,
        v354: 0_i64,
        v355: 0_i128,
        v357: 0_i128,
        v358: 0_i128,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i128,
        v363: 0_i64,
        v365: 0_i128,
        v366: 0_i64,
        v367: 0_i128,
        v368: 0_i128,
        v369: 0_i128,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v376: 0_i64,
        v377: 0_i128,
        v378: 0_i128,
        v379: 0_i128,
        v38: 0_i64,
        v380: 0_i128,
        v381: 0_i128,
        v382: 0_i128,
        v383: 0_i64,
        v384: 0_i128,
        v385: 0_i128,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_u64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i128,
        v393: 0_i128,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i128,
        v40: 0_u64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i8,
        v404: 0_i64,
        v405: 0_i128,
        v406: 0_i128,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i128,
        v412: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_u64,
        v62: 0_i128,
        v64: 0_i64,
        v65: 0_i32,
        v66: false,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0.0_f64,
        v71: 0.0_f64,
        v72: 0_i64,
        v74: 0_i64,
        v75: 0.0_f64,
        v76: 0_i64,
        v77: 0_u8,
        v78: 0.0_f64,
        v79: 0_u64,
        v8: 0_u64,
        v80: 0_u64,
        v81: 0_u64,
        v82: 0_u64,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i128,
        v91: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i128,
        v99: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1398d50_part0(&mut l, _pc),
            1 => sub_1398d50_part1(&mut l, _pc),
            2 => sub_1398d50_part2(&mut l, _pc),
            3 => sub_1398d50_part3(&mut l, _pc),
            4 => sub_1398d50_part4(&mut l, _pc),
            5 => sub_1398d50_part5(&mut l, _pc),
            6 => sub_1398d50_part6(&mut l, _pc),
            7 => sub_1398d50_part7(&mut l, _pc),
            8 => sub_1398d50_part8(&mut l, _pc),
            9 => sub_1398d50_part9(&mut l, _pc),
            10 => sub_1398d50_part10(&mut l, _pc),
            11 => sub_1398d50_part11(&mut l, _pc),
            12 => sub_1398d50_part12(&mut l, _pc),
            13 => sub_1398d50_part13(&mut l, _pc),
            14 => sub_1398d50_part14(&mut l, _pc),
            15 => sub_1398d50_part15(&mut l, _pc),
            16 => sub_1398d50_part16(&mut l, _pc),
            17 => sub_1398d50_part17(&mut l, _pc),
            18 => sub_1398d50_part18(&mut l, _pc),
            19 => sub_1398d50_part19(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1398720 | source=crates/kr-uijs/src/re.rs:179 | blocks=85 | chunks=3
#[allow(dead_code)]
struct Locals1398720 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i32,
    i: i64,
    j: i64,
    si128: i128,
    v10: i8,
    v11: i64,
    v12: i32,
    v13: i128,
    v14: i128,
    v15: u64,
    v16: i8,
    v17: i128,
    v18: u8,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: bool,
    v25: u64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: i64,
    v36: i64,
    v37: i64,
    v39: i64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: i64,
    v47: i64,
    v48: i128,
    v49: i128,
    v50: i128,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i8,
    v65: i64,
    v66: i128,
    v67: i128,
    v68: i64,
    v69: i64,
    v7: i128,
    v8: i128,
    v9: i128,
    _ret: i64,
}

// split-helper 1/3 | addr=0x1398720 | source=crates/kr-uijs/src/re.rs:179 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398720_part0(l: &mut Locals1398720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1333ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_135f6d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13e8a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a4 as i64) != 0_i64) { 1 } else { 7 });
        }
        1 => {
            let _ = sub_13e8a80(&[0_i64, 0_i64, l.a3]);
            return Some(if ((l.v56 as i64) != 255_i64) { 2 } else { 6 });
        }
        2 => {
            l.v6 = malloc(&[0_i64]);
            return Some(if (l.v6 == 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(4);
        }
        4 => {
            let _ = (l.v6, 1_i64);
            let _ = ((l.v6.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v6.wrapping_add(10_i64)), l.v60);
            l.v7 = ((l.v56 as i64) as i128);
            l.v8 = ((l.v57 as i64) as i128);
            l.v9 = ((l.v58 as i64) as i128);
            let _ = ((l.v6.wrapping_add(4_i64)), (l.v59 as i64));
            let _ = ((l.v6.wrapping_add(3_i64)), (l.v9 as i64));
            let _ = ((l.v6.wrapping_add(2_i64)), (l.v8 as i64));
            let _ = ((l.v6.wrapping_add(1_i64)), (l.v7 as i64));
            let _ = ((l.v57 as i64), l.v6);
            let _ = (((l.v57 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v59 as i64), -1_i64);
            l.v10 = (9_i64 as i8);
            l.v11 = 1_i64;
            return Some(9);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(12);
        }
        7 => {
            l.v64 = (0_i64 as i8);
            let _ = sub_135f6d0(&[0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(448_i64))]); 0_i64 })]);
            l.v10 = ((l.v56 as i64) as i8);
            return Some(if ((l.v56 as i64) != 255_i64) { 8 } else { 11 });
        }
        8 => {
            l.v11 = ((l.v56 as i64).wrapping_add(1_i64));
            return Some(9);
        }
        9 => {
            l.v12 = (((l.v56 as i64).wrapping_add(1_i64)) as i32);
            let _ = ((l.a1.wrapping_add(4_i64)), DWORD1(&[(l.v56 as i64)]));
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v12 as i64));
            l.v13 = ((l.v58 as i64) as i128);
            l.v14 = ((l.v59 as i64) as i128);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v57 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v13 as i64));
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v14 as i64));
            let _ = ((l.a1.wrapping_add(64_i64)), l.v60);
            let _ = (l.a1, (l.v10 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v11);
            l._ret = l.a1;
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v15 = (((l.v56 as i64).wrapping_add(1_i64)) as u64);
            let _ = sub_13d99b0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(448_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v16 = ((l.v64 as i64) as i8);
            return Some(if ((l.v64 as i64) != -1_i64) { 13 } else { 15 });
        }
        13 => {
            let _ = ((l.a1.wrapping_add(64_i64)), l.v68);
            l.v17 = ((l.v66 as i64) as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v67 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v17 as i64));
            let _ = qmemcpy(&[l.v61, l.v65, 31_i64]);
            let _ = qmemcpy(&[l.v69, l.v65, 31_i64]);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v65.wrapping_add(15_i64)));
            let _ = ((l.a1.wrapping_add(1_i64)), l.v69);
            let _ = (l.a1, (l.v16 as i64));
            l._ret = l.a1;
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v18 = (__readfsbyte(&[4294964696_i64]) as u8);
            return Some(if ((l.v18 as i64) != 0_i64) { 16 } else { 23 });
        }
        16 => {
            return Some(if ((l.v18 as i64) != 1_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_225610(&[0_i64]);
            return Some(18);
        }
        18 => {
            let _ = sub_182f040(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(2632_i64)), 0_i64]);
            let _ = __writefsbyte(&[4294964696_i64, 0_i64]);
            l.v19 = (__readfsqword(&[4294964664_i64]) as u64);
            return Some(if ((l.v19 as i64) < 9223372036854775807_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(27);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            let _ = sub_172700(&[0_i64]);
            return Some(23);
        }
        23 => {
            l.v19 = (__readfsqword(&[4294964664_i64]) as u64);
            return Some(if ((l.v19 as i64) >= 9223372036854775807_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(22);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v63 = l.a3;
            let _ = __writefsqword(&[4294964664_i64, ((l.v19 as i64).wrapping_add(1_i64))]);
            return Some(if ((l.v15 as i64) < __readfsqword(&[4294964688_i64])) { 28 } else { 80 });
        }
        28 => {
            l.v20 = (__readfsqword(&[4294964680_i64]).wrapping_add(((l.v15 as i64).wrapping_shl((7_i64 as u32)))));
            l.v21 = l.v20;
            return Some(if (l.v20 == -1_i64) { 29 } else { 38 });
        }
        29 => {
            l.v27 = (l.v20.wrapping_add(1_i64));
            l.v28 = (l.v27.wrapping_add(88_i64));
            l.v29 = (16_i64.wrapping_mul((l.v27.wrapping_add(96_i64))));
            l.v30 = 0_i64;
            l.i = 0_i64;
            return Some(30);
        }
        30 => {
            return Some(if (l.v29 != l.i) { 31 } else { 37 });
        }
        31 => {
            l.v32 = (l.v28.wrapping_add(l.i));
            return Some(if (l.v32 != 0_i64) { 33 } else { 36 });
        }
        32 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(30);
        }
        33 => {
            let _ = sub_1333ec0(&[0_i64, (0_i64.wrapping_add(7_i64)), 0_i64, (0_i64.wrapping_add(16_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v28.wrapping_add((l.i.wrapping_add(8_i64))))]); 0_i64 })]);
            return Some(if ((l.v56 as i64) != 255_i64) { 34 } else { 35 });
        }
        34 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v30 = (l.v30 as i64).wrapping_add(1_i64) as i64;
            return Some(30);
        }
        37 => {
            return Some(79);
        }
        38 => {
            let _ = ((l.v56 as i64), 0_i64);
            let _ = (((l.v56 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v57 as i64), 0_i64);
            return Some(if (l.v21 == 2_i64) { 39 } else { 42 });
        }
        39 => {
            l.v22 = ((l.v20.wrapping_add(11_i64)).wrapping_add(32_i64));
            l.v23 = ((l.v22.wrapping_add(184_i64)).wrapping_add(48_i64));
            l.v24 = ((if ((l.v22.wrapping_add(176_i64)) as u64).overflowing_add(l.v23 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v25 = (((l.v22.wrapping_add(176_i64)).wrapping_add(l.v23)) as u64);
            l.v26 = (-1_i64 as u64);
            return Some(if (!((l.v24 as i64) != 0_i64)) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x1398720 | source=crates/kr-uijs/src/re.rs:179 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398720_part1(l: &mut Locals1398720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1333ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e71e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v26 = ((l.v25 as i64) as u64);
            return Some(41);
        }
        41 => {
            return Some(43);
        }
        42 => {
            l.v26 = ((l.v20.wrapping_add(14_i64)) as u64);
            return Some(43);
        }
        43 => {
            return Some(if ((l.v26 as i64) != 0_i64) { 44 } else { 57 });
        }
        44 => {
            let _ = sub_177460(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v33 = ((l.v56 as i64).wrapping_add(1_i64));
            l.v52 = (l.v57 as i64);
            l.v53 = (((l.v56 as i64).wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul((l.v57 as i64)))));
            return Some(if ((l.v26 as i64) != 1_i64) { 45 } else { 56 });
        }
        45 => {
            l.v54 = (((l.v26 as i64).wrapping_sub(1_i64)) & 7_i64);
            return Some(if ((l.v26 as i64) < 9_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(52);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v55 = ((((l.v26 as i64).wrapping_sub(1_i64)) & -8_i64) as u64);
            return Some(49);
        }
        49 => {
            let _ = (l.v53, 0_i64);
            let _ = ((l.v53.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v53.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v53.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v53.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v53.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v53.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v53.wrapping_add(14_i64)), 0_i64);
            l.v53 = (l.v53 as i64).wrapping_add(16_i64);
            l.v55 = ((l.v55 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v55 as i64) != 0_i64) { 49 } else { 50 });
        }
        50 => {
            return Some(if ((((l.v26 as i64).wrapping_sub(1_i64)) & 7_i64) != 0_i64) { 51 } else { 55 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = (l.v53, 0_i64);
            l.v53 = (l.v53 as i64).wrapping_add(2_i64);
            l.v54 = (l.v54 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v54 != 0_i64) { 53 } else { 54 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v52 = ((l.v26 as i64).wrapping_add((l.v52.wrapping_sub(1_i64))));
            return Some(56);
        }
        56 => {
            let _ = (l.v53, 0_i64);
            l.v34 = ((l.v52.wrapping_add(1_i64)) as u64);
            return Some(58);
        }
        57 => {
            l.v33 = 0_i64;
            l.v34 = (0_i64 as u64);
            return Some(58);
        }
        58 => {
            let _ = ((l.v57 as i64), (l.v34 as i64));
            l.v35 = (l.v20.wrapping_add(15_i64));
            l.v36 = (l.v35.wrapping_add(40_i64));
            return Some(if (l.v36 != 0_i64) { 59 } else { 68 });
        }
        59 => {
            l.v37 = (l.v35.wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v37])])));
            l.v39 = (l.v37.wrapping_add(1_i64));
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if (0_i64 == 0_i64) { 62 } else { 64 });
        }
        62 => {
            l.si128 = (_mm_load_si128(&[l.v39]) as i128);
            l.v37 = (l.v37 as i64).wrapping_sub(32_i64);
            l.v39 = (l.v39 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(61);
        }
        63 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(61);
        }
        64 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v42 = (l.v37.wrapping_add(((32_i64.wrapping_mul(0_i64)).wrapping_neg())));
            l.v43 = ((l.v42.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v43 as i64) >= (l.v34 as i64)) { 65 } else { 66 });
        }
        65 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(66);
        }
        66 => {
            let _ = ((l.v33.wrapping_add((16_i64.wrapping_mul((l.v43 as i64))))), _mm_loadu_si128(&[(l.v42.wrapping_sub(24_i64))]));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v36 = (l.v36 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v36 != 0_i64) { 60 } else { 67 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v62 = (l.v56 as i64);
            l.v44 = (16_i64.wrapping_mul((l.v34 as i64)));
            l.v45 = 0_i64;
            l.j = 0_i64;
            return Some(69);
        }
        69 => {
            return Some(if (l.v44 != l.j) { 70 } else { 76 });
        }
        70 => {
            l.v47 = (l.v33.wrapping_add(l.j));
            return Some(if (l.v47 != 0_i64) { 72 } else { 75 });
        }
        71 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(69);
        }
        72 => {
            let _ = sub_1333ec0(&[0_i64, (0_i64.wrapping_add(7_i64)), 0_i64, 0_i64, (0_i64.wrapping_add((l.j.wrapping_add(8_i64))))]);
            return Some(if ((l.v56 as i64) != 255_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_e71e80(&[0_i64]);
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v45 = (l.v45 as i64).wrapping_add(1_i64) as i64;
            return Some(69);
        }
        76 => {
            return Some(if (l.v62 != 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = free(&[0_i64]);
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x1398720 | source=crates/kr-uijs/src/re.rs:179 | blocks=80..85
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1398720_part2(l: &mut Locals1398720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d1770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = __writefsqword(&[4294964664_i64, (__readfsqword(&[4294964664_i64]).wrapping_sub(1_i64))]);
            let _ = ((l.v69.wrapping_add(7_i64)), (l.v65.wrapping_add(7_i64)));
            let _ = (((l.v69.wrapping_add(2_i64)).wrapping_add(7_i64)), (l.v65.wrapping_add(23_i64)));
            let _ = ((l.v61.wrapping_add(7_i64)), (l.v65.wrapping_add(7_i64)));
            let _ = ((l.v61.wrapping_add(23_i64)), (l.v65.wrapping_add(23_i64)));
            l.v64 = (7_i64 as i8);
            let _ = qmemcpy(&[l.v65, l.v61, 23_i64]);
            let _ = sub_13d1770(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e78350(&[0_i64]);
            return Some(if ((l.v56 as i64) == 255_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = ((l.a1.wrapping_add(4_i64)), 1_i64);
            let _ = (l.a1, -1_i64);
            return Some(83);
        }
        82 => {
            let _ = ((l.a1.wrapping_add(64_i64)), l.v60);
            l.v48 = ((l.v56 as i64) as i128);
            l.v49 = ((l.v57 as i64) as i128);
            l.v50 = ((l.v58 as i64) as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v59 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v50 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v49 as i64));
            let _ = (l.a1, (l.v48 as i64));
            return Some(83);
        }
        83 => {
            l._ret = l.a1;
            return None;
        }
        84 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1398720 | size=1567B | source=crates/kr-uijs/src/re.rs:179
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1398720(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i32) -> i64 {
    let mut l = Locals1398720 {
        a1,
        a2,
        a3,
        a4,
        i: 0_i64,
        j: 0_i64,
        si128: 0_i128,
        v10: 0_i8,
        v11: 0_i64,
        v12: 0_i32,
        v13: 0_i128,
        v14: 0_i128,
        v15: 0_u64,
        v16: 0_i8,
        v17: 0_i128,
        v18: 0_u8,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: false,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v39: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i128,
        v50: 0_i128,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i8,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i128,
        v8: 0_i128,
        v9: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1398720_part0(&mut l, _pc),
            1 => sub_1398720_part1(&mut l, _pc),
            2 => sub_1398720_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=270 | chunks=7
#[allow(dead_code)]
struct Locals1396700 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i32,
    v10: i128,
    v100: i128,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: i64,
    v107: bool,
    v108: i64,
    v109: bool,
    v11: i8,
    v110: f64,
    v111: i8,
    v112: u8,
    v113: i32,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: u64,
    v122: i64,
    v123: i64,
    v124: i8,
    v125: u64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i32,
    v13: i64,
    v130: i64,
    v131: i64,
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
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v151: i64,
    v152: i128,
    v153: i64,
    v154: i64,
    v155: u128,
    v156: i64,
    v157: i128,
    v158: i64,
    v159: i32,
    v16: i128,
    v160: i64,
    v161: i8,
    v162: i128,
    v17: i128,
    v18: i128,
    v20: i64,
    v21: i64,
    v22: i128,
    v23: i128,
    v24: i128,
    v25: bool,
    v26: i64,
    v27: i128,
    v28: i64,
    v29: i8,
    v30: i32,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: u8,
    v4: i32,
    v40: u64,
    v41: u64,
    v42: u64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: u64,
    v51: i64,
    v52: u64,
    v53: i8,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i8,
    v58: i64,
    v59: i64,
    v60: i8,
    v61: u64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i8,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: i8,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i128,
    v80: i128,
    v81: i64,
    v82: u64,
    v83: u64,
    v84: i64,
    v85: u64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i64,
    v92: i8,
    v93: i64,
    v94: i64,
    v95: u32,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/7 | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1396700_part0(l: &mut Locals1396700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1353f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_135f6d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13e8a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13eb6b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        0 => {
            // __m256i ptr;
            l.v4 = ((l.a4 as i64) as i32);
            return Some(if ((l.a4 as i64) <= 0_i64) { 1 } else { 15 });
        }
        1 => {
            l.v157 = ((((((l.v157 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = sub_135f6d0(&[0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(448_i64))]); 0_i64 })]);
            l.v11 = ((l.v146.wrapping_add(0_i64)) as i8);
            l.v12 = ((l.v146.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v146.wrapping_add(0_i64)) != 255_i64) { 2 } else { 6 });
        }
        2 => {
            l.v13 = (l.v146.wrapping_add(40_i64));
            return Some(3);
        }
        3 => {
            let _ = ((l.v144.wrapping_add(3_i64)), (l.v146.wrapping_add(4_i64)));
            let _ = (l.v144, (l.v146.wrapping_add(1_i64)));
            let _ = (l.v147, (l.v146.wrapping_add(16_i64)));
            l.v14 = (l.v146.wrapping_add(32_i64));
            l.v155 = ((l.v146.wrapping_add(48_i64)) as u128);
            l.v156 = (l.v146.wrapping_add(64_i64));
            return Some(4);
        }
        4 => {
            l.v162 = (l.v147 as i128);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v147);
            let _ = (l.a1, (l.v11 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), l.v144);
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v144.wrapping_add(3_i64)));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v12 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), l.v14);
            let _ = ((l.a1.wrapping_add(40_i64)), l.v13);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v155 as i64));
            let _ = ((l.a1.wrapping_add(64_i64)), l.v156);
            l._ret = l.a1;
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = ((l.v146.wrapping_add(0_i64)), 0_i64);
            let _ = sub_1353f50(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(448_i64))]); 0_i64 })]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 8 } else { 13 });
        }
        8 => {
            l.v15 = malloc(&[0_i64]);
            return Some(if (l.v15 == 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = (l.v15, 1_i64);
            let _ = ((l.v15.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v15.wrapping_add(10_i64)), l.v153);
            l.v16 = (0_i64 as i128);
            l.v17 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v18 = (l.v151 as i128);
            let _ = ((l.v15.wrapping_add(4_i64)), (l.v152 as i64));
            let _ = ((l.v15.wrapping_add(3_i64)), (l.v18 as i64));
            let _ = ((l.v15.wrapping_add(2_i64)), (l.v17 as i64));
            let _ = ((l.v15.wrapping_add(1_i64)), (l.v16 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v15);
            let _ = ((0_i64.wrapping_add(3_i64)), -1_i64);
            let _ = ((l.v152 as i64), -1_i64);
            l.v14 = (l.v151.wrapping_add(0_i64));
            l.v155 = (__PAIR128__(&[((l.v152 as i64).wrapping_add(1_i64)), -1_i64]) as u128);
            l.v156 = l.v153;
            let _ = (l.v144, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v144.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v147, l.v15);
            let _ = ((l.v147.wrapping_add(8_i64)), -1_i64);
            l.v11 = (9_i64 as i8);
            l.v12 = (2_i64 as u64);
            l.v13 = 0_i64;
            return Some(4);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(29);
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = sub_13e8a80(&[0_i64, 0_i64, l.a3]);
            return Some(if ((l.v146.wrapping_add(0_i64)) != 255_i64) { 16 } else { 20 });
        }
        16 => {
            l.v7 = malloc(&[0_i64]);
            return Some(if (l.v7 == 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(18);
        }
        18 => {
            let _ = (l.v7, 1_i64);
            let _ = ((l.v7.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v7.wrapping_add(10_i64)), (l.v146.wrapping_add(64_i64)));
            l.v8 = (l.v146 as i128);
            l.v9 = ((l.v146.wrapping_add(16_i64)) as i128);
            l.v10 = ((l.v146.wrapping_add(32_i64)) as i128);
            let _ = ((l.v7.wrapping_add(4_i64)), (l.v146.wrapping_add(48_i64)));
            let _ = ((l.v7.wrapping_add(3_i64)), (l.v10 as i64));
            let _ = ((l.v7.wrapping_add(2_i64)), (l.v9 as i64));
            let _ = ((l.v7.wrapping_add(1_i64)), (l.v8 as i64));
            let _ = ((l.v146.wrapping_add(16_i64)), l.v7);
            let _ = ((l.v146.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.v146.wrapping_add(48_i64)), -1_i64);
            l.v11 = (9_i64 as i8);
            l.v12 = (1_i64 as u64);
            l.v13 = 0_i64;
            return Some(3);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v12 = ((l.v146.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v4 as i64) == 1_i64) { 21 } else { 23 });
        }
        21 => {
            l.v4 = (0_i64 as i32);
            return Some(7);
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = sub_13eb6b0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(1_i64.wrapping_sub((l.v4 as i64)))]); 0_i64 }), l.a3]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 24 } else { 28 });
        }
        24 => {
            l.v15 = malloc(&[0_i64]);
            return Some(if (l.v15 == 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(26);
        }
        26 => {
            return Some(11);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v4 = ((l.v4 as i64).wrapping_sub(2_i64) as i32);
            return Some(29);
        }
        29 => {
            l.v20 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v4 as i64) != 0_i64) { 30 } else { 36 });
        }
        30 => {
            let _ = sub_13e8a80(&[0_i64, 0_i64, l.a3]);
            return Some(if ((l.v146.wrapping_add(0_i64)) != 255_i64) { 31 } else { 35 });
        }
        31 => {
            l.v21 = malloc(&[0_i64]);
            return Some(if (l.v21 == 0_i64) { 32 } else { 33 });
        }
        32 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(33);
        }
        33 => {
            let _ = (l.v21, 1_i64);
            let _ = ((l.v21.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v21.wrapping_add(10_i64)), (l.v146.wrapping_add(64_i64)));
            l.v22 = (l.v146 as i128);
            l.v23 = ((l.v146.wrapping_add(16_i64)) as i128);
            l.v24 = ((l.v146.wrapping_add(32_i64)) as i128);
            let _ = ((l.v21.wrapping_add(4_i64)), (l.v146.wrapping_add(48_i64)));
            let _ = ((l.v21.wrapping_add(3_i64)), (l.v24 as i64));
            let _ = ((l.v21.wrapping_add(2_i64)), (l.v23 as i64));
            let _ = ((l.v21.wrapping_add(1_i64)), (l.v22 as i64));
            let _ = ((l.v146.wrapping_add(16_i64)), l.v21);
            let _ = ((l.v146.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.v146.wrapping_add(48_i64)), -1_i64);
            l.v11 = (9_i64 as i8);
            l.v12 = (3_i64 as u64);
            l.v13 = 0_i64;
            return Some(38);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(45);
        }
        36 => {
            l.v157 = ((((((l.v157 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = sub_135f6d0(&[0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(448_i64))]); 0_i64 })]);
            l.v11 = ((l.v146.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v146.wrapping_add(0_i64)) != 255_i64) { 37 } else { 44 });
        }
        37 => {
            l.v12 = ((l.v146.wrapping_add(8_i64)) as u64);
            l.v13 = (l.v146.wrapping_add(40_i64));
            return Some(38);
        }
        38 => {
            let _ = ((l.v144.wrapping_add(3_i64)), (l.v146.wrapping_add(4_i64)));
            let _ = (l.v144, (l.v146.wrapping_add(1_i64)));
            let _ = (l.v147, (l.v146.wrapping_add(16_i64)));
            l.v14 = (l.v146.wrapping_add(32_i64));
            l.v155 = ((l.v146.wrapping_add(48_i64)) as u128);
            l.v156 = (l.v146.wrapping_add(64_i64));
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v20 != -1_i64) { 39 } else { 42 });
        }
        39 => {
            l.v25 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1396700_part1(l: &mut Locals1396700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cf680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3c5f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = free(&[0_i64]);
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(4);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v121 = ((l.v146.wrapping_add(8_i64)) as u64);
            l.v26 = (0_i64.wrapping_add(1_i64));
            l.v162 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v147.wrapping_add(8_i64)), (0_i64.wrapping_add(2_i64)));
            l.v148 = l.a3;
            let _ = (l.v147, (0_i64.wrapping_add(1_i64)));
            let _ = sub_13cf680(&[0_i64, 0_i64]);
            l.v27 = (0_i64 as i128);
            l.v28 = (0_i64.wrapping_add(2_i64));
            l.v29 = ((0_i64.wrapping_add(24_i64)) as i8);
            return Some(if (l.v26 != -1_i64) { 46 } else { 50 });
        }
        46 => {
            l.v25 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(231);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v30 = ((l.v147.wrapping_add(16_i64)) as i32);
            l.v31 = (l.v147.wrapping_add(8_i64));
            l.v112 = ((l.v29 as i64) as u8);
            return Some(if ((l.v147.wrapping_add(8_i64)) != 0_i64) { 51 } else { 61 });
        }
        51 => {
            return Some(if ((l.v147.wrapping_add(8_i64)) == 1_i64) { 52 } else { 56 });
        }
        52 => {
            l.v32 = malloc(&[0_i64]);
            return Some(if (l.v32 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(89);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v33 = l.v32;
            let _ = ((l.v32.wrapping_add(1_i64)), 1_i64);
            l.v31 = (l.v32.wrapping_add(2_i64));
            let _ = ((l.v147.wrapping_add(8_i64)), l.v31);
            let _ = (l.v33, 2_i64);
            l.v29 = ((l.v112 as i64) as i8);
            return Some(60);
        }
        56 => {
            l.v25 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(231);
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
            l.v157 = ((l.v27 as i64) as i128);
            let _ = ((l.v158.wrapping_add(0_i64)), l.v26);
            let _ = ((l.v158.wrapping_add(1_i64)), l.v31);
            l.v159 = ((l.v30 as i64) as i32);
            l.v160 = l.v28;
            l.v161 = ((l.v29 as i64) as i8);
            let _ = sub_34ea90(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v27 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 1_i64) { 62 } else { 240 });
        }
        62 => {
            l.v34 = (0_i64.wrapping_add(2_i64));
            l.v35 = ((l.v121 as i64) as u64);
            return Some(if ((l.v121 as i64) <= (0_i64.wrapping_add(2_i64))) { 63 } else { 239 });
        }
        63 => {
            l.v38 = (0_i64.wrapping_add(1_i64));
            return Some(if (((l.v121 as i64) >= (0_i64.wrapping_add(2_i64))) || (((l.v121 as i64) == 0_i64) || (((0_i64.wrapping_add(1_i64)).wrapping_add((l.v121 as i64))) > -65_i64))) { 64 } else { 238 });
        }
        64 => {
            l.v39 = (__readfsbyte(&[4294964696_i64]) as u8);
            return Some(if ((l.v39 as i64) != 0_i64) { 65 } else { 233 });
        }
        65 => {
            l.v118 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v39 as i64) != 1_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = sub_225610(&[0_i64]);
            return Some(67);
        }
        67 => {
            let _ = sub_182f040(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(2632_i64)), 0_i64]);
            let _ = __writefsbyte(&[4294964696_i64, 0_i64]);
            l.v35 = ((l.v121 as i64) as u64);
            l.v38 = l.v118;
            l.v40 = (__readfsqword(&[4294964664_i64]) as u64);
            return Some(if ((l.v40 as i64) < 9223372036854775807_i64) { 68 } else { 232 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = __writefsqword(&[4294964664_i64, ((l.v40 as i64).wrapping_add(1_i64))]);
            l.v111 = (-1_i64 as i8);
            return Some(if ((l.v12 as i64) >= __readfsqword(&[4294964688_i64])) { 70 } else { 72 });
        }
        70 => {
            return Some(120);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v41 = (__readfsqword(&[4294964680_i64]) as u64);
            l.v42 = (((l.v12 as i64).wrapping_shl((7_i64 as u32))) as u64);
            l.v43 = ((l.v41 as i64).wrapping_add((l.v42 as i64)));
            return Some(if (((l.v41 as i64).wrapping_add((l.v42 as i64))) != -1_i64) { 73 } else { 122 });
        }
        73 => {
            let _ = sub_3c5f70(&[0_i64, (0_i64.wrapping_add((l.v42 as i64))), 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -3_i64) { 74 } else { 118 });
        }
        74 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != -2_i64) { 75 } else { 117 });
        }
        75 => {
            l.v45 = (0_i64.wrapping_add(2_i64));
            l.v46 = (0_i64.wrapping_add(1_i64));
            l.v47 = (0_i64.wrapping_add(3_i64));
            l.v48 = (l.v151.wrapping_add(1_i64));
            l.v49 = l.v153;
            return Some(if ((0_i64.wrapping_add(1_i64)) == -1_i64) { 76 } else { 77 });
        }
        76 => {
            l.v52 = (((l.v151.wrapping_add(0_i64)).wrapping_shr((1_i64 as u32))) as u64);
            return Some(84);
        }
        77 => {
            return Some(if ((((l.v151.wrapping_add(0_i64)) & 1_i64) == 0_i64) || ({ let _ = ({ l.v50 = (((l.v151.wrapping_add(0_i64)).wrapping_shr((32_i64 as u32))) as u64); (l.v50 as i64) }); (((l.v151.wrapping_add(1_i64)).wrapping_add(4_i64)) <= ((l.v151.wrapping_add(0_i64)).wrapping_shr((32_i64 as u32)))) })) { 78 } else { 83 });
        }
        78 => {
            l.v120 = 0_i64;
            l.v52 = (0_i64 as u64);
            l.v125 = (0_i64 as u64);
            return Some(if (_InterlockedDecrement64(&[(l.v151.wrapping_add(1_i64))]) != 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(109);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1396700_part2(l: &mut Locals1396700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1397fa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1575190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3c4c20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3c8050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(115);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v51 = ((l.v151.wrapping_add(1_i64)).wrapping_add(3_i64));
            l.v44 = ((l.v51.wrapping_add((8_i64.wrapping_mul((l.v50 as i64))))) as u64);
            l.v52 = (((((l.v51.wrapping_add(((8_i64.wrapping_mul((l.v50 as i64))).wrapping_add(4_i64)))).wrapping_sub((l.v44 as i64))).wrapping_shr((1_i64 as u32))).wrapping_add(1_i64)) as u64);
            return Some(84);
        }
        84 => {
            return Some(if ((l.v52 as i64) > 384307168202282325_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_16c9a0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(86);
        }
        86 => {
            l.v130 = (0_i64.wrapping_add(3_i64));
            l.v143 = (l.v151.wrapping_add(1_i64));
            l.v100 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v123 = l.v153;
            l.v117 = l.v28;
            l.v140 = l.v26;
            return Some(if ((24_i64.wrapping_mul((l.v52 as i64))) != 0_i64) { 87 } else { 91 });
        }
        87 => {
            l.v125 = ((l.v52 as i64) as u64);
            l.v120 = sub_308640(&[(0_i64.wrapping_mul((l.v52 as i64))), 0_i64]);
            return Some(if (l.v120 == 0_i64) { 88 } else { 90 });
        }
        88 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul((l.v52 as i64)))]);
            return Some(89);
        }
        89 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(90);
        }
        90 => {
            return Some(92);
        }
        91 => {
            l.v120 = 0_i64;
            l.v125 = (0_i64 as u64);
            return Some(92);
        }
        92 => {
            return Some(if ((l.v52 as i64) != 0_i64) { 93 } else { 96 });
        }
        93 => {
            l.v101 = (l.v120.wrapping_add(16_i64));
            l.v102 = 0_i64;
            return Some(94);
        }
        94 => {
            l.v103 = (l.v102.wrapping_add(1_i64));
            let _ = sub_3c4c20(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            l.v104 = ((l.v146.wrapping_add(24_i64)) as u64);
            l.v44 = ((l.v146.wrapping_add(16_i64)) as u64);
            let _ = ((l.v101.wrapping_sub(2_i64)), (if (l.v146 != 0_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v101.wrapping_sub(8_i64)), __PAIR128__(&[(l.v104 as i64), (l.v44 as i64)]));
            l.v101 = (l.v101 as i64).wrapping_add(24_i64);
            l.v102 = l.v103;
            return Some(if ((l.v52 as i64) != l.v103) { 94 } else { 95 });
        }
        95 => {
            return Some(97);
        }
        96 => {
            l.v52 = (0_i64 as u64);
            return Some(97);
        }
        97 => {
            return Some(if ((l.v100 as i64) == -1_i64) { 98 } else { 107 });
        }
        98 => {
            l.v45 = l.v130;
            l.v26 = l.v140;
            l.v28 = l.v117;
            l.v49 = l.v123;
            return Some(if (((l.v100 as i64).wrapping_add(1_i64)) == 0_i64) { 99 } else { 104 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v90 = _InterlockedDecrement64(&[l.v49]);
            l.v91 = l.v148;
            return Some(if (l.v90 == 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = sub_3c8050(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(102);
        }
        102 => {
            return Some(161);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v89 = l.v49;
            let _ = free(&[0_i64]);
            l.v49 = l.v89;
            return Some(100);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v26 = l.v140;
            l.v28 = l.v117;
            l.v49 = l.v123;
            l.v45 = ((l.v100 as i64).wrapping_add(1_i64));
            l.v46 = (l.v100 as i64);
            l.v48 = l.v143;
            return Some(if (_InterlockedDecrement64(&[l.v143]) != 0_i64) { 108 } else { 114 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if (l.v46 == 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(100);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(105);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v122 = l.v49;
            l.v88 = l.v45;
            l.v115 = l.v46;
            let _ = sub_1575190(&[0_i64]);
            l.v46 = l.v115;
            l.v45 = l.v88;
            l.v49 = l.v122;
            return Some(109);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(119);
        }
        118 => {
            let _ = sub_1397fa0(&[0_i64]);
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1396700_part3(l: &mut Locals1396700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1397a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bc97e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15c07f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v53 = (0_i64 as i8);
            return Some(167);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v113 = (l.v38 as i32);
            l.v58 = (l.v43.wrapping_add(1_i64));
            l.v59 = (l.v58.wrapping_add(12_i64));
            l.v60 = (0_i64 as i8);
            l.v138 = l.v59;
            l.v119 = l.v43;
            return Some(if (l.v59 != 0_i64) { 123 } else { 127 });
        }
        123 => {
            l.v61 = ((16_i64.wrapping_mul(l.v59)) as u64);
            l.v62 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v62 == 0_i64) { 124 } else { 126 });
        }
        124 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(217);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v63 = (((l.v61 as i64).wrapping_sub(8_i64)) as u64);
            l.v135 = (l.v61 as i64);
            l.v64 = l.v62;
            let _ = memset(&[0_i64, 0_i64, 0_i64]);
            l.v65 = l.v64;
            let _ = ((l.v135.wrapping_add((l.v64.wrapping_sub(8_i64)))), 0_i64);
            l.v43 = l.v119;
            l.v58 = (l.v119.wrapping_add(1_i64));
            l.v35 = ((l.v121 as i64) as u64);
            return Some(128);
        }
        127 => {
            l.v65 = 8_i64;
            return Some(128);
        }
        128 => {
            l.v136 = l.v58;
            l.v66 = _InterlockedIncrement64(&[l.v58]);
            return Some(if (!((((if (l.v66 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v60 as i64)) | (if (l.v66 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 129 } else { 230 });
        }
        129 => {
            l.v67 = (l.v43.wrapping_add(32_i64));
            return Some(if (_InterlockedCompareExchange(&[(l.v43.wrapping_add(8_i64)), 1_i64, 0_i64]) != 0_i64) { 130 } else { 221 });
        }
        130 => {
            l.v105 = l.v65;
            l.v131 = (l.v43.wrapping_add(32_i64));
            let _ = sub_220730(&[(0_i64.wrapping_add(32_i64))]);
            l.v67 = l.v131;
            l.v43 = l.v119;
            l.v65 = l.v105;
            l.v35 = ((l.v121 as i64) as u64);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 131 } else { 220 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v68 = (0_i64 as i8);
            l.v69 = (l.v43.wrapping_add(36_i64));
            return Some(if (l.v69 == 0_i64) { 133 } else { 218 });
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v70 = (l.v43.wrapping_add(7_i64));
            l.v141 = l.v65;
            return Some(if (l.v70 != 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = ((l.v43.wrapping_add(7_i64)), (l.v70.wrapping_sub(1_i64)));
            l.v71 = ((l.v43.wrapping_add(6_i64)).wrapping_add(((8_i64.wrapping_mul(l.v70)).wrapping_sub(8_i64))));
            return Some(139);
        }
        136 => {
            l.v124 = ((l.v68 as i64) as i8);
            l.v128 = l.v67;
            let _ = ({ let _ = 0_i64; ({ let _ = ({ let _ = (0_i64, [(l.v43.wrapping_add(2_i64))]); 0_i64 }); ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) });
            l.v72 = malloc(&[0_i64]);
            return Some(if (l.v72 == 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(138);
        }
        138 => {
            l.v73 = l.v72;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v71 = l.v73;
            l.v35 = ((l.v121 as i64) as u64);
            l.v65 = l.v141;
            l.v43 = l.v119;
            l.v67 = l.v128;
            l.v68 = ((l.v124 as i64) as i8);
            return Some(139);
        }
        139 => {
            return Some(if (((l.v68 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 140 } else { 143 });
        }
        140 => {
            l.v108 = l.v65;
            l.v134 = l.v67;
            l.v127 = l.v71;
            l.v109 = (sub_220540(&[]) != 0_i64);
            l.v71 = l.v127;
            l.v67 = l.v134;
            l.v43 = l.v119;
            l.v65 = l.v108;
            l.v35 = ((l.v121 as i64) as u64);
            return Some(if (!((l.v109 as i64) != 0_i64)) { 141 } else { 142 });
        }
        141 => {
            let _ = ((l.v119.wrapping_add(36_i64)), 1_i64);
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v74 = ((2_i64.wrapping_mul(l.v138)) as u64);
            l.v75 = (l.v43.wrapping_add(16_i64));
            return Some(if (_InterlockedExchange(&[l.v67, 0_i64]) == 2_i64) { 144 } else { 145 });
        }
        144 => {
            l.v133 = (l.v43.wrapping_add(16_i64));
            l.v126 = l.v71;
            let _ = syscall(&[0_i64, l.v67, 129_i64, 1_i64, (l.v35 as i64)]);
            l.v75 = l.v133;
            l.v71 = l.v126;
            l.v43 = l.v119;
            l.v65 = l.v141;
            l.v35 = ((((((l.v35 as i64) >> 32) << 32) | (((l.v121 as i64) as u32) as i64))) as u64);
            return Some(145);
        }
        145 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v75);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v71);
            l.v76 = (sub_15bc97e(&[(({ let _ = (0_i64, [(l.v43.wrapping_add(2_i64))]); 0_i64 }).wrapping_add(16_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            let _ = sub_1397a60(&[0_i64]);
            return Some(if ((l.v76 as i64) == 0_i64) { 146 } else { 152 });
        }
        146 => {
            return Some(if (l.v138 != 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = free(&[0_i64]);
            return Some(148);
        }
        148 => {
            return Some(if (_InterlockedDecrement64(&[l.v136]) == 0_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = sub_15c07f9(&[0_i64]);
            return Some(150);
        }
        150 => {
            return Some(120);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v79 = l.v136;
            l.v52 = ((l.v136.wrapping_add(12_i64)) as u64);
            return Some(if ((l.v52 as i64) > 384307168202282325_i64) { 153 } else { 154 });
        }
        153 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(154);
        }
        154 => {
            return Some(if ((l.v52 as i64) == 0_i64) { 155 } else { 208 });
        }
        155 => {
            l.v120 = 0_i64;
            l.v125 = (0_i64 as u64);
            l.v86 = l.v141;
            return Some(156);
        }
        156 => {
            l.v91 = l.v148;
            return Some(if (l.v138 != 0_i64) { 157 } else { 158 });
        }
        157 => {
            let _ = free(&[0_i64]);
            l.v79 = l.v136;
            return Some(158);
        }
        158 => {
            return Some(if (_InterlockedDecrement64(&[l.v79]) == 0_i64) { 159 } else { 160 });
        }
        159 => {
            let _ = sub_15c07f9(&[0_i64]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1396700_part4(l: &mut Locals1396700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1397bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            let _ = sub_13d99b0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v91.wrapping_add(448_i64))]); 0_i64 }), (0_i64.wrapping_mul((l.v52 as i64))), 0_i64]);
            l.v92 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 162 } else { 203 });
        }
        162 => {
            l.v116 = l.v28;
            return Some(if ((l.v52 as i64) == 0_i64) { 163 } else { 183 });
        }
        163 => {
            return Some(164);
        }
        164 => {
            let _ = ((l.v146.wrapping_add(7_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v146.wrapping_add(23_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (l.v154, l.v146);
            let _ = (((l.v154.wrapping_add(1_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(2_i64)));
            l.v53 = (7_i64 as i8);
            return Some(if ((l.v125 as i64) != 0_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = free(&[0_i64]);
            return Some(166);
        }
        166 => {
            l.v28 = l.v116;
            return Some(167);
        }
        167 => {
            let _ = __writefsqword(&[4294964664_i64, (__readfsqword(&[4294964664_i64]).wrapping_sub(1_i64))]);
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v26 != -1_i64) { 168 } else { 171 });
        }
        168 => {
            l.v25 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 169 } else { 170 });
        }
        169 => {
            let _ = free(&[0_i64]);
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = sub_13ce210(&[0_i64, 0_i64]);
            l.v25 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(173);
        }
        173 => {
            let _ = sub_13cdfd0(&[0_i64]);
            l.v26 = l.v147;
            l.v57 = ((l.v111 as i64) as i8);
            return Some(if ((l.v147 == -1_i64) || ({ let _ = ({ l.v25 = ((if ((l.v147.wrapping_add(8_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v25 as i64) }); ({ let _ = (((l.v147.wrapping_add(8_i64)).wrapping_neg()).wrapping_neg()); (!((l.v25 as i64) != 0_i64)) }) })) { 174 } else { 180 });
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if ((l.v57 as i64) != -1_i64) { 176 } else { 178 });
        }
        176 => {
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v145.wrapping_add(3_i64)));
            let _ = ((l.a1.wrapping_add(1_i64)), l.v145);
            let _ = ((l.a1.wrapping_add(48_i64)), ((l.v154.wrapping_add(4_i64)).wrapping_add(7_i64)));
            let _ = ((l.a1.wrapping_add(64_i64)), ((l.v154.wrapping_add(6_i64)).wrapping_add(7_i64)));
            l.v80 = (l.v154 as i128);
            let _ = ((l.a1.wrapping_add(25_i64)), (l.v154.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(40_i64)), ((l.v154.wrapping_add(3_i64)).wrapping_add(7_i64)));
            let _ = ((l.a1.wrapping_add(9_i64)), (l.v80 as i64));
            let _ = (l.a1, (l.v57 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v53 as i64));
            l._ret = l.a1;
            return None;
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(265);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            let _ = free(&[0_i64]);
            return Some(175);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v149 = (0_i64.wrapping_add(1_i64));
            l.v137 = (24_i64.wrapping_mul((l.v52 as i64)));
            l.v93 = (0_i64.wrapping_add(1_i64));
            l.v94 = 2_i64;
            l.v95 = ((0_i64.wrapping_add(6_i64)) as u32);
            l.v96 = 0_i64;
            l.v142 = (0_i64.wrapping_add(1_i64));
            l.v129 = ((0_i64.wrapping_add(6_i64)) as i32);
            return Some(184);
        }
        184 => {
            return Some(if true { 185 } else { 197 });
        }
        185 => {
            l.v97 = -1_i64;
            l.v98 = -1_i64;
            return Some(if (((l.v120.wrapping_add(l.v96)) & 1_i64) != 0_i64) { 186 } else { 187 });
        }
        186 => {
            l.v97 = (l.v120.wrapping_add((l.v96.wrapping_add(8_i64))));
            l.v98 = (l.v120.wrapping_add((l.v96.wrapping_add(16_i64))));
            return Some(187);
        }
        187 => {
            l.v148 = l.v98;
            l.v139 = l.v96;
            let _ = sub_1397bb0(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_sub(1_i64)), 0_i64]);
            return Some(if ((l.v146.wrapping_add(0_i64)) != 255_i64) { 188 } else { 190 });
        }
        188 => {
            return Some(197);
        }
        189 => {
            return Some(190);
        }
        190 => {
            let _ = sub_1397bb0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v92 = ((l.v146.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v146.wrapping_add(0_i64)) != 255_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(198);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v94 = (l.v94 as i64).wrapping_add(2_i64);
            l.v96 = (l.v139.wrapping_add(24_i64));
            l.v93 = l.v142;
            l.v95 = ((l.v129 as i64) as u32);
            return Some(if (l.v137 == (l.v139.wrapping_add(24_i64))) { 194 } else { 196 });
        }
        194 => {
            return Some(164);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(184);
        }
        197 => {
            l.v92 = ((l.v146.wrapping_add(0_i64)) as i8);
            return Some(198);
        }
        198 => {
            let _ = ((l.v145.wrapping_add(3_i64)), (l.v146.wrapping_add(4_i64)));
            let _ = (l.v145, (l.v146.wrapping_add(1_i64)));
            l.v53 = ((l.v146.wrapping_add(8_i64)) as i8);
            let _ = qmemcpy(&[l.v154, (l.v146.wrapping_add(9_i64)), 63_i64]);
            l.v99 = l.v149;
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v99 != -1_i64) { 199 } else { 202 });
        }
        199 => {
            l.v25 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1396700_part5(l: &mut Locals1396700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = free(&[0_i64]);
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v28 = l.v116;
            return Some(204);
        }
        203 => {
            let _ = (((l.v154.wrapping_add(6_i64)).wrapping_add(7_i64)), l.v153);
            let _ = (((l.v154.wrapping_add(4_i64)).wrapping_add(7_i64)), (l.v152 as i64));
            let _ = (((l.v154.wrapping_add(2_i64)).wrapping_add(7_i64)), l.v151);
            let _ = (l.v145, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v145.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v53 = ((0_i64.wrapping_add(8_i64)) as i8);
            let _ = (l.v154, ((0_i64.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = (((l.v154.wrapping_add(1_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(3_i64)));
            return Some(204);
        }
        204 => {
            return Some(if ((l.v125 as i64) != 0_i64) { 205 } else { 206 });
        }
        205 => {
            let _ = free(&[0_i64]);
            return Some(206);
        }
        206 => {
            l.v111 = ((l.v92 as i64) as i8);
            return Some(167);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v114 = l.v28;
            l.v28 = (24_i64.wrapping_mul((l.v52 as i64)));
            l.v81 = sub_308640(&[(0_i64.wrapping_mul((l.v52 as i64))), 0_i64]);
            return Some(if (l.v81 != 0_i64) { 209 } else { 216 });
        }
        209 => {
            l.v120 = l.v81;
            l.v84 = (l.v81.wrapping_add(16_i64));
            l.v85 = (0_i64 as u64);
            l.v28 = l.v114;
            l.v86 = l.v141;
            return Some(210);
        }
        210 => {
            return Some(if (((l.v85 as i64) < (l.v74 as i64)) && ((({ l.v83 = ((l.v141.wrapping_add((l.v85 as i64))) as u64); (l.v83 as i64) }) != 0_i64) && (({ let _ = ({ l.v82 = (((l.v85 as i64).wrapping_add(1_i64)) as u64); (l.v82 as i64) }); (((l.v85 as i64).wrapping_add(1_i64)) < (l.v74 as i64)) }) && (({ l.v82 = ((l.v141.wrapping_add(((l.v85 as i64).wrapping_add(1_i64)))) as u64); (l.v82 as i64) }) != 0_i64)))) { 211 } else { 212 });
        }
        211 => {
            l.v83 = (l.v83 as i64).wrapping_sub(1_i64) as u64;
            l.v82 = (l.v82 as i64).wrapping_sub(1_i64) as u64;
            l.v87 = 1_i64;
            return Some(213);
        }
        212 => {
            l.v87 = 0_i64;
            return Some(213);
        }
        213 => {
            let _ = ((l.v84.wrapping_sub(2_i64)), l.v87);
            let _ = ((l.v84.wrapping_sub(1_i64)), (l.v83 as i64));
            let _ = (l.v84, (l.v82 as i64));
            l.v84 = (l.v84 as i64).wrapping_add(3_i64);
            l.v85 = ((l.v85 as i64).wrapping_add(2_i64) as u64);
            return Some(if ((2_i64.wrapping_mul((l.v52 as i64))) != (l.v85 as i64)) { 210 } else { 214 });
        }
        214 => {
            l.v125 = ((l.v52 as i64) as u64);
            l.v79 = l.v136;
            return Some(156);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v110 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v67);
            let _ = ((0_i64.wrapping_add(8_i64)), (l.v68 as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(220);
        }
        220 => {
            return Some(225);
        }
        221 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(132);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v106 = l.v65;
            l.v132 = l.v67;
            l.v107 = (sub_220540(&[]) != 0_i64);
            l.v67 = l.v132;
            l.v43 = l.v119;
            l.v65 = l.v106;
            l.v35 = ((l.v121 as i64) as u64);
            l.v68 = ((if (l.v107 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            l.v69 = (l.v119.wrapping_add(36_i64));
            return Some(if (l.v69 == 0_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(134);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(219);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            let _ = BUG(&[]);
            return Some(232);
        }
        232 => {
            return Some(237);
        }
        233 => {
            l.v40 = (__readfsqword(&[4294964664_i64]) as u64);
            return Some(if ((l.v40 as i64) < 9223372036854775807_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(69);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            let _ = sub_172700(&[0_i64]);
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x1396700 | source=crates/kr-uijs/src/re.rs:207 | blocks=240..270
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1396700_part6(l: &mut Locals1396700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdeb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ce2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d1770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e46ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v26 != -1_i64) { 241 } else { 244 });
        }
        241 => {
            l.v25 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 242 } else { 243 });
        }
        242 => {
            let _ = free(&[0_i64]);
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if ((l.v112 as i64) != 0_i64) { 245 } else { 256 });
        }
        245 => {
            return Some(if (((l.v28.wrapping_add(16_i64)).wrapping_add(635_i64)) != 0_i64) { 246 } else { 247 });
        }
        246 => {
            let _ = sub_1724b0(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            return Some(247);
        }
        247 => {
            l.v36 = l.v28;
            l.v37 = (l.v28.wrapping_add(32_i64));
            return Some(if (l.v37 == 0_i64) { 248 } else { 249 });
        }
        248 => {
            l.v37 = (l.v36.wrapping_add(24_i64));
            return Some(249);
        }
        249 => {
            return Some(if (sub_1e46ef0(&[0_i64, 0_i64]) != 0_i64) { 250 } else { 254 });
        }
        250 => {
            let _ = sub_13ce2c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v28 = l.v36;
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(257);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(255);
        }
        254 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 7_i64);
            l.v28 = l.v36;
            return Some(255);
        }
        255 => {
            let _ = sub_13cdeb0(&[0_i64]);
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v25 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 258 } else { 259 });
        }
        258 => {
            let _ = sub_13ccd50(&[0_i64]);
            return Some(259);
        }
        259 => {
            let _ = sub_13cdfd0(&[0_i64]);
            return Some(if (l.v26 != -1_i64) { 260 } else { 264 });
        }
        260 => {
            l.v25 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 261 } else { 263 });
        }
        261 => {
            l.v53 = (0_i64 as i8);
            l.v57 = (-1_i64 as i8);
            return Some(181);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v53 = (0_i64 as i8);
            return Some(265);
        }
        265 => {
            let _ = qmemcpy(&[(l.v146.wrapping_add(1_i64)), l.v154, 39_i64]);
            let _ = ((l.v146.wrapping_add(0_i64)), (l.v53 as i64));
            let _ = sub_13d1770(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_e78350(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 266 } else { 267 });
        }
        266 => {
            let _ = ((l.a1.wrapping_add(4_i64)), 1_i64);
            let _ = (l.a1, -1_i64);
            return Some(268);
        }
        267 => {
            let _ = ((l.a1.wrapping_add(64_i64)), l.v153);
            l.v54 = (0_i64 as i128);
            l.v55 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v56 = (l.v151 as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v152 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v56 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v55 as i64));
            let _ = (l.a1, (l.v54 as i64));
            return Some(268);
        }
        268 => {
            l._ret = l.a1;
            return None;
        }
        269 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1396700 | size=4861B | source=crates/kr-uijs/src/re.rs:207
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1396700(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i32) -> i64 {
    let mut l = Locals1396700 {
        a1,
        a2,
        a3,
        a4,
        v10: 0_i128,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_i64,
        v107: false,
        v108: 0_i64,
        v109: false,
        v11: 0_i8,
        v110: 0.0_f64,
        v111: 0_i8,
        v112: 0_u8,
        v113: 0_i32,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i8,
        v125: 0_u64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i32,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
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
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v151: 0_i64,
        v152: 0_i128,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_u128,
        v156: 0_i64,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i32,
        v16: 0_i128,
        v160: 0_i64,
        v161: 0_i8,
        v162: 0_i128,
        v17: 0_i128,
        v18: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i128,
        v23: 0_i128,
        v24: 0_i128,
        v25: false,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i8,
        v30: 0_i32,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u8,
        v4: 0_i32,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i8,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i8,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i8,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i8,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i8,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i128,
        v80: 0_i128,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i8,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_u32,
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
            0 => sub_1396700_part0(&mut l, _pc),
            1 => sub_1396700_part1(&mut l, _pc),
            2 => sub_1396700_part2(&mut l, _pc),
            3 => sub_1396700_part3(&mut l, _pc),
            4 => sub_1396700_part4(&mut l, _pc),
            5 => sub_1396700_part5(&mut l, _pc),
            6 => sub_1396700_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x1398d40 | size=5B | source=crates/kr-uijs/src/re.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1398d40() -> i64 {
    #[allow(non_snake_case)] let sub_1398d50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_1398d50(&[]);
    0_i64
}
