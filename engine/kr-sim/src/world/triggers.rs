// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/triggers.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=798 | chunks=20
#[allow(dead_code)]
struct LocalsFB7700 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: i128,
    i: i64,
    ptr: i64,
    result: i64,
    s1: i64,
    si128: i128,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: u64,
    v106: u64,
    v107: i32,
    v108: i8,
    v109: bool,
    v11: i64,
    v110: i64,
    v111: f64,
    v112: bool,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: u64,
    v119: u64,
    v12: i64,
    v120: i32,
    v121: i8,
    v122: i64,
    v123: i64,
    v124: u64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: u64,
    v131: u64,
    v132: i32,
    v133: i8,
    v134: i64,
    v135: i64,
    v136: i8,
    v137: i64,
    v138: i8,
    v139: i8,
    v14: u64,
    v140: i64,
    v141: i64,
    v142: u64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: u64,
    v15: i64,
    v150: i32,
    v151: i8,
    v152: i64,
    v153: bool,
    v154: u64,
    v155: u64,
    v156: i64,
    v157: f64,
    v158: i32,
    v159: i64,
    v16: f64,
    v160: u64,
    v161: i64,
    v162: u64,
    v163: u64,
    v164: u64,
    v165: u64,
    v166: i64,
    v167: u64,
    v168: i64,
    v169: u64,
    v17: i64,
    v170: u64,
    v171: u64,
    v172: u64,
    v173: u64,
    v174: i64,
    v175: u64,
    v176: i64,
    v177: u64,
    v178: i32,
    v179: u64,
    v18: i64,
    v180: u64,
    v181: u64,
    v182: i32,
    v183: u64,
    v184: u64,
    v185: i64,
    v186: u64,
    v187: u64,
    v188: i32,
    v189: i128,
    v19: i128,
    v190: i128,
    v191: i8,
    v192: i8,
    v193: u64,
    v194: i64,
    v195: i64,
    v196: u64,
    v197: u64,
    v198: i128,
    v199: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: u64,
    v207: u64,
    v208: i32,
    v209: i8,
    v21: i64,
    v210: i64,
    v211: f64,
    v212: bool,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: u64,
    v219: u64,
    v22: i64,
    v220: i32,
    v221: i8,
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
    v231: u64,
    v232: i32,
    v233: i8,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: f64,
    v238: i128,
    v239: i64,
    v24: u64,
    v240: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: u64,
    v246: u64,
    v247: i32,
    v248: i8,
    v249: i64,
    v25: u64,
    v250: i32,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: u64,
    v256: u64,
    v257: i32,
    v258: i8,
    v259: i64,
    v26: i32,
    v260: f64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: u64,
    v268: u64,
    v269: i32,
    v27: i8,
    v270: i8,
    v271: i64,
    v272: f64,
    v273: bool,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: f64,
    v280: u64,
    v281: u64,
    v282: i32,
    v283: i8,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: f64,
    v290: i64,
    v291: u64,
    v292: u64,
    v293: i32,
    v294: i8,
    v295: i64,
    v296: i128,
    v297: bool,
    v298: i64,
    v299: i64,
    v30: i128,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: u64,
    v304: u64,
    v305: i32,
    v306: i8,
    v307: i64,
    v308: i64,
    v31: f64,
    v311: i64,
    v312: i64,
    v313: i128,
    v314: i64,
    v315: i128,
    v316: f64,
    v317: i64,
    v318: f64,
    v319: i64,
    v32: bool,
    v320: u64,
    v321: u64,
    v322: f64,
    v323: i64,
    v324: u64,
    v325: u64,
    v326: i128,
    v327: f64,
    v328: f64,
    v329: u64,
    v33: u64,
    v330: f64,
    v331: i64,
    v332: u64,
    v333: f64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: u64,
    v345: u64,
    v346: i64,
    v347: u64,
    v348: i64,
    v35: i64,
    v350: i64,
    v351: u64,
    v352: u64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: f64,
    v357: i64,
    v358: i128,
    v36: u64,
    v37: f64,
    v38: i64,
    v39: i64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: i64,
    v47: i32,
    v48: i8,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: i64,
    v57: f64,
    v58: i64,
    v59: u64,
    v60: f64,
    v61: i64,
    v62: f64,
    v63: i64,
    v64: u8,
    v65: i64,
    v66: u64,
    v67: i64,
    v68: i128,
    v69: u64,
    v70: i128,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i64,
    v76: f64,
    v77: i128,
    v78: u64,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: f64,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
    v88: bool,
    v89: i64,
    v9: u64,
    v90: u64,
    v91: i64,
    v92: i128,
    v93: f64,
    v94: f64,
    v95: i64,
    v96: bool,
    v97: i64,
    v98: u64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part0(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            return Some(if ((l.a3 as i64) >= 42700796466920259_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, (l.a3 as i64)]);
            return Some(3);
        }
        3 => {
            l.v10 = ((l.a3 as i64) as u64);
            l.v11 = l.a2;
            l.v12 = (216_i64.wrapping_mul((l.a3 as i64)));
            l.v355 = l.a1;
            return Some(if ((216_i64.wrapping_mul((l.a3 as i64))) != 0_i64) { 4 } else { 8 });
        }
        4 => {
            l.v13 = malloc(&[(216_i64.wrapping_mul((l.a3 as i64)))]);
            return Some(if (l.v13 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            let _ = sub_16c973(&[8_i64, l.v12]);
            return Some(6);
        }
        6 => {
            let _ = sub_172658(&[(l.v55 as i64), 3_i64, 0_i64]);
            return Some(7);
        }
        7 => {
            l.v14 = ((l.v10 as i64) as u64);
            return Some(9);
        }
        8 => {
            l.v13 = 0_i64;
            l.v14 = (0_i64 as u64);
            return Some(9);
        }
        9 => {
            l.v345 = ((l.v14 as i64) as u64);
            l.v346 = l.v13;
            l.v347 = (0_i64 as u64);
            return Some(if ((l.v10 as i64) != 0_i64) { 10 } else { 795 });
        }
        10 => {
            l.v15 = (l.v11.wrapping_add((32_i64.wrapping_mul((l.v10 as i64)))));
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            l.v354 = l.v15;
            return Some(11);
        }
        11 => {
            return Some(if true { 12 } else { 794 });
        }
        12 => {
            l.v17 = l.v11;
            l.v11 = (l.v11 as i64).wrapping_add(32_i64);
            return Some(match l.v17 {
                0_i64 => 14, /* unrecovered variant at 0xfb7700 */
                1_i64 => 16, /* unrecovered variant at 0xfb7700 */
                2_i64 => 21, /* unrecovered variant at 0xfb7700 */
                3_i64 => 43, /* unrecovered variant at 0xfb7700 */
                _ => 48, /* unrecovered default arm at 0xfb7700 */
            });
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(38);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if ((l.v17.wrapping_add(1_i64)) != 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(29);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(38);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v18 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v18 != 0_i64) { 22 } else { 33 });
        }
        22 => {
            return Some(if (l.v18 == 1_i64) { 23 } else { 27 });
        }
        23 => {
            return Some(if ((l.v17.wrapping_add(16_i64)) != ((0.0_f64).to_bits() as i64)) { 24 } else { 26 });
        }
        24 => {
            return Some(29);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(32);
        }
        27 => {
            return Some(if ((l.v17.wrapping_add(16_i64)) != ((0.0_f64).to_bits() as i64)) { 28 } else { 31 });
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v328 = (((0.0_f64).to_bits() as i64) as f64);
            l.v320 = (0_i64 as u64);
            l.v330 = (((0.0_f64).to_bits() as i64) as f64);
            l.v324 = (0_i64 as u64);
            l.v333 = (((0.0_f64).to_bits() as i64) as f64);
            l.v28 = (l.v311 as f64);
            return Some(130);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(37);
        }
        33 => {
            l.v19 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v17.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            return Some(if (((_mm_unpackhi_pd(&[(l.v19 as i64), (l.v19 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v19 as i64).wrapping_add(0_i64)))) != ((0.0_f64).to_bits() as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(29);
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
            return Some(if (l.v11 == l.v15) { 39 } else { 41 });
        }
        39 => {
            return Some(796);
        }
        _ => None,
    }
}

// split-helper 2/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part1(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(11);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if ((l.v17.wrapping_add(24_i64)) == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(38);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(29);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (l.v17 != 5_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(29);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v20 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v20 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            l.v312 = (((((l.v312 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v333 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(80);
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = ((l.v313 as i64), (l.v17.wrapping_add(16_i64)));
            return Some(55);
        }
        55 => {
            l.v21 = (l.v20.wrapping_add(180_i64));
            l.s1 = l.v20;
            l.v312 = (l.v20.wrapping_add(313_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v312))));
            l.v22 = -1_i64;
            return Some(57);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(if (l.v15 == 0_i64) { 59 } else { 65 });
        }
        59 => {
            l.v22 = l.v312;
            return Some(60);
        }
        60 => {
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v313 as i64) != 0_i64) { 61 } else { 63 });
        }
        61 => {
            let _ = ((l.v313 as i64), ((l.v313 as i64).wrapping_sub(1_i64)));
            l.v20 = (l.s1.wrapping_add((l.v22.wrapping_add(79_i64))));
            return Some(55);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(78);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v23 = (l.v21.wrapping_add(12_i64));
            l.v24 = ((l.v21.wrapping_add(2_i64)) as u64);
            l.v25 = (((l.v24 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v24 as i64) >= 2_i64) { 66 } else { 67 });
        }
        66 => {
            l.v24 = (2_i64 as u64);
            return Some(67);
        }
        67 => {
            l.v12 = ((l.v25 as i64).wrapping_neg());
            l.v26 = (memcmp(&[0_i64, (l.v21.wrapping_add(1_i64)), (l.v24 as i64)]) as i32);
            return Some(if ((l.v26 as i64) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v12 = (l.v26 as i64);
            return Some(69);
        }
        69 => {
            l.v27 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v22 = (l.v22 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v21 = l.v23;
            return Some(if ((l.v27 as i64) == 1_i64) { 58 } else { 70 });
        }
        70 => {
            return Some(if ((l.v27 as i64) != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(60);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v95 = (32_i64.wrapping_mul(l.v22));
            return Some(if ((l.s1.wrapping_add(l.v95)) != 0_i64) { 74 } else { 75 });
        }
        74 => {
            l.v333 = (sub_a33660(&[(l.s1.wrapping_add(l.v95))]) as f64);
            l.v96 = ((if ((l.v333 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(76);
        }
        75 => {
            l.v96 = (0_i64 != 0_i64);
            return Some(76);
        }
        76 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if (!((l.v96 as i64) != 0_i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v333 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(79);
        }
        79 => {
            l.v312 = (((((l.v312 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part2(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v99 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v99 == 0_i64) { 81 } else { 84 });
        }
        81 => {
            l.v330 = (((0.0_f64).to_bits() as i64) as f64);
            l.v28 = (l.v311 as f64);
            return Some(82);
        }
        82 => {
            l.v320 = (0_i64 as u64);
            return Some(126);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v100 = (l.v17.wrapping_add(16_i64));
            l.s1 = (l.v17.wrapping_add(8_i64));
            l.v101 = l.v99;
            return Some(85);
        }
        85 => {
            return Some(if (2_i64 != 0_i64) { 86 } else { 96 });
        }
        86 => {
            l.v102 = (l.v101.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.v101);
            l.v314 = (l.v101.wrapping_add(626_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v103 = -1_i64;
            return Some(87);
        }
        87 => {
            return Some(if (l.v15 == 0_i64) { 88 } else { 94 });
        }
        88 => {
            l.v103 = l.v314;
            return Some(89);
        }
        89 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v109 as i64) != 0_i64)) { 90 } else { 92 });
        }
        90 => {
            l.v101 = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v103)).wrapping_add(632_i64))));
            return Some(85);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(110);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(96);
        }
        95 => {
            return Some(85);
        }
        96 => {
            l.v104 = (l.v102.wrapping_add(24_i64));
            l.v105 = ((l.v102.wrapping_add(16_i64)) as u64);
            l.v106 = (((l.v105 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v105 as i64) >= 3_i64) { 97 } else { 98 });
        }
        97 => {
            l.v105 = (3_i64 as u64);
            return Some(98);
        }
        98 => {
            l.v12 = ((l.v106 as i64).wrapping_neg());
            l.v107 = (memcmp(&[0_i64, (l.v102.wrapping_add(8_i64)), (l.v105 as i64)]) as i32);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v107 as i64) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            l.v12 = (l.v107 as i64);
            return Some(100);
        }
        100 => {
            l.v108 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v103 = (l.v103 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v102 = l.v104;
            return Some(if ((l.v108 as i64) == 1_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(87);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if ((l.v108 as i64) != 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(89);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v110 = (32_i64.wrapping_mul(l.v103));
            return Some(if (((l.v313 as i64).wrapping_add(l.v110)) != 0_i64) { 107 } else { 109 });
        }
        107 => {
            l.v111 = (sub_a33660(&[(l.v110.wrapping_add((l.v313 as i64)))]) as f64);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            l.v330 = ((l.v111 as i64) as f64);
            l.v112 = ((if ((l.v111 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(111);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v112 = (0_i64 != 0_i64);
            return Some(111);
        }
        111 => {
            l.v28 = (l.v311 as f64);
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if (!((l.v112 as i64) != 0_i64)) { 112 } else { 113 });
        }
        112 => {
            l.v330 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(113);
        }
        113 => {
            return Some(if (l.s1 == 0_i64) { 114 } else { 116 });
        }
        114 => {
            return Some(82);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v113 = (l.v17.wrapping_add(16_i64));
            l.v114 = l.s1;
            return Some(117);
        }
        117 => {
            l.v115 = (l.v114.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.v114);
            l.v314 = (l.v114.wrapping_add(313_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v116 = -1_i64;
            return Some(118);
        }
        118 => {
            return Some(if (l.v15 == 0_i64) { 119 } else { 134 });
        }
        119 => {
            l.v116 = l.v314;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part3(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            l.v122 = l.s1;
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 121 } else { 132 });
        }
        121 => {
            l.v320 = (0_i64 as u64);
            return Some(if (l.s1 != 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(148);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            l.v28 = (l.v311 as f64);
            return Some(126);
        }
        126 => {
            l.v328 = (((0.0_f64).to_bits() as i64) as f64);
            l.v324 = (0_i64 as u64);
            return Some(if (l.v312 != 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(205);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v324 = (0_i64 as u64);
            return Some(130);
        }
        130 => {
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            l.v318 = (((0.0_f64).to_bits() as i64) as f64);
            l.v322 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(331);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v114 = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v116)).wrapping_add(632_i64))));
            return Some(117);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v117 = (l.v115.wrapping_add(24_i64));
            l.v118 = ((l.v115.wrapping_add(2_i64)) as u64);
            l.v119 = (((l.v118 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v118 as i64) >= 3_i64) { 135 } else { 136 });
        }
        135 => {
            l.v118 = (3_i64 as u64);
            return Some(136);
        }
        136 => {
            l.v12 = ((l.v119 as i64).wrapping_neg());
            l.v120 = (memcmp(&[0_i64, (l.v115.wrapping_add(1_i64)), (l.v118 as i64)]) as i32);
            return Some(if ((l.v120 as i64) != 0_i64) { 137 } else { 138 });
        }
        137 => {
            l.v12 = (l.v120 as i64);
            return Some(138);
        }
        138 => {
            l.v121 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v116 = (l.v116 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v115 = l.v117;
            return Some(if ((l.v121 as i64) == 1_i64) { 118 } else { 139 });
        }
        139 => {
            return Some(if ((l.v121 as i64) != 0_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(120);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v123 = (32_i64.wrapping_mul(l.v116));
            l.v124 = (0_i64 as u64);
            return Some(if (((l.v313 as i64).wrapping_add(l.v123)) != 0_i64) { 143 } else { 144 });
        }
        143 => {
            l.v124 = (((l.v313 as i64).wrapping_add(l.v123)) as u64);
            return Some(144);
        }
        144 => {
            l.v320 = ((l.v124 as i64) as u64);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            l.v122 = l.s1;
            return Some(if (l.s1 == 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(125);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v125 = (l.v17.wrapping_add(16_i64));
            l.v126 = l.v122;
            return Some(149);
        }
        149 => {
            return Some(if (2_i64 != 0_i64) { 150 } else { 173 });
        }
        150 => {
            l.v127 = (l.v126.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.v126);
            l.v314 = (l.v126.wrapping_add(313_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v128 = -1_i64;
            return Some(151);
        }
        151 => {
            return Some(if (l.v15 == 0_i64) { 152 } else { 154 });
        }
        152 => {
            l.v128 = l.v314;
            return Some(168);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v129 = (l.v127.wrapping_add(24_i64));
            l.v130 = ((l.v127.wrapping_add(2_i64)) as u64);
            l.v131 = (((l.v130 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v130 as i64) >= 3_i64) { 155 } else { 156 });
        }
        155 => {
            l.v130 = (3_i64 as u64);
            return Some(156);
        }
        156 => {
            l.v12 = ((l.v131 as i64).wrapping_neg());
            l.v132 = (memcmp(&[0_i64, (l.v127.wrapping_add(1_i64)), (l.v130 as i64)]) as i32);
            return Some(if ((l.v132 as i64) != 0_i64) { 157 } else { 158 });
        }
        157 => {
            l.v12 = (l.v132 as i64);
            return Some(158);
        }
        158 => {
            l.v133 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v128 = (l.v128 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v127 = l.v129;
            return Some(if ((l.v133 as i64) == 1_i64) { 151 } else { 159 });
        }
        159 => {
            return Some(if ((l.v133 as i64) == 0_i64) { 160 } else { 167 });
        }
        _ => None,
    }
}

// split-helper 5/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part4(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v141 = (32_i64.wrapping_mul(l.v128));
            l.v142 = (0_i64 as u64);
            return Some(if (((l.v313 as i64).wrapping_add(l.v141)) != 0_i64) { 161 } else { 162 });
        }
        161 => {
            l.v142 = (((l.v313 as i64).wrapping_add(l.v141)) as u64);
            return Some(162);
        }
        162 => {
            l.v324 = ((l.v142 as i64) as u64);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            l.v134 = l.s1;
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if (l.s1 != 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(177);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(196);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            l.v134 = l.s1;
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v109 as i64) != 0_i64)) { 169 } else { 171 });
        }
        169 => {
            l.v126 = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v128)).wrapping_add(632_i64))));
            return Some(149);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(173);
        }
        172 => {
            return Some(149);
        }
        173 => {
            l.v324 = (0_i64 as u64);
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if (l.s1 == 0_i64) { 174 } else { 176 });
        }
        174 => {
            return Some(196);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v12 = (l.v17.wrapping_add(16_i64));
            return Some(178);
        }
        178 => {
            l.v143 = l.v134;
            l.v144 = (l.v134.wrapping_add(180_i64));
            l.s1 = l.v143;
            let _ = ((l.v313 as i64), (l.v143.wrapping_add(313_i64)));
            l.v145 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v313 as i64)))));
            l.v146 = -1_i64;
            return Some(179);
        }
        179 => {
            return Some(if (l.v145 == 0_i64) { 180 } else { 186 });
        }
        180 => {
            l.v146 = (l.v313 as i64);
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(181);
        }
        181 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(196);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v134 = (l.s1.wrapping_add((l.v146.wrapping_add(79_i64))));
            return Some(178);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v147 = (l.v144.wrapping_add(24_i64));
            l.v148 = ((l.v144.wrapping_add(2_i64)) as u64);
            l.v149 = (((l.v148 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v148 as i64) >= 3_i64) { 187 } else { 188 });
        }
        187 => {
            l.v148 = (3_i64 as u64);
            return Some(188);
        }
        188 => {
            l.v15 = ((l.v149 as i64).wrapping_neg());
            l.v150 = (memcmp(&[0_i64, (l.v144.wrapping_add(1_i64)), (l.v148 as i64)]) as i32);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v150 as i64) != 0_i64) { 189 } else { 190 });
        }
        189 => {
            l.v15 = (l.v150 as i64);
            return Some(190);
        }
        190 => {
            l.v151 = (((if (l.v15 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v15 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v146 = (l.v146 as i64).wrapping_add(1_i64) as i64;
            l.v145 = (l.v145 as i64).wrapping_sub(24_i64);
            l.v144 = l.v147;
            return Some(if ((l.v151 as i64) == 1_i64) { 179 } else { 191 });
        }
        191 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if ((l.v151 as i64) != 0_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(181);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v152 = (32_i64.wrapping_mul(l.v146));
            return Some(if ((l.s1.wrapping_add(l.v152)) == 0_i64) { 195 } else { 198 });
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v328 = (((0.0_f64).to_bits() as i64) as f64);
            l.v153 = ((if (l.v312 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(201);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v328 = (sub_a33660(&[(l.s1.wrapping_add(l.v152))]) as f64);
            return Some(if ((l.v328 as i64) == ((0.0_f64).to_bits() as i64)) { 199 } else { 200 });
        }
        199 => {
            l.v328 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part5(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v153 = ((if (l.v312 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(201);
        }
        201 => {
            l.v28 = (l.v311 as f64);
            return Some(if ((l.v153 as i64) != 0_i64) { 202 } else { 204 });
        }
        202 => {
            return Some(130);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v200 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v200 == 0_i64) { 206 } else { 208 });
        }
        206 => {
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            l.v318 = (((0.0_f64).to_bits() as i64) as f64);
            l.v322 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(338);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v201 = (l.v17.wrapping_add(16_i64));
            l.s1 = (l.v17.wrapping_add(8_i64));
            l.v202 = l.v200;
            return Some(209);
        }
        209 => {
            return Some(if (2_i64 != 0_i64) { 210 } else { 220 });
        }
        210 => {
            l.v203 = (l.v202.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.v202);
            l.v314 = (l.v202.wrapping_add(626_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v204 = -1_i64;
            return Some(211);
        }
        211 => {
            return Some(if (l.v15 == 0_i64) { 212 } else { 218 });
        }
        212 => {
            l.v204 = l.v314;
            return Some(213);
        }
        213 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v109 as i64) != 0_i64)) { 214 } else { 216 });
        }
        214 => {
            l.v202 = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v204)).wrapping_add(632_i64))));
            return Some(209);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(234);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(220);
        }
        219 => {
            return Some(209);
        }
        220 => {
            l.v205 = (l.v203.wrapping_add(24_i64));
            l.v206 = ((l.v203.wrapping_add(16_i64)) as u64);
            l.v207 = (((l.v206 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v206 as i64) >= 2_i64) { 221 } else { 222 });
        }
        221 => {
            l.v206 = (2_i64 as u64);
            return Some(222);
        }
        222 => {
            l.v12 = ((l.v207 as i64).wrapping_neg());
            l.v208 = (memcmp(&[0_i64, (l.v203.wrapping_add(8_i64)), (l.v206 as i64)]) as i32);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v208 as i64) != 0_i64) { 223 } else { 224 });
        }
        223 => {
            l.v12 = (l.v208 as i64);
            return Some(224);
        }
        224 => {
            l.v209 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v204 = (l.v204 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v203 = l.v205;
            return Some(if ((l.v209 as i64) == 1_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(211);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if ((l.v209 as i64) != 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(213);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v210 = (32_i64.wrapping_mul(l.v204));
            return Some(if (((l.v313 as i64).wrapping_add(l.v210)) != 0_i64) { 231 } else { 233 });
        }
        231 => {
            l.v211 = (sub_a33660(&[(l.v210.wrapping_add((l.v313 as i64)))]) as f64);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            l.v322 = ((l.v211 as i64) as f64);
            l.v212 = ((if ((l.v211 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(235);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v212 = (0_i64 != 0_i64);
            return Some(235);
        }
        235 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if (!((l.v212 as i64) != 0_i64)) { 236 } else { 237 });
        }
        236 => {
            l.v322 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(237);
        }
        237 => {
            return Some(if (l.s1 == 0_i64) { 238 } else { 243 });
        }
        238 => {
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            l.v318 = (((0.0_f64).to_bits() as i64) as f64);
            l.v28 = (l.v311 as f64);
            return Some(if (l.v312 == 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(331);
        }
        _ => None,
    }
}

// split-helper 7/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part6(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(338);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v213 = (l.v17.wrapping_add(16_i64));
            l.v214 = l.s1;
            return Some(244);
        }
        244 => {
            l.v215 = (l.v214.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.v214);
            l.v314 = (l.v214.wrapping_add(313_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v216 = -1_i64;
            return Some(245);
        }
        245 => {
            return Some(if (l.v15 == 0_i64) { 246 } else { 286 });
        }
        246 => {
            l.v216 = l.v314;
            return Some(247);
        }
        247 => {
            l.v222 = l.s1;
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 248 } else { 284 });
        }
        248 => {
            l.v224 = 0_i64;
            return Some(if (l.s1 != 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(300);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v235 = 0_i64;
            l.v11 = (l.v17.wrapping_add(32_i64));
            l.v28 = (l.v311 as f64);
            return Some(if (l.v224 == 0_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(323);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(match l.v224 {
                0_i64 => 258, /* unrecovered variant at 0xfb7700 */
                1_i64 => 260, /* unrecovered variant at 0xfb7700 */
                2_i64 => 265, /* unrecovered variant at 0xfb7700 */
                3_i64 => 276, /* unrecovered variant at 0xfb7700 */
                _ => 281, /* unrecovered default arm at 0xfb7700 */
            });
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(323);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(if ((l.v224.wrapping_add(1_i64)) == 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(323);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(325);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v236 = (l.v224.wrapping_add(1_i64));
            return Some(if (l.v236 != 0_i64) { 266 } else { 270 });
        }
        266 => {
            return Some(if (l.v236 == 1_i64) { 267 } else { 268 });
        }
        267 => {
            l.v237 = ((l.v224.wrapping_add(2_i64)) as f64);
            return Some(269);
        }
        268 => {
            l.v237 = ((l.v224.wrapping_add(2_i64)) as f64);
            return Some(269);
        }
        269 => {
            return Some(271);
        }
        270 => {
            l.v238 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v224.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v237 = (((_mm_unpackhi_pd(&[(l.v238 as i64), (l.v238 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v238 as i64).wrapping_add(0_i64)))) as f64);
            return Some(271);
        }
        271 => {
            return Some(if ((l.v237 as i64) == ((0.0_f64).to_bits() as i64)) { 272 } else { 274 });
        }
        272 => {
            return Some(323);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(325);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(if ((l.v224.wrapping_add(3_i64)) == 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(323);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(325);
        }
        _ => None,
    }
}

// split-helper 8/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part7(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(325);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v214 = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v216)).wrapping_add(632_i64))));
            return Some(244);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v217 = (l.v215.wrapping_add(24_i64));
            l.v218 = ((l.v215.wrapping_add(2_i64)) as u64);
            l.v219 = (((l.v218 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v218 as i64) >= 3_i64) { 287 } else { 288 });
        }
        287 => {
            l.v218 = (3_i64 as u64);
            return Some(288);
        }
        288 => {
            l.v12 = ((l.v219 as i64).wrapping_neg());
            l.v220 = (memcmp(&[0_i64, (l.v215.wrapping_add(1_i64)), (l.v218 as i64)]) as i32);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v220 as i64) != 0_i64) { 289 } else { 290 });
        }
        289 => {
            l.v12 = (l.v220 as i64);
            return Some(290);
        }
        290 => {
            l.v221 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v216 = (l.v216 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v215 = l.v217;
            return Some(if ((l.v221 as i64) == 1_i64) { 245 } else { 291 });
        }
        291 => {
            return Some(if ((l.v221 as i64) != 0_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(247);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v223 = (32_i64.wrapping_mul(l.v216));
            l.v224 = 0_i64;
            return Some(if (((l.v313 as i64).wrapping_add(l.v223)) != 0_i64) { 295 } else { 296 });
        }
        295 => {
            l.v224 = ((l.v313 as i64).wrapping_add(l.v223));
            return Some(296);
        }
        296 => {
            l.v222 = l.s1;
            return Some(if (l.s1 == 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(252);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            let _ = ((l.v313 as i64), l.v224);
            l.v225 = (l.v17.wrapping_add(16_i64));
            return Some(301);
        }
        301 => {
            l.v226 = l.v222;
            l.v227 = (l.v222.wrapping_add(180_i64));
            l.s1 = l.v226;
            l.v314 = (l.v226.wrapping_add(313_i64));
            l.v12 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v228 = -1_i64;
            return Some(302);
        }
        302 => {
            return Some(if (l.v12 == 0_i64) { 303 } else { 309 });
        }
        303 => {
            l.v228 = l.v314;
            return Some(304);
        }
        304 => {
            l.v224 = (l.v313 as i64);
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(252);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v222 = (l.s1.wrapping_add((l.v228.wrapping_add(79_i64))));
            return Some(301);
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v229 = (l.v227.wrapping_add(24_i64));
            l.v230 = ((l.v227.wrapping_add(2_i64)) as u64);
            l.v231 = (((l.v230 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v230 as i64) >= 2_i64) { 310 } else { 311 });
        }
        310 => {
            l.v230 = (2_i64 as u64);
            return Some(311);
        }
        311 => {
            l.v15 = ((l.v231 as i64).wrapping_neg());
            l.v232 = (memcmp(&[0_i64, (l.v227.wrapping_add(1_i64)), (l.v230 as i64)]) as i32);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v232 as i64) != 0_i64) { 312 } else { 313 });
        }
        312 => {
            l.v15 = (l.v232 as i64);
            return Some(313);
        }
        313 => {
            l.v233 = (((if (l.v15 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v15 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v228 = (l.v228 as i64).wrapping_add(1_i64) as i64;
            l.v12 = (l.v12 as i64).wrapping_sub(24_i64);
            l.v227 = l.v229;
            return Some(if ((l.v233 as i64) == 1_i64) { 302 } else { 314 });
        }
        314 => {
            return Some(if ((l.v233 as i64) != 0_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(304);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v234 = (32_i64.wrapping_mul(l.v228));
            l.v235 = 0_i64;
            return Some(if ((l.s1.wrapping_add(l.v234)) != 0_i64) { 318 } else { 319 });
        }
        318 => {
            l.v235 = (l.s1.wrapping_add(l.v234));
            return Some(319);
        }
        319 => {
            l.v224 = (l.v313 as i64);
            l.v11 = (l.v17.wrapping_add(32_i64));
            l.v28 = (l.v311 as f64);
            return Some(if ((l.v313 as i64) != 0_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part8(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(256);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v224 = l.v235;
            return Some(if (l.v235 != 0_i64) { 324 } else { 334 });
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v29 = (sub_a33660(&[l.v224]) as f64);
            l.v318 = ((l.v29 as i64) as f64);
            return Some(if ((l.v29 as i64) == ((0.0_f64).to_bits() as i64)) { 326 } else { 327 });
        }
        326 => {
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            l.v318 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(327);
        }
        327 => {
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v312 != 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(338);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v325 = ((((((l.v325 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            return Some(332);
        }
        332 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            return Some(396);
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            l.v318 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v312 == 0_i64) { 335 } else { 337 });
        }
        335 => {
            return Some(331);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v239 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v239 == 0_i64) { 339 } else { 341 });
        }
        339 => {
            l.v325 = ((((((l.v325 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            return Some(400);
        }
        340 => {
            return Some(341);
        }
        341 => {
            l.v240 = (l.v17.wrapping_add(16_i64));
            l.s1 = (l.v17.wrapping_add(8_i64));
            l.i = l.v239;
            return Some(342);
        }
        342 => {
            return Some(if true { 343 } else { 364 });
        }
        343 => {
            l.v242 = (l.i.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.i);
            l.v314 = (l.i.wrapping_add(626_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v243 = -1_i64;
            return Some(345);
        }
        344 => {
            l.i = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v243)).wrapping_add(632_i64))));
            return Some(342);
        }
        345 => {
            return Some(if (l.v15 == 0_i64) { 346 } else { 348 });
        }
        346 => {
            l.v243 = l.v314;
            return Some(360);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v244 = (l.v242.wrapping_add(24_i64));
            l.v245 = ((l.v242.wrapping_add(16_i64)) as u64);
            l.v246 = (((l.v245 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v245 as i64) >= 3_i64) { 349 } else { 350 });
        }
        349 => {
            l.v245 = (3_i64 as u64);
            return Some(350);
        }
        350 => {
            l.v12 = ((l.v246 as i64).wrapping_neg());
            l.v247 = (memcmp(&[0_i64, (l.v242.wrapping_add(8_i64)), (l.v245 as i64)]) as i32);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v247 as i64) != 0_i64) { 351 } else { 352 });
        }
        351 => {
            l.v12 = (l.v247 as i64);
            return Some(352);
        }
        352 => {
            l.v248 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v243 = (l.v243 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v242 = l.v244;
            return Some(if ((l.v248 as i64) == 1_i64) { 345 } else { 353 });
        }
        353 => {
            return Some(if ((l.v248 as i64) == 0_i64) { 354 } else { 359 });
        }
        354 => {
            l.v250 = ((l.v313 as i64) as i32);
            l.v250 = ((((((l.v250 as i64) >> 8) << 8) | (((if (((l.v313 as i64).wrapping_add((32_i64.wrapping_mul(l.v243)))) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v325 = ((((((l.v325 as i64) >> 32) << 32) | (((l.v250 as i64) as u32) as i64))) as u64);
            l.v249 = l.s1;
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if (l.s1 != 0_i64) { 355 } else { 357 });
        }
        355 => {
            return Some(368);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(387);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part9(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a337a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v249 = l.s1;
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 361 } else { 363 });
        }
        361 => {
            return Some(364);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(342);
        }
        364 => {
            l.v325 = ((((((l.v325 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if (l.s1 == 0_i64) { 365 } else { 367 });
        }
        365 => {
            return Some(387);
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(368);
        }
        368 => {
            l.v12 = (l.v17.wrapping_add(16_i64));
            return Some(369);
        }
        369 => {
            l.v251 = (l.v249.wrapping_add(180_i64));
            l.s1 = l.v249;
            let _ = ((l.v313 as i64), (l.v249.wrapping_add(313_i64)));
            l.v252 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v313 as i64)))));
            l.v253 = -1_i64;
            return Some(370);
        }
        370 => {
            return Some(if (l.v252 == 0_i64) { 371 } else { 377 });
        }
        371 => {
            l.v253 = (l.v313 as i64);
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(372);
        }
        372 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(387);
        }
        374 => {
            return Some(375);
        }
        375 => {
            l.v249 = (l.s1.wrapping_add((l.v253.wrapping_add(79_i64))));
            return Some(369);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v254 = (l.v251.wrapping_add(12_i64));
            l.v255 = ((l.v251.wrapping_add(2_i64)) as u64);
            l.v256 = (((l.v255 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v255 as i64) >= 2_i64) { 378 } else { 379 });
        }
        378 => {
            l.v255 = (2_i64 as u64);
            return Some(379);
        }
        379 => {
            l.v15 = ((l.v256 as i64).wrapping_neg());
            l.v257 = (memcmp(&[0_i64, (l.v251.wrapping_add(1_i64)), (l.v255 as i64)]) as i32);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v257 as i64) != 0_i64) { 380 } else { 381 });
        }
        380 => {
            l.v15 = (l.v257 as i64);
            return Some(381);
        }
        381 => {
            l.v258 = (((if (l.v15 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v15 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v253 = (l.v253 as i64).wrapping_add(1_i64) as i64;
            l.v252 = (l.v252 as i64).wrapping_sub(24_i64);
            l.v251 = l.v254;
            return Some(if ((l.v258 as i64) == 1_i64) { 370 } else { 382 });
        }
        382 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if ((l.v258 as i64) != 0_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(372);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v259 = (32_i64.wrapping_mul(l.v253));
            return Some(if ((l.s1.wrapping_add(l.v259)) == 0_i64) { 386 } else { 392 });
        }
        386 => {
            return Some(387);
        }
        387 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            l.v28 = (l.v311 as f64);
            return Some(if (l.v312 != 0_i64) { 388 } else { 390 });
        }
        388 => {
            return Some(400);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(332);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v260 = (sub_a337a0(&[(l.s1.wrapping_add(l.v259)), (l.v29 as i64)]) as f64);
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v260 as i64));
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v30 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 393 } else { 394 });
        }
        393 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            return Some(394);
        }
        394 => {
            l.v28 = (l.v311 as f64);
            return Some(if (l.v312 == 0_i64) { 395 } else { 399 });
        }
        395 => {
            return Some(396);
        }
        396 => {
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            l.a8 = (0_i64 as i128);
            return Some(397);
        }
        397 => {
            l.v32 = (0_i64 != 0_i64);
            return Some(522);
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

// split-helper 11/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part10(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a337a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v261 = (l.v17.wrapping_add(8_i64));
            l.v316 = (((l.v30 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v261 == 0_i64) { 401 } else { 403 });
        }
        401 => {
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(464);
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v262 = (l.v17.wrapping_add(16_i64));
            let _ = ((l.v313 as i64), l.v261);
            l.v263 = l.v261;
            return Some(404);
        }
        404 => {
            return Some(if (2_i64 != 0_i64) { 405 } else { 415 });
        }
        405 => {
            l.v264 = (l.v263.wrapping_add(180_i64));
            l.s1 = l.v263;
            l.v314 = (l.v263.wrapping_add(313_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v314))));
            l.v265 = -1_i64;
            return Some(406);
        }
        406 => {
            return Some(if (l.v15 == 0_i64) { 407 } else { 413 });
        }
        407 => {
            l.v265 = l.v314;
            return Some(408);
        }
        408 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            return Some(if (!((l.v109 as i64) != 0_i64)) { 409 } else { 411 });
        }
        409 => {
            l.v263 = (l.s1.wrapping_add((l.v265.wrapping_add(79_i64))));
            return Some(404);
        }
        410 => {
            return Some(411);
        }
        411 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(430);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(415);
        }
        414 => {
            return Some(404);
        }
        415 => {
            l.v266 = (l.v264.wrapping_add(12_i64));
            l.v267 = ((l.v264.wrapping_add(2_i64)) as u64);
            l.v268 = (((l.v267 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v267 as i64) >= 2_i64) { 416 } else { 417 });
        }
        416 => {
            l.v267 = (2_i64 as u64);
            return Some(417);
        }
        417 => {
            l.v12 = ((l.v268 as i64).wrapping_neg());
            l.v269 = (memcmp(&[0_i64, (l.v264.wrapping_add(1_i64)), (l.v267 as i64)]) as i32);
            return Some(if ((l.v269 as i64) != 0_i64) { 418 } else { 419 });
        }
        418 => {
            l.v12 = (l.v269 as i64);
            return Some(419);
        }
        419 => {
            l.v270 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v265 = (l.v265 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v264 = l.v266;
            return Some(if ((l.v270 as i64) == 1_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(406);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(if ((l.v270 as i64) != 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(408);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v271 = (32_i64.wrapping_mul(l.v265));
            return Some(if ((l.s1.wrapping_add(l.v271)) != 0_i64) { 426 } else { 427 });
        }
        426 => {
            l.v272 = (sub_a337a0(&[(l.s1.wrapping_add(l.v271)), (l.v29 as i64)]) as f64);
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = (l.v317, (l.v272 as i64));
            l.v273 = ((if ((l.v272 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(428);
        }
        427 => {
            l.v273 = (0_i64 != 0_i64);
            return Some(428);
        }
        428 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if (!((l.v273 as i64) != 0_i64)) { 429 } else { 431 });
        }
        429 => {
            return Some(430);
        }
        430 => {
            let _ = (l.v317, ((1.0_f64).to_bits() as i64));
            return Some(431);
        }
        431 => {
            l.v274 = (l.v313 as i64);
            return Some(if ((l.v313 as i64) == 0_i64) { 432 } else { 434 });
        }
        432 => {
            return Some(459);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v12 = (l.v17.wrapping_add(16_i64));
            return Some(435);
        }
        435 => {
            l.v275 = l.v274;
            l.v276 = (l.v274.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.v275);
            l.s1 = (l.v275.wrapping_add(626_i64));
            l.v277 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1))));
            l.v278 = -1_i64;
            return Some(436);
        }
        436 => {
            return Some(if (l.v277 == 0_i64) { 437 } else { 443 });
        }
        437 => {
            l.v278 = l.s1;
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(438);
        }
        438 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 439 } else { 441 });
        }
        439 => {
            return Some(459);
        }
        _ => None,
    }
}

// split-helper 12/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part11(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            l.v274 = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v278)).wrapping_add(632_i64))));
            return Some(435);
        }
        442 => {
            return Some(443);
        }
        443 => {
            l.v279 = (l.v276.wrapping_add(24_i64));
            l.v280 = ((l.v276.wrapping_add(16_i64)) as u64);
            l.v281 = (((l.v280 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v280 as i64) >= 2_i64) { 444 } else { 445 });
        }
        444 => {
            l.v280 = (2_i64 as u64);
            return Some(445);
        }
        445 => {
            l.v15 = ((l.v281 as i64).wrapping_neg());
            l.v282 = (memcmp(&[0_i64, (l.v276.wrapping_add(8_i64)), (l.v280 as i64)]) as i32);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            return Some(if ((l.v282 as i64) != 0_i64) { 446 } else { 447 });
        }
        446 => {
            l.v15 = (l.v282 as i64);
            return Some(447);
        }
        447 => {
            l.v283 = (((if (l.v15 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v15 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v278 = (l.v278 as i64).wrapping_add(1_i64) as i64;
            l.v277 = (l.v277 as i64).wrapping_sub(24_i64);
            l.v276 = l.v279;
            return Some(if ((l.v283 as i64) == 1_i64) { 436 } else { 448 });
        }
        448 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if ((l.v283 as i64) != 0_i64) { 449 } else { 451 });
        }
        449 => {
            return Some(438);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v284 = (32_i64.wrapping_mul(l.v278));
            return Some(if (((l.v313 as i64).wrapping_add(l.v284)) != 0_i64) { 452 } else { 458 });
        }
        452 => {
            l.v29 = (sub_a33660(&[(l.v284.wrapping_add((l.v313 as i64)))]) as f64);
            l.v31 = ((l.v29 as i64) as f64);
            l.a8 = (0_i64 as i128);
            return Some(if ((l.v29 as i64) == ((0.0_f64).to_bits() as i64)) { 453 } else { 454 });
        }
        453 => {
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(454);
        }
        454 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            l.v16 = (l.v317 as f64);
            return Some(if (l.v312 == 0_i64) { 455 } else { 457 });
        }
        455 => {
            return Some(520);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(463);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v312 == 0_i64) { 460 } else { 462 });
        }
        460 => {
            l.a8 = (0_i64 as i128);
            l.v32 = (0_i64 != 0_i64);
            l.v28 = (l.v311 as f64);
            l.v16 = (l.v317 as f64);
            return Some(522);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v16 = (l.v317 as f64);
            return Some(463);
        }
        463 => {
            return Some(464);
        }
        464 => {
            l.v285 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v285 == 0_i64) { 465 } else { 467 });
        }
        465 => {
            l.a8 = (0_i64 as i128);
            return Some(520);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v327 = ((l.v31 as i64) as f64);
            let _ = (l.v317, (l.v16 as i64));
            l.v286 = (l.v17.wrapping_add(16_i64));
            let _ = ((l.v313 as i64), l.v285);
            l.v287 = l.v285;
            return Some(468);
        }
        468 => {
            return Some(if (2_i64 != 0_i64) { 469 } else { 479 });
        }
        469 => {
            l.v288 = (l.v287.wrapping_add(180_i64));
            l.s1 = l.v287;
            l.v312 = (l.v287.wrapping_add(313_i64));
            l.v15 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v312))));
            l.v289 = -1_i64;
            return Some(470);
        }
        470 => {
            return Some(if (l.v15 == 0_i64) { 471 } else { 477 });
        }
        471 => {
            l.v289 = l.v312;
            return Some(472);
        }
        472 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v109 as i64) != 0_i64)) { 473 } else { 475 });
        }
        473 => {
            l.v287 = (l.s1.wrapping_add((l.v289.wrapping_add(79_i64))));
            return Some(468);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(493);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(479);
        }
        478 => {
            return Some(468);
        }
        479 => {
            l.v290 = (l.v288.wrapping_add(12_i64));
            l.v291 = ((l.v288.wrapping_add(2_i64)) as u64);
            l.v292 = (((l.v291 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v291 as i64) >= 3_i64) { 480 } else { 481 });
        }
        _ => None,
    }
}

// split-helper 13/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part12(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a337a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v291 = (3_i64 as u64);
            return Some(481);
        }
        481 => {
            l.v12 = ((l.v292 as i64).wrapping_neg());
            l.v293 = (memcmp(&[0_i64, (l.v288.wrapping_add(1_i64)), (l.v291 as i64)]) as i32);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            return Some(if ((l.v293 as i64) != 0_i64) { 482 } else { 483 });
        }
        482 => {
            l.v12 = (l.v293 as i64);
            return Some(483);
        }
        483 => {
            l.v294 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v289 = (l.v289 as i64).wrapping_add(1_i64) as i64;
            l.v15 = (l.v15 as i64).wrapping_sub(24_i64);
            l.v288 = l.v290;
            return Some(if ((l.v294 as i64) == 1_i64) { 484 } else { 486 });
        }
        484 => {
            return Some(470);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(if ((l.v294 as i64) != 0_i64) { 487 } else { 489 });
        }
        487 => {
            return Some(472);
        }
        488 => {
            return Some(489);
        }
        489 => {
            l.v295 = (32_i64.wrapping_mul(l.v289));
            return Some(if ((l.s1.wrapping_add(l.v295)) != 0_i64) { 490 } else { 492 });
        }
        490 => {
            let _ = ((l.v296 as i64), sub_a337a0(&[(l.s1.wrapping_add(l.v295)), (l.v29 as i64)]));
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            l.a8 = ((l.v296 as i64) as i128);
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            l.v297 = ((if ((l.a8 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(494);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            l.v297 = (0_i64 != 0_i64);
            return Some(494);
        }
        494 => {
            l.v28 = (l.v311 as f64);
            l.v298 = (l.v313 as i64);
            l.v11 = (l.v17.wrapping_add(32_i64));
            l.v16 = (l.v317 as f64);
            l.v31 = ((l.v327 as i64) as f64);
            return Some(if (!((l.v297 as i64) != 0_i64)) { 495 } else { 496 });
        }
        495 => {
            l.a8 = (0_i64 as i128);
            return Some(496);
        }
        496 => {
            return Some(if ((l.v313 as i64) == 0_i64) { 497 } else { 499 });
        }
        497 => {
            return Some(397);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v12 = (l.v17.wrapping_add(16_i64));
            l.v329 = (((l.a8 as i64).wrapping_add(0_i64)) as u64);
            return Some(500);
        }
        500 => {
            l.v299 = (l.v298.wrapping_add(360_i64));
            let _ = ((l.v313 as i64), l.v298);
            l.s1 = (l.v298.wrapping_add(626_i64));
            l.v300 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1))));
            l.v301 = -1_i64;
            return Some(501);
        }
        501 => {
            return Some(if (l.v300 == 0_i64) { 502 } else { 508 });
        }
        502 => {
            l.v301 = l.s1;
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(503);
        }
        503 => {
            l.v109 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 504 } else { 506 });
        }
        504 => {
            return Some(520);
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v298 = ((l.v313 as i64).wrapping_add(((8_i64.wrapping_mul(l.v301)).wrapping_add(632_i64))));
            return Some(500);
        }
        507 => {
            return Some(508);
        }
        508 => {
            l.v302 = (l.v299.wrapping_add(24_i64));
            l.v303 = ((l.v299.wrapping_add(16_i64)) as u64);
            l.v304 = (((l.v303 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v303 as i64) >= 2_i64) { 509 } else { 510 });
        }
        509 => {
            l.v303 = (2_i64 as u64);
            return Some(510);
        }
        510 => {
            l.v15 = ((l.v304 as i64).wrapping_neg());
            l.v305 = (memcmp(&[0_i64, (l.v299.wrapping_add(8_i64)), (l.v303 as i64)]) as i32);
            l.a8 = ((l.v329 as i64) as i128);
            l.v31 = ((l.v327 as i64) as f64);
            l.v16 = (l.v317 as f64);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            return Some(if ((l.v305 as i64) != 0_i64) { 511 } else { 512 });
        }
        511 => {
            l.v15 = (l.v305 as i64);
            return Some(512);
        }
        512 => {
            l.v306 = (((if (l.v15 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v15 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v301 = (l.v301 as i64).wrapping_add(1_i64) as i64;
            l.v300 = (l.v300 as i64).wrapping_sub(24_i64);
            l.v299 = l.v302;
            return Some(if ((l.v306 as i64) == 1_i64) { 501 } else { 513 });
        }
        513 => {
            l.v11 = (l.v17.wrapping_add(32_i64));
            return Some(if ((l.v306 as i64) != 0_i64) { 514 } else { 516 });
        }
        514 => {
            return Some(503);
        }
        515 => {
            return Some(516);
        }
        516 => {
            l.v307 = (32_i64.wrapping_mul(l.v301));
            return Some(if (((l.v313 as i64).wrapping_add(l.v307)) != 0_i64) { 517 } else { 519 });
        }
        517 => {
            l.v29 = (sub_a33660(&[(l.v307.wrapping_add((l.v313 as i64)))]) as f64);
            l.a8 = ((l.v329 as i64) as i128);
            l.v31 = ((l.v327 as i64) as f64);
            l.v16 = (l.v317 as f64);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            l.v32 = ((if ((l.v29 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(521);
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

// split-helper 14/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part13(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v32 = (0_i64 != 0_i64);
            return Some(521);
        }
        521 => {
            l.v28 = (l.v311 as f64);
            return Some(522);
        }
        522 => {
            l.v353 = l.v11;
            l.v33 = ((l.v29 as i64) as u64);
            return Some(if ((l.v29 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 523 } else { 524 });
        }
        523 => {
            l.v33 = (9223372036854775807_i64 as u64);
            return Some(524);
        }
        524 => {
            return Some(if (!((l.v32 as i64) != 0_i64)) { 525 } else { 526 });
        }
        525 => {
            l.v33 = (0_i64 as u64);
            return Some(526);
        }
        526 => {
            return Some(if ((l.v33 as i64) >= 10_i64) { 527 } else { 528 });
        }
        527 => {
            l.v33 = (0_i64 as u64);
            return Some(528);
        }
        528 => {
            l.v334 = -1_i64;
            l.v337 = -1_i64;
            l.v340 = -1_i64;
            return Some(if (((l.v33 as i64).wrapping_sub(6_i64)) < -5_i64) { 529 } else { 531 });
        }
        529 => {
            l.si128 = (_mm_load_si128(&[(l.v315 as i64)]) as i128);
            return Some(664);
        }
        530 => {
            return Some(531);
        }
        531 => {
            l.v15 = (0_i64.wrapping_add(((4_i64.wrapping_mul((l.v33 as i64))).wrapping_add(2_i64))));
            l.v319 = (l.v15.wrapping_add(((0_i64.wrapping_add(((4_i64.wrapping_mul((l.v33 as i64))).wrapping_add(3_i64)))).wrapping_shl((6_i64 as u32)))));
            l.v37 = (((0.0_f64).to_bits() as i64) as f64);
            l.si128 = ((l.v315 as i64) as i128);
            l.v316 = (((l.v30 as i64).wrapping_add(0_i64)) as f64);
            l.v332 = ((l.v33 as i64) as u64);
            let _ = (l.v317, (l.v16 as i64));
            l.v327 = ((l.v31 as i64) as f64);
            l.v329 = (((l.a8 as i64).wrapping_add(0_i64)) as u64);
            return Some(532);
        }
        532 => {
            l.v38 = l.v15;
            l.v315 = ((l.si128 as i64) as i128);
            return Some(533);
        }
        533 => {
            let _ = ((l.v313 as i64), l.v38);
            l.v321 = ((l.v37 as i64) as u64);
            l.v348 = (l.v321 as i64);
            l.ptr = 0_i64;
            let _ = sub_30d440(&[l.v323, 0_i64, l.v348]);
            l.s1 = (l.v323.wrapping_add(1_i64));
            l.v314 = (l.v323.wrapping_add(0_i64));
            return Some(if ((l.v17 != 5_i64) || ({ let _ = ({ l.v39 = (l.v17.wrapping_add(8_i64)); (l.v39 as i64) }); (l.v39 == ((0.0_f64).to_bits() as i64)) })) { 534 } else { 536 });
        }
        534 => {
            l.v12 = 0_i64;
            return Some(559);
        }
        535 => {
            return Some(536);
        }
        536 => {
            let _ = ((l.v326 as i64), (l.v37 as i64));
            let _ = (l.v311, (l.v28 as i64));
            l.v40 = ((l.v323.wrapping_add(2_i64)) as u64);
            l.v331 = (l.v17.wrapping_add(16_i64));
            return Some(537);
        }
        537 => {
            l.v41 = (l.v39.wrapping_add(180_i64));
            l.v312 = l.v39;
            l.v344 = ((l.v39.wrapping_add(313_i64)) as u64);
            l.v42 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v344 as i64)))));
            l.v43 = -1_i64;
            return Some(538);
        }
        538 => {
            return Some(if (l.v42 == 0_i64) { 539 } else { 548 });
        }
        539 => {
            l.v43 = (l.v344 as i64);
            l.si128 = ((l.v315 as i64) as i128);
            l.v37 = ((l.v326 as i64) as f64);
            return Some(540);
        }
        540 => {
            l.a3 = ((l.v313 as i64) as u64);
            return Some(if (l.v331 == 0_i64) { 541 } else { 546 });
        }
        541 => {
            l.v12 = 0_i64;
            l.v28 = (l.v311 as f64);
            l.v50 = ((l.v313 as i64).wrapping_add(48_i64));
            l.v51 = ((l.v313 as i64).wrapping_add(56_i64));
            return Some(if (l.v50 != 0_i64) { 542 } else { 544 });
        }
        542 => {
            return Some(564);
        }
        543 => {
            return Some(544);
        }
        544 => {
            return Some(561);
        }
        545 => {
            return Some(546);
        }
        546 => {
            l.v331 = (l.v331 as i64).wrapping_sub(1_i64) as i64;
            l.v39 = (l.v312.wrapping_add((l.v43.wrapping_add(79_i64))));
            return Some(537);
        }
        547 => {
            return Some(548);
        }
        548 => {
            l.v44 = (l.v41.wrapping_add(12_i64));
            l.v45 = ((l.v41.wrapping_add(2_i64)) as u64);
            l.v46 = ((l.v40 as i64).wrapping_sub((l.v45 as i64)));
            return Some(if ((l.v40 as i64) < (l.v45 as i64)) { 549 } else { 550 });
        }
        549 => {
            l.v45 = ((l.v40 as i64) as u64);
            return Some(550);
        }
        550 => {
            l.v47 = (memcmp(&[l.s1, (l.v41.wrapping_add(1_i64)), (l.v45 as i64)]) as i32);
            return Some(if ((l.v47 as i64) != 0_i64) { 551 } else { 552 });
        }
        551 => {
            l.v46 = (l.v47 as i64);
            return Some(552);
        }
        552 => {
            l.v48 = (((if (l.v46 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v46 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v43 = (l.v43 as i64).wrapping_add(1_i64) as i64;
            l.v42 = (l.v42 as i64).wrapping_sub(24_i64);
            l.v41 = l.v44;
            return Some(if ((l.v48 as i64) == 1_i64) { 538 } else { 553 });
        }
        553 => {
            l.v37 = ((l.v326 as i64) as f64);
            return Some(if ((l.v48 as i64) != 0_i64) { 554 } else { 556 });
        }
        554 => {
            l.si128 = ((l.v315 as i64) as i128);
            return Some(540);
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v49 = (32_i64.wrapping_mul(l.v43));
            l.v12 = 0_i64;
            return Some(if ((l.v312.wrapping_add(l.v49)) != 0_i64) { 557 } else { 558 });
        }
        557 => {
            l.v12 = (l.v312.wrapping_add(l.v49));
            return Some(558);
        }
        558 => {
            l.v28 = (l.v311 as f64);
            return Some(559);
        }
        559 => {
            l.si128 = ((l.v315 as i64) as i128);
            l.a3 = ((l.v313 as i64) as u64);
            l.v50 = ((l.v313 as i64).wrapping_add(48_i64));
            l.v51 = ((l.v313 as i64).wrapping_add(56_i64));
            return Some(if (l.v50 == 0_i64) { 560 } else { 563 });
        }
        _ => None,
    }
}

// split-helper 15/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part14(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a337a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fab770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v54 = l.v51;
            let _ = (l.v51, ((-0.0_f64).to_bits() as i64));
            return Some(574);
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(if (l.v51 < 0_i64) { 565 } else { 567 });
        }
        565 => {
            return Some(2);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(if (l.v51 != ((0.0_f64).to_bits() as i64)) { 568 } else { 573 });
        }
        568 => {
            l.v52 = malloc(&[l.v51]);
            return Some(if (l.v52 != 0_i64) { 569 } else { 571 });
        }
        569 => {
            l.v53 = l.v52;
            let _ = memcpy(&[l.v52, l.v50, l.v51]);
            l.v54 = l.v53;
            l.v28 = (l.v51 as f64);
            l.si128 = ((l.v315 as i64) as i128);
            l.a3 = ((l.v313 as i64) as u64);
            return Some(574);
        }
        570 => {
            return Some(571);
        }
        571 => {
            let _ = sub_16c973(&[1_i64, l.v51]);
            return Some(572);
        }
        572 => {
            let _ = sub_172658(&[(l.v78 as i64), 3_i64, 0_i64]);
            return Some(573);
        }
        573 => {
            l.v54 = (0_i64.wrapping_add(1_i64));
            l.v28 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = (l.v51, ((0.0_f64).to_bits() as i64));
            return Some(574);
        }
        574 => {
            l.v15 = ((l.a3 as i64).wrapping_add(64_i64));
            // ++*(_QWORD *)&v37;
            return Some(if (l.v12 != 0_i64) { 575 } else { 655 });
        }
        575 => {
            l.v312 = l.v54;
            return Some(match (l.a3 as i64) {
                0_i64 => 577, /* unrecovered variant at 0xfb7700 */
                1_i64 => 581, /* unrecovered variant at 0xfb7700 */
                2_i64 => 591, /* unrecovered variant at 0xfb7700 */
                3_i64 => 620, /* unrecovered variant at 0xfb7700 */
                4_i64 => 640, /* unrecovered variant at 0xfb7700 */
                _ => 654, /* unrecovered default arm at 0xfb7700 */
            });
        }
        576 => {
            return Some(577);
        }
        577 => {
            l.v311 = l.v51;
            l.v57 = ((l.v28 as i64) as f64);
            l.v58 = ((l.a3 as i64).wrapping_add(8_i64));
            let _ = sub_a06f70(&[l.v348, l.v12]);
            l.v12 = l.ptr;
            let _ = sub_fab770(&[l.v323, l.ptr, l.v350, l.v58]);
            l.v59 = ((l.v323.wrapping_add(0_i64)) as u64);
            l.si128 = (_mm_loadl_epi64(&[(l.v323.wrapping_add(1_i64))]) as i128);
            l.v351 = ((l.v323.wrapping_add(2_i64)) as u64);
            return Some(if (l.v348 != 0_i64) { 578 } else { 579 });
        }
        578 => {
            l.v315 = ((l.si128 as i64) as i128);
            let _ = free(&[l.v12]);
            l.si128 = (_mm_load_si128(&[(l.v315 as i64)]) as i128);
            return Some(579);
        }
        579 => {
            return Some(599);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v65 = l.v51;
            l.v57 = ((l.v28 as i64) as f64);
            l.v66 = (((l.a3 as i64).wrapping_add(16_i64)) as u64);
            l.v311 = l.v65;
            return Some(if (l.v65 < 0_i64) { 582 } else { 583 });
        }
        582 => {
            l.v67 = l.v312;
            return Some(584);
        }
        583 => {
            let _ = sub_a05bb0(&[l.v312, (l.v57 as i64), ((l.si128 as i64).wrapping_add(0_i64))]);
            return Some(584);
        }
        584 => {
            let _ = (((l.v315 as i64).wrapping_add(0_i64)), l.v67);
            let _ = (((l.v71 as i64).wrapping_add(0_i64)), sub_a33660(&[l.v12]));
            return Some(if (((l.v71 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 585 } else { 586 });
        }
        585 => {
            l.v71 = (((l.v315 as i64).wrapping_add(0_i64)) as i128);
            return Some(586);
        }
        586 => {
            return Some(if (((l.v71 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 587 } else { 589 });
        }
        587 => {
            l.si128 = (0_i64 as i128);
            return Some(598);
        }
        588 => {
            return Some(589);
        }
        589 => {
            l.v72 = ((l.v66 as i64) as i128);
            return Some(649);
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(if ((l.v12 == 2_i64) && ({ let _ = (if (({ l.v61 = (l.v12.wrapping_add(8_i64)); (l.v61 as i64) }) == 2_i64) { ({ l.v62 = ((l.v12.wrapping_add(16_i64)) as f64); (l.v62 as i64) }) } else { (if (l.v61 != 1_i64) { ({ let _ = ({ l.v77 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v12.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128); (l.v77 as i64) }); ({ l.v62 = (((_mm_unpackhi_pd(&[(l.v77 as i64), (l.v77 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v77 as i64).wrapping_add(0_i64)))) as f64); (l.v62 as i64) }) }) } else { ({ l.v62 = ((l.v12.wrapping_add(16_i64)) as f64); (l.v62 as i64) }) }) }); ((((l.v62 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) })) { 592 } else { 607 });
        }
        592 => {
            l.v315 = (((l.a3 as i64).wrapping_add(8_i64)) as i128);
            l.v81 = (((l.a3 as i64).wrapping_add(16_i64)) as f64);
            l.v313 = ((l.v81 as i64) as i128);
            let _ = (((l.v82 as i64).wrapping_add(0_i64)), sub_a337a0(&[l.v12, (l.v81 as i64)]));
            l.v83 = ((l.v82 as i64) as i128);
            return Some(if (((l.v82 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 593 } else { 597 });
        }
        593 => {
            return Some(if (l.v51 < 0_i64) { 594 } else { 595 });
        }
        594 => {
            l.v83 = (l.v312 as i128);
            return Some(596);
        }
        595 => {
            let _ = (((l.v84 as i64).wrapping_add(0_i64)), sub_a05bb0(&[l.v312, (l.v28 as i64), ((0.0_f64).to_bits() as i64)]));
            l.v83 = ((l.v84 as i64) as i128);
            return Some(596);
        }
        596 => {
            return Some(597);
        }
        597 => {
            l.v311 = l.v51;
            l.v57 = ((l.v28 as i64) as f64);
            let _ = (((l.v86 as i64).wrapping_add(1_i64)), ((l.v313 as i64).wrapping_add(1_i64)));
            let _ = (((l.v86 as i64).wrapping_add(0_i64)), fmin(&[(l.v313 as i64), ((l.v83 as i64).wrapping_add(0_i64))]));
            l.v87 = (_mm_cmplt_sd(&[(l.v83 as i64), (l.v315 as i64)]) as i128);
            l.si128 = (_mm_or_pd(&[_mm_and_pd(&[(l.v87 as i64), (l.v315 as i64)]), _mm_andn_pd(&[(l.v87 as i64), (l.v86 as i64)])]) as i128);
            return Some(598);
        }
        598 => {
            l.v59 = (-9223372036854775808_i64 as u64);
            return Some(599);
        }
        599 => {
            l.v78 = ((l.v321 as i64) as u64);
            return Some(if ((l.v321 as i64) >= 3_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part15(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(572);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v88 = ((if ((l.v334.wrapping_add((3_i64.wrapping_mul((l.v321 as i64))))) <= 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v315 = ((l.si128 as i64) as i128);
            return Some(if (!((l.v88 as i64) != 0_i64)) { 603 } else { 604 });
        }
        603 => {
            let _ = free(&[(l.v335.wrapping_add((3_i64.wrapping_mul((l.v321 as i64)))))]);
            l.si128 = (_mm_load_si128(&[(l.v315 as i64)]) as i128);
            l.v78 = ((l.v321 as i64) as u64);
            return Some(604);
        }
        604 => {
            l.v89 = (3_i64.wrapping_mul((l.v78 as i64)));
            let _ = ((l.v334.wrapping_add(l.v89)), (l.v59 as i64));
            let _ = ((l.v335.wrapping_add(l.v89)), ((l.si128 as i64).wrapping_add(0_i64)));
            let _ = ((l.v336.wrapping_add(l.v89)), (l.v351 as i64));
            return Some(if (l.v311 > 0_i64) { 605 } else { 606 });
        }
        605 => {
            let _ = free(&[l.v312]);
            l.si128 = (_mm_load_si128(&[(l.v315 as i64)]) as i128);
            return Some(606);
        }
        606 => {
            l.v28 = ((l.v57 as i64) as f64);
            return Some(613);
        }
        607 => {
            l.v78 = ((l.v321 as i64) as u64);
            return Some(if ((l.v321 as i64) >= 3_i64) { 608 } else { 610 });
        }
        608 => {
            return Some(572);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(if ((l.v334.wrapping_add((3_i64.wrapping_mul((l.v321 as i64))))) > 0_i64) { 611 } else { 612 });
        }
        611 => {
            let _ = free(&[(l.v335.wrapping_add((3_i64.wrapping_mul((l.v321 as i64)))))]);
            l.v78 = ((l.v321 as i64) as u64);
            return Some(612);
        }
        612 => {
            l.v79 = l.v312;
            l.si128 = (l.v312 as i128);
            l.v80 = (3_i64.wrapping_mul((l.v78 as i64)));
            let _ = ((l.v334.wrapping_add(l.v80)), l.v51);
            let _ = ((l.v335.wrapping_add(l.v80)), l.v79);
            let _ = ((l.v336.wrapping_add(l.v80)), (l.v28 as i64));
            l.v351 = ((l.v28 as i64) as u64);
            return Some(613);
        }
        613 => {
            return Some(if (l.v314 != 0_i64) { 614 } else { 615 });
        }
        614 => {
            l.v315 = ((l.si128 as i64) as i128);
            let _ = free(&[l.s1]);
            l.si128 = (_mm_load_si128(&[(l.v315 as i64)]) as i128);
            return Some(615);
        }
        615 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            l.v33 = ((l.v332 as i64) as u64);
            l.v16 = (l.v317 as f64);
            l.v31 = ((l.v327 as i64) as f64);
            l.a8 = ((l.v329 as i64) as i128);
            return Some(if (l.v15 == l.v319) { 616 } else { 618 });
        }
        616 => {
            return Some(664);
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(532);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v63 = l.v12;
            l.v311 = l.v51;
            return Some(match l.v63 {
                0_i64 => 622, /* unrecovered variant at 0xfb7700 */
                1_i64 => 624, /* unrecovered variant at 0xfb7700 */
                2_i64 => 626, /* unrecovered variant at 0xfb7700 */
                3_i64 => 634, /* unrecovered variant at 0xfb7700 */
                _ => 636, /* unrecovered default arm at 0xfb7700 */
            });
        }
        621 => {
            return Some(622);
        }
        622 => {
            l.v57 = ((l.v28 as i64) as f64);
            l.v64 = (0_i64 as u8);
            return Some(638);
        }
        623 => {
            return Some(624);
        }
        624 => {
            l.v57 = ((l.v28 as i64) as f64);
            l.v64 = ((l.v12.wrapping_add(1_i64)) as u8);
            return Some(638);
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.v75 = (l.v12.wrapping_add(8_i64));
            return Some(if (l.v75 != 0_i64) { 627 } else { 631 });
        }
        627 => {
            return Some(if (l.v75 == 1_i64) { 628 } else { 629 });
        }
        628 => {
            l.v76 = ((l.v12.wrapping_add(16_i64)) as f64);
            return Some(630);
        }
        629 => {
            l.v76 = ((l.v12.wrapping_add(16_i64)) as f64);
            return Some(630);
        }
        630 => {
            return Some(632);
        }
        631 => {
            l.v85 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v12.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v76 = (((_mm_unpackhi_pd(&[(l.v85 as i64), (l.v85 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v85 as i64).wrapping_add(0_i64)))) as f64);
            return Some(632);
        }
        632 => {
            l.v57 = ((l.v28 as i64) as f64);
            l.v64 = ((if ((l.v76 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8);
            let _ = (((l.si128 as i64).wrapping_add(0_i64)), ((l.v315 as i64).wrapping_add(0_i64)));
            return Some(638);
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v57 = ((l.v28 as i64) as f64);
            l.v64 = ((if ((l.v12.wrapping_add(24_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(638);
        }
        635 => {
            return Some(636);
        }
        636 => {
            l.v57 = ((l.v28 as i64) as f64);
            l.v64 = (1_i64 as u8);
            return Some(638);
        }
        637 => {
            return Some(638);
        }
        638 => {
            l.si128 = (((l.v64 as i64) | (((l.si128 as i64).wrapping_add(0_i64)) & -256_i64)) as i128);
            l.v59 = (-9223372036854775807_i64 as u64);
            return Some(599);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part16(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6fd20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(if (l.v51 < 0_i64) { 641 } else { 642 });
        }
        641 => {
            l.v60 = (l.v312 as f64);
            return Some(643);
        }
        642 => {
            l.v60 = (sub_a05bb0(&[l.v312, (l.v28 as i64), ((l.si128 as i64).wrapping_add(0_i64))]) as f64);
            return Some(643);
        }
        643 => {
            let _ = ((l.v313 as i64), (l.v60 as i64));
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), sub_a33660(&[l.v12]));
            l.v315 = ((l.v68 as i64) as i128);
            let _ = sub_a6fd20(&[]);
            l.v70 = ((l.v315 as i64) as i128);
            l.si128 = (0_i64 as i128);
            return Some(if (((l.v315 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 644 } else { 645 });
        }
        644 => {
            l.v70 = ((l.v313 as i64) as i128);
            return Some(645);
        }
        645 => {
            l.v311 = l.v51;
            return Some(if (((l.v70 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 646 } else { 648 });
        }
        646 => {
            l.v57 = ((l.v28 as i64) as f64);
            return Some(598);
        }
        647 => {
            return Some(648);
        }
        648 => {
            l.v71 = ((l.v70 as i64) as i128);
            l.v57 = ((l.v28 as i64) as f64);
            l.v72 = ((l.v69 as i64) as i128);
            return Some(649);
        }
        649 => {
            l.v73 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v72 as i64), 0_i64]), 0_i64]) as i128);
            l.v74 = ((l.v71 as i64) as i128);
            l.si128 = (_mm_unpackhi_pd(&[(l.v73 as i64), (l.v73 as i64)]) as i128);
            let _ = (((l.si128 as i64).wrapping_add(0_i64)), (((l.si128 as i64).wrapping_add(0_i64)).wrapping_add((((l.v73 as i64).wrapping_add(0_i64)).wrapping_add(((-1.0_f64).to_bits() as i64))))));
            return Some(if (((l.v74 as i64).wrapping_add(0_i64)) > ((l.si128 as i64).wrapping_add(0_i64))) { 650 } else { 652 });
        }
        650 => {
            return Some(598);
        }
        651 => {
            return Some(652);
        }
        652 => {
            l.v59 = (-9223372036854775808_i64 as u64);
            l.si128 = ((l.v74 as i64) as i128);
            return Some(599);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v55 = ((l.v321 as i64) as u64);
            return Some(if ((l.v321 as i64) >= 3_i64) { 656 } else { 658 });
        }
        656 => {
            return Some(6);
        }
        657 => {
            return Some(658);
        }
        658 => {
            return Some(if ((l.v334.wrapping_add((3_i64.wrapping_mul((l.v321 as i64))))) > 0_i64) { 659 } else { 660 });
        }
        659 => {
            l.v12 = l.v54;
            let _ = free(&[(l.v335.wrapping_add((3_i64.wrapping_mul((l.v321 as i64)))))]);
            l.v54 = l.v12;
            l.si128 = ((l.v315 as i64) as i128);
            l.v55 = ((l.v321 as i64) as u64);
            return Some(660);
        }
        660 => {
            l.v56 = (3_i64.wrapping_mul((l.v55 as i64)));
            let _ = ((l.v334.wrapping_add(l.v56)), l.v51);
            let _ = ((l.v335.wrapping_add(l.v56)), l.v54);
            let _ = ((l.v336.wrapping_add(l.v56)), (l.v28 as i64));
            return Some(if (l.v314 != 0_i64) { 661 } else { 662 });
        }
        661 => {
            let _ = free(&[l.s1]);
            l.si128 = ((l.v315 as i64) as i128);
            return Some(662);
        }
        662 => {
            l.v38 = l.v15;
            return Some(if (l.v15 != l.v319) { 533 } else { 663 });
        }
        663 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v316 as i64));
            l.v33 = ((l.v332 as i64) as u64);
            l.v16 = (l.v317 as f64);
            l.v31 = ((l.v327 as i64) as f64);
            l.a8 = ((l.v329 as i64) as i128);
            return Some(664);
        }
        664 => {
            l.v315 = ((l.si128 as i64) as i128);
            return Some(if ((l.v325 as i64) != 0_i64) { 665 } else { 666 });
        }
        665 => {
            let _ = (l.v312, (l.v318 as i64));
            l.v35 = 0_i64;
            l.v36 = ((l.v320 as i64) as u64);
            return Some(671);
        }
        666 => {
            l.v90 = ((l.v318 as i64) as u64);
            return Some(if ((l.v318 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 667 } else { 668 });
        }
        667 => {
            l.v90 = (9223372036854775807_i64 as u64);
            return Some(668);
        }
        668 => {
            l.v312 = 0_i64;
            l.v35 = 0_i64;
            l.v36 = ((l.v320 as i64) as u64);
            return Some(if ((l.v90 as i64) < 74_i64) { 669 } else { 670 });
        }
        669 => {
            l.v35 = (0_i64.wrapping_add((2_i64.wrapping_mul((l.v90 as i64)))));
            l.v312 = (0_i64.wrapping_add((2_i64.wrapping_mul((l.v90 as i64)))));
            return Some(670);
        }
        670 => {
            return Some(671);
        }
        671 => {
            l.v91 = 4587366580439587226_i64;
            return Some(if (((l.v30 as i64).wrapping_add(0_i64)) >= ((0.05_f64).to_bits() as i64)) { 672 } else { 675 });
        }
        672 => {
            l.v91 = ((l.v30 as i64).wrapping_add(0_i64));
            return Some(if (((l.v30 as i64).wrapping_add(0_i64)) > ((2.0_f64).to_bits() as i64)) { 673 } else { 674 });
        }
        673 => {
            l.v91 = 4611686018427387904_i64;
            return Some(674);
        }
        674 => {
            return Some(675);
        }
        675 => {
            l.v331 = l.v91;
            l.s1 = 4591870180066957722_i64;
            return Some(if ((l.v16 as i64) >= ((0.1_f64).to_bits() as i64)) { 676 } else { 679 });
        }
        676 => {
            l.s1 = (l.v16 as i64);
            return Some(if ((l.v16 as i64) > ((4.0_f64).to_bits() as i64)) { 677 } else { 678 });
        }
        677 => {
            l.s1 = 4616189618054758400_i64;
            return Some(678);
        }
        678 => {
            return Some(679);
        }
        679 => {
            l.v92 = (0_i64 as i128);
            let _ = ((l.v313 as i64), 0_i64);
            return Some(if ((l.v31 as i64) >= ((0.0_f64).to_bits() as i64)) { 680 } else { 683 });
        }
        _ => None,
    }
}

// split-helper 18/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part17(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            let _ = ((l.v313 as i64), (l.v31 as i64));
            return Some(if ((l.v31 as i64) > ((2.0_f64).to_bits() as i64)) { 681 } else { 682 });
        }
        681 => {
            let _ = ((l.v313 as i64), 4611686018427387904_i64);
            return Some(682);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(if ((l.a8 as i64) >= ((0.0_f64).to_bits() as i64)) { 684 } else { 687 });
        }
        684 => {
            l.v92 = ((l.a8 as i64) as i128);
            return Some(if ((l.a8 as i64) > ((60.0_f64).to_bits() as i64)) { 685 } else { 686 });
        }
        685 => {
            l.v92 = (0_i64 as i128);
            return Some(686);
        }
        686 => {
            return Some(687);
        }
        687 => {
            let _ = ((l.v92 as i64), ((l.v92 as i64).wrapping_mul(((10.0_f64).to_bits() as i64))));
            return Some(if (((((l.v92 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 688 } else { 694 });
        }
        688 => {
            l.v12 = (l.v33 as i64);
            l.v326 = ((l.v92 as i64) as i128);
            l.v93 = (sub_1fa22b0(&[(l.v92 as i64)]) as f64);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), ((l.v326 as i64).wrapping_add(0_i64)));
            let _ = ((l.v92 as i64), (l.v93 as i64));
            return Some(if (((l.v326 as i64).wrapping_sub((l.v93 as i64))) >= ((0.5_f64).to_bits() as i64)) { 689 } else { 690 });
        }
        689 => {
            let _ = ((l.v92 as i64), ((l.v93 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v33 = (l.v12 as u64);
            return Some(693);
        }
        690 => {
            l.v33 = (l.v12 as u64);
            return Some(if (((if ((l.v93 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v326 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 691 } else { 692 });
        }
        691 => {
            let _ = (((l.v92 as i64).wrapping_add(0_i64)), -9223372036854775808_i64);
            return Some(692);
        }
        692 => {
            return Some(693);
        }
        693 => {
            return Some(694);
        }
        694 => {
            l.v94 = (({ let _d = ((10.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v92 as i64).wrapping_div(_d) } }) as f64);
            let _ = ((l.v326 as i64), (l.v94 as i64));
            let _ = (l.v311, (l.v28 as i64));
            return Some(if ((l.v36 as i64) == 0_i64) { 695 } else { 698 });
        }
        695 => {
            return Some(696);
        }
        696 => {
            let _ = ((l.v343.wrapping_add(0_i64)), -1_i64);
            return Some(742);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(match (l.v36 as i64) {
                2_i64 => 700, /* unrecovered variant at 0xfb7700 */
                3_i64 => 702, /* unrecovered variant at 0xfb7700 */
                _ => 791, /* unrecovered default arm at 0xfb7700 */
            });
        }
        699 => {
            return Some(700);
        }
        700 => {
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(696);
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v12 = ((l.v36 as i64).wrapping_add(24_i64));
            return Some(if (l.v12 == 0_i64) { 703 } else { 705 });
        }
        703 => {
            return Some(696);
        }
        704 => {
            return Some(705);
        }
        705 => {
            l.v15 = ((l.v36 as i64).wrapping_add(16_i64));
            return Some(if (l.v12 == 1_i64) { 706 } else { 714 });
        }
        706 => {
            l.v97 = 0_i64;
            l.v98 = (0_i64 as u64);
            return Some(707);
        }
        707 => {
            l.v139 = ((l.v15.wrapping_add(l.v97)) as i8);
            l.v140 = 1_i64;
            return Some(if ((l.v139 as i64) < 0_i64) { 708 } else { 712 });
        }
        708 => {
            return Some(if ((l.v139 as i64) >= 192_i64) { 709 } else { 710 });
        }
        709 => {
            l.v140 = (2_i64.wrapping_sub((if ((l.v139 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(711);
        }
        710 => {
            l.v140 = 0_i64;
            return Some(711);
        }
        711 => {
            return Some(712);
        }
        712 => {
            l.v98 = ((l.v98 as i64).wrapping_add(l.v140) as u64);
            return Some(730);
        }
        713 => {
            return Some(714);
        }
        714 => {
            l.v97 = 0_i64;
            l.v98 = (0_i64 as u64);
            return Some(715);
        }
        715 => {
            l.v136 = ((l.v15.wrapping_add(l.v97)) as i8);
            l.v135 = 1_i64;
            l.v137 = 1_i64;
            return Some(if ((l.v136 as i64) < 0_i64) { 716 } else { 720 });
        }
        716 => {
            return Some(if ((l.v136 as i64) >= 192_i64) { 717 } else { 718 });
        }
        717 => {
            l.v137 = (2_i64.wrapping_sub((if ((l.v136 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(719);
        }
        718 => {
            l.v137 = 0_i64;
            return Some(719);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part18(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fab770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb6270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v138 = ((l.v15.wrapping_add((l.v97.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v138 as i64) < 0_i64) { 721 } else { 725 });
        }
        721 => {
            return Some(if ((l.v138 as i64) >= 192_i64) { 722 } else { 723 });
        }
        722 => {
            l.v135 = (2_i64.wrapping_sub((if ((l.v138 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(724);
        }
        723 => {
            l.v135 = 0_i64;
            return Some(724);
        }
        724 => {
            return Some(725);
        }
        725 => {
            l.v98 = ((l.v98 as i64).wrapping_add((l.v135.wrapping_add(l.v137))) as u64);
            l.v97 = (l.v97 as i64).wrapping_add(2_i64);
            return Some(if ((l.v12 & 9223372036854775806_i64) != l.v97) { 715 } else { 726 });
        }
        726 => {
            return Some(if ((l.v12 & 1_i64) != 0_i64) { 727 } else { 729 });
        }
        727 => {
            return Some(707);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(730);
        }
        730 => {
            return Some(if ((l.v98 as i64) > 70_i64) { 731 } else { 733 });
        }
        731 => {
            return Some(696);
        }
        732 => {
            return Some(733);
        }
        733 => {
            l.v36 = ((l.v33 as i64) as u64);
            return Some(if (sub_fb6270(&[l.v15, l.v12]) != 0_i64) { 734 } else { 740 });
        }
        734 => {
            let _ = sub_30da80(&[l.v343, l.v15, l.v12]);
            l.v28 = (l.v343 as f64);
            let _ = (((l.v198 as i64).wrapping_add(0_i64)), ((38.0_f64).to_bits() as i64));
            l.v199 = (_mm_cmpneq_sd(&[(l.v322 as i64), (l.v198 as i64)]) as i128);
            let _ = (((l.v198 as i64).wrapping_add(0_i64)), ((37.0_f64).to_bits() as i64));
            l.v30 = (_mm_and_pd(&[_mm_cmpneq_sd(&[(l.v322 as i64), (l.v198 as i64)]), (l.v199 as i64)]) as i128);
            l.v33 = ((l.v36 as i64) as u64);
            l.v94 = ((l.v326 as i64) as f64);
            return Some(if (((_mm_cvtsi128_si32(&[(l.v30 as i64)]) & 1_i64) | (if ((l.v343.wrapping_add(0_i64)) == -1_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 735 } else { 737 });
        }
        735 => {
            return Some(742);
        }
        736 => {
            return Some(737);
        }
        737 => {
            l.v12 = (l.v343.wrapping_add(1_i64));
            let _ = sub_fab770(&[l.v323, (l.v343.wrapping_add(1_i64)), (l.v343.wrapping_add(2_i64)), 10_i64]);
            return Some(if ((l.v28 as i64) != ((0.0_f64).to_bits() as i64)) { 738 } else { 739 });
        }
        738 => {
            let _ = free(&[l.v12]);
            return Some(739);
        }
        739 => {
            let _ = qmemcpy(&[l.v343, l.v323, 24_i64]);
            return Some(741);
        }
        740 => {
            let _ = ((l.v343.wrapping_add(0_i64)), -1_i64);
            return Some(741);
        }
        741 => {
            l.v33 = ((l.v36 as i64) as u64);
            l.v94 = ((l.v326 as i64) as f64);
            return Some(742);
        }
        742 => {
            l.v154 = (-1_i64 as u64);
            let _ = ((l.v155 as i64), 0_i64);
            return Some(if (((l.v324 as i64) != 0_i64) && ((l.v324 as i64) == 3_i64)) { 743 } else { 746 });
        }
        743 => {
            l.v156 = ((l.v324 as i64).wrapping_add(24_i64));
            return Some(if (l.v156 != 0_i64) { 744 } else { 745 });
        }
        744 => {
            l.v12 = (l.v33 as i64);
            let _ = sub_fab770(&[l.v323, ((l.v324 as i64).wrapping_add(16_i64)), l.v156, 10_i64]);
            l.v154 = (-1_i64 as u64);
            l.v94 = ((l.v326 as i64) as f64);
            l.v33 = (l.v12 as u64);
            l.v155 = ((l.v323.wrapping_add(0_i64)) as u64);
            l.v358 = ((l.v323.wrapping_add(1_i64)) as i128);
            return Some(745);
        }
        745 => {
            return Some(746);
        }
        746 => {
            l.v157 = (fmin(&[fmax(&[(l.v322 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as f64);
            l.v158 = ((l.v157 as i64) as i32);
            l.v314 = l.v35;
            return Some(if ((l.v33 as i64) != 0_i64) { 747 } else { 772 });
        }
        747 => {
            l.v154 = (-9223372036854775808_i64 as u64);
            l.v159 = (l.v352 as i64);
            l.v160 = (9221120237041090560_i64 as u64);
            return Some(if (l.v334 != -1_i64) { 748 } else { 755 });
        }
        748 => {
            l.v160 = ((l.v334.wrapping_sub(9223372036854775807_i64)) as u64);
            l.v161 = ((l.v334.wrapping_sub(9223372036854775807_i64)) & (l.v334.wrapping_shr((63_i64 as u32))));
            return Some(if (l.v161 != 0_i64) { 749 } else { 753 });
        }
        749 => {
            return Some(if (l.v161 == 1_i64) { 750 } else { 751 });
        }
        750 => {
            l.v162 = (l.v335 as u64);
            l.v154 = (-9223372036854775808_i64 as u64);
            return Some(752);
        }
        751 => {
            l.v162 = (l.v335 as u64);
            l.v154 = (-9223372036854775807_i64 as u64);
            return Some(752);
        }
        752 => {
            return Some(754);
        }
        753 => {
            l.v319 = (((((l.v319 as i64) >> 32) << 32) | (((l.v157 as i64) as u32) as i64)));
            l.v163 = ((l.v155 as i64) as u64);
            l.v164 = ((l.v33 as i64) as u64);
            let _ = sub_30da80(&[l.v323, l.v335, l.v336]);
            l.v155 = ((l.v163 as i64) as u64);
            l.v158 = (l.v319 as i32);
            l.v94 = ((l.v326 as i64) as f64);
            l.v33 = ((l.v164 as i64) as u64);
            l.v162 = ((l.v323.wrapping_add(1_i64)) as u64);
            l.v154 = ((l.v323.wrapping_add(0_i64)) as u64);
            l.v160 = ((l.v323.wrapping_add(2_i64)) as u64);
            return Some(754);
        }
        754 => {
            l.v352 = ((l.v162 as i64) as u64);
            l.v159 = (l.v356 as i64);
            return Some(755);
        }
        755 => {
            let _ = (l.v159, (l.v160 as i64));
            l.v165 = (-9223372036854775808_i64 as u64);
            l.v166 = (l.v321 as i64);
            l.v167 = (9221120237041090560_i64 as u64);
            return Some(if (l.v337 != -1_i64) { 756 } else { 763 });
        }
        756 => {
            l.v167 = ((l.v337.wrapping_sub(9223372036854775807_i64)) as u64);
            l.v168 = ((l.v337.wrapping_sub(9223372036854775807_i64)) & (l.v337.wrapping_shr((63_i64 as u32))));
            return Some(if (l.v168 != 0_i64) { 757 } else { 761 });
        }
        757 => {
            return Some(if (l.v168 == 1_i64) { 758 } else { 759 });
        }
        758 => {
            l.v169 = (l.v338 as u64);
            l.v165 = (-9223372036854775808_i64 as u64);
            return Some(760);
        }
        759 => {
            l.v169 = (l.v338 as u64);
            l.v165 = (-9223372036854775807_i64 as u64);
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/20 | addr=0xfb7700 | source=crates/kr-sim/src/world/triggers.rs:452 | blocks=760..798
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb7700_part19(l: &mut LocalsFB7700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(762);
        }
        761 => {
            l.v319 = (((((l.v319 as i64) >> 32) << 32) | (((l.v158 as i64) as u32) as i64)));
            l.v170 = ((l.v155 as i64) as u64);
            l.v171 = ((l.v33 as i64) as u64);
            l.v172 = ((l.v154 as i64) as u64);
            let _ = sub_30da80(&[l.v323, l.v338, l.v339]);
            l.v154 = ((l.v172 as i64) as u64);
            l.v155 = ((l.v170 as i64) as u64);
            l.v35 = l.v314;
            l.v158 = (l.v319 as i32);
            l.v94 = ((l.v326 as i64) as f64);
            l.v33 = ((l.v171 as i64) as u64);
            l.v169 = ((l.v323.wrapping_add(1_i64)) as u64);
            l.v165 = ((l.v323.wrapping_add(0_i64)) as u64);
            l.v167 = ((l.v323.wrapping_add(2_i64)) as u64);
            return Some(762);
        }
        762 => {
            l.v321 = ((l.v169 as i64) as u64);
            l.v166 = l.v357;
            return Some(763);
        }
        763 => {
            let _ = (l.v166, (l.v167 as i64));
            l.v173 = (-9223372036854775808_i64 as u64);
            l.v174 = l.v348;
            l.v175 = (9221120237041090560_i64 as u64);
            return Some(if (l.v340 != -1_i64) { 764 } else { 771 });
        }
        764 => {
            l.v175 = ((l.v340.wrapping_sub(9223372036854775807_i64)) as u64);
            l.v176 = ((l.v340.wrapping_sub(9223372036854775807_i64)) & (l.v340.wrapping_shr((63_i64 as u32))));
            return Some(if (l.v176 != 0_i64) { 765 } else { 769 });
        }
        765 => {
            return Some(if (l.v176 == 1_i64) { 766 } else { 767 });
        }
        766 => {
            l.v177 = (l.v341 as u64);
            l.v173 = (-9223372036854775808_i64 as u64);
            return Some(768);
        }
        767 => {
            l.v177 = (l.v341 as u64);
            l.v173 = (-9223372036854775807_i64 as u64);
            return Some(768);
        }
        768 => {
            return Some(770);
        }
        769 => {
            l.v178 = ((l.v158 as i64) as i32);
            l.v179 = ((l.v155 as i64) as u64);
            l.v180 = ((l.v33 as i64) as u64);
            l.v181 = ((l.v154 as i64) as u64);
            let _ = sub_30da80(&[l.v323, l.v341, l.v342]);
            l.v154 = ((l.v181 as i64) as u64);
            l.v155 = ((l.v179 as i64) as u64);
            l.v158 = ((l.v178 as i64) as i32);
            l.v94 = ((l.v326 as i64) as f64);
            l.v33 = ((l.v180 as i64) as u64);
            l.v177 = ((l.v323.wrapping_add(1_i64)) as u64);
            l.v173 = ((l.v323.wrapping_add(0_i64)) as u64);
            l.v175 = ((l.v323.wrapping_add(2_i64)) as u64);
            return Some(770);
        }
        770 => {
            l.v348 = (l.v177 as i64);
            l.v174 = l.v323;
            return Some(771);
        }
        771 => {
            l.v324 = ((l.v173 as i64) as u64);
            l.v344 = ((l.v165 as i64) as u64);
            let _ = (l.v174, (l.v175 as i64));
            l.v36 = ((l.v352 as i64) as u64);
            l.v28 = ((l.v356 as i64) as f64);
            l.v9 = ((l.v321 as i64) as u64);
            l.v12 = l.v357;
            l.v15 = l.v348;
            l.v8 = ((l.v323.wrapping_add(0_i64)) as u64);
            return Some(772);
        }
        772 => {
            return Some(if ((l.v35 == 0_i64) || (l.v312 != 0_i64)) { 773 } else { 775 });
        }
        773 => {
            return Some(777);
        }
        774 => {
            return Some(775);
        }
        775 => {
            l.v322 = ((l.v155 as i64) as f64);
            l.v182 = ((l.v158 as i64) as i32);
            l.v183 = ((l.v33 as i64) as u64);
            l.v320 = ((l.v36 as i64) as u64);
            l.v184 = ((l.v154 as i64) as u64);
            l.v319 = l.v12;
            l.v185 = l.v15;
            l.v186 = ((l.v8 as i64) as u64);
            l.v318 = ((l.v28 as i64) as f64);
            l.v187 = ((l.v9 as i64) as u64);
            l.v188 = (bcmp(&[l.v314, 0_i64, 6_i64]) as i32);
            l.v9 = ((l.v187 as i64) as u64);
            l.v28 = ((l.v318 as i64) as f64);
            l.v8 = ((l.v186 as i64) as u64);
            l.v15 = l.v185;
            l.v12 = l.v319;
            l.v154 = ((l.v184 as i64) as u64);
            l.v36 = ((l.v320 as i64) as u64);
            let _ = ((l.v155 as i64), (l.v322 as i64));
            l.v158 = ((l.v182 as i64) as i32);
            l.v33 = ((l.v183 as i64) as u64);
            let _ = (((l.v189 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            l.v190 = (_mm_cmpneq_sd(&[l.s1, (l.v189 as i64)]) as i128);
            l.v30 = (_mm_cmpneq_sd(&[l.v331, (l.v189 as i64)]) as i128);
            l.v94 = ((l.v326 as i64) as f64);
            l.v191 = (((if ((l.v188 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) | _mm_cvtsi128_si32(&[_mm_or_pd(&[(l.v30 as i64), (l.v190 as i64)])])) as i8);
            l.v157 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (l.v313 as i64));
            l.v192 = (2_i64 as i8);
            return Some(if ((((l.v191 as i64) & 1_i64) | (((l.v325 as i64) & 1_i64) | (if ((l.v313 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))) != 0_i64) { 776 } else { 778 });
        }
        776 => {
            return Some(777);
        }
        777 => {
            l.v192 = ((l.v325 as i64) as i8);
            return Some(778);
        }
        778 => {
            l.v193 = ((l.v347 as i64) as u64);
            return Some(if ((l.v347 as i64) == (l.v345 as i64)) { 779 } else { 780 });
        }
        779 => {
            l.v322 = ((l.v155 as i64) as f64);
            l.v332 = ((l.v33 as i64) as u64);
            l.v319 = (((((l.v319 as i64) >> 32) << 32) | (((l.v158 as i64) as u32) as i64)));
            l.v320 = ((l.v36 as i64) as u64);
            l.v196 = ((l.v154 as i64) as u64);
            l.v325 = ((l.v8 as i64) as u64);
            l.v318 = ((l.v28 as i64) as f64);
            l.v197 = ((l.v9 as i64) as u64);
            let _ = sub_1c97a0(&[(l.v345 as i64), (l.v157 as i64), ((l.v30 as i64).wrapping_add(0_i64)), (l.v94 as i64)]);
            l.v9 = ((l.v197 as i64) as u64);
            l.v28 = ((l.v318 as i64) as f64);
            l.v8 = ((l.v325 as i64) as u64);
            l.v154 = ((l.v196 as i64) as u64);
            l.v36 = ((l.v320 as i64) as u64);
            let _ = ((l.v155 as i64), (l.v322 as i64));
            l.v158 = (l.v319 as i32);
            l.v94 = ((l.v326 as i64) as f64);
            l.v33 = ((l.v332 as i64) as u64);
            return Some(780);
        }
        780 => {
            l.v194 = l.v346;
            l.v195 = (216_i64.wrapping_mul((l.v193 as i64)));
            let _ = qmemcpy(&[(l.v346.wrapping_add(l.v195)), l.v343, 24_i64]);
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(24_i64)))), (l.v155 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(32_i64)))), (l.v358 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(48_i64)))), (l.v154 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(56_i64)))), (l.v36 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(64_i64)))), (l.v28 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(72_i64)))), (l.v344 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(80_i64)))), (l.v9 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(88_i64)))), l.v12);
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(96_i64)))), (l.v324 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(104_i64)))), l.v15);
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(112_i64)))), (l.v8 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(120_i64)))), (l.v33 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(128_i64)))), l.v314);
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(136_i64)))), l.v312);
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(144_i64)))), l.v331);
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(152_i64)))), l.s1);
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(160_i64)))), (l.v313 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(168_i64)))), (l.v192 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(176_i64)))), (l.v333 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(184_i64)))), (l.v330 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(192_i64)))), (l.v328 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(200_i64)))), (l.v94 as i64));
            let _ = ((l.v194.wrapping_add((l.v195.wrapping_add(208_i64)))), (l.v158 as i64));
            l.v347 = (((l.v193 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (l.v334 > 0_i64) { 781 } else { 782 });
        }
        781 => {
            let _ = free(&[l.v335]);
            return Some(782);
        }
        782 => {
            l.v15 = l.v354;
            l.v11 = l.v353;
            return Some(if (l.v337 > 0_i64) { 783 } else { 784 });
        }
        783 => {
            let _ = free(&[l.v338]);
            return Some(784);
        }
        784 => {
            return Some(if (l.v340 > 0_i64) { 785 } else { 786 });
        }
        785 => {
            let _ = free(&[l.v341]);
            return Some(786);
        }
        786 => {
            l.v16 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v11 == l.v15) { 787 } else { 789 });
        }
        787 => {
            return Some(796);
        }
        788 => {
            return Some(789);
        }
        789 => {
            return Some(793);
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(696);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(11);
        }
        794 => {
            return Some(795);
        }
        795 => {
            return Some(796);
        }
        796 => {
            l.v308 = l.v355;
            let _ = ((l.v355.wrapping_add(2_i64)), (l.v347 as i64));
            let _ = (l.v308, (l.v345 as i64));
            l.result = l.v346;
            let _ = ((l.v308.wrapping_add(1_i64)), l.v346);
            l._ret = l.result;
            return None;
        }
        797 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfb7700 | size=9910B | source=crates/kr-sim/src/world/triggers.rs:452
// attributed_module=kr_sim::world::triggers | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/triggers.rs:452 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fb7700(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: i128) -> i64 {
    let mut l = LocalsFB7700 {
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
        s1: 0_i64,
        si128: 0_i128,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_u64,
        v107: 0_i32,
        v108: 0_i8,
        v109: false,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0.0_f64,
        v112: false,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_i32,
        v121: 0_i8,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_u64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_u64,
        v132: 0_i32,
        v133: 0_i8,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i8,
        v137: 0_i64,
        v138: 0_i8,
        v139: 0_i8,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_i64,
        v150: 0_i32,
        v151: 0_i8,
        v152: 0_i64,
        v153: false,
        v154: 0_u64,
        v155: 0_u64,
        v156: 0_i64,
        v157: 0.0_f64,
        v158: 0_i32,
        v159: 0_i64,
        v16: 0.0_f64,
        v160: 0_u64,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_u64,
        v164: 0_u64,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_u64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_u64,
        v172: 0_u64,
        v173: 0_u64,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_u64,
        v178: 0_i32,
        v179: 0_u64,
        v18: 0_i64,
        v180: 0_u64,
        v181: 0_u64,
        v182: 0_i32,
        v183: 0_u64,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_u64,
        v188: 0_i32,
        v189: 0_i128,
        v19: 0_i128,
        v190: 0_i128,
        v191: 0_i8,
        v192: 0_i8,
        v193: 0_u64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_u64,
        v198: 0_i128,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_u64,
        v207: 0_u64,
        v208: 0_i32,
        v209: 0_i8,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: false,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_u64,
        v219: 0_u64,
        v22: 0_i64,
        v220: 0_i32,
        v221: 0_i8,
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
        v231: 0_u64,
        v232: 0_i32,
        v233: 0_i8,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0.0_f64,
        v238: 0_i128,
        v239: 0_i64,
        v24: 0_u64,
        v240: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_u64,
        v246: 0_u64,
        v247: 0_i32,
        v248: 0_i8,
        v249: 0_i64,
        v25: 0_u64,
        v250: 0_i32,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_u64,
        v256: 0_u64,
        v257: 0_i32,
        v258: 0_i8,
        v259: 0_i64,
        v26: 0_i32,
        v260: 0.0_f64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_u64,
        v268: 0_u64,
        v269: 0_i32,
        v27: 0_i8,
        v270: 0_i8,
        v271: 0_i64,
        v272: 0.0_f64,
        v273: false,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0.0_f64,
        v280: 0_u64,
        v281: 0_u64,
        v282: 0_i32,
        v283: 0_i8,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0.0_f64,
        v290: 0_i64,
        v291: 0_u64,
        v292: 0_u64,
        v293: 0_i32,
        v294: 0_i8,
        v295: 0_i64,
        v296: 0_i128,
        v297: false,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_i128,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_u64,
        v304: 0_u64,
        v305: 0_i32,
        v306: 0_i8,
        v307: 0_i64,
        v308: 0_i64,
        v31: 0.0_f64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i128,
        v314: 0_i64,
        v315: 0_i128,
        v316: 0.0_f64,
        v317: 0_i64,
        v318: 0.0_f64,
        v319: 0_i64,
        v32: false,
        v320: 0_u64,
        v321: 0_u64,
        v322: 0.0_f64,
        v323: 0_i64,
        v324: 0_u64,
        v325: 0_u64,
        v326: 0_i128,
        v327: 0.0_f64,
        v328: 0.0_f64,
        v329: 0_u64,
        v33: 0_u64,
        v330: 0.0_f64,
        v331: 0_i64,
        v332: 0_u64,
        v333: 0.0_f64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_u64,
        v345: 0_u64,
        v346: 0_i64,
        v347: 0_u64,
        v348: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_u64,
        v352: 0_u64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0.0_f64,
        v357: 0_i64,
        v358: 0_i128,
        v36: 0_u64,
        v37: 0.0_f64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_i8,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i64,
        v57: 0.0_f64,
        v58: 0_i64,
        v59: 0_u64,
        v60: 0.0_f64,
        v61: 0_i64,
        v62: 0.0_f64,
        v63: 0_i64,
        v64: 0_u8,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i128,
        v69: 0_u64,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0.0_f64,
        v77: 0_i128,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0.0_f64,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
        v88: false,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_i128,
        v93: 0.0_f64,
        v94: 0.0_f64,
        v95: 0_i64,
        v96: false,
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
            0 => sub_fb7700_part0(&mut l, _pc),
            1 => sub_fb7700_part1(&mut l, _pc),
            2 => sub_fb7700_part2(&mut l, _pc),
            3 => sub_fb7700_part3(&mut l, _pc),
            4 => sub_fb7700_part4(&mut l, _pc),
            5 => sub_fb7700_part5(&mut l, _pc),
            6 => sub_fb7700_part6(&mut l, _pc),
            7 => sub_fb7700_part7(&mut l, _pc),
            8 => sub_fb7700_part8(&mut l, _pc),
            9 => sub_fb7700_part9(&mut l, _pc),
            10 => sub_fb7700_part10(&mut l, _pc),
            11 => sub_fb7700_part11(&mut l, _pc),
            12 => sub_fb7700_part12(&mut l, _pc),
            13 => sub_fb7700_part13(&mut l, _pc),
            14 => sub_fb7700_part14(&mut l, _pc),
            15 => sub_fb7700_part15(&mut l, _pc),
            16 => sub_fb7700_part16(&mut l, _pc),
            17 => sub_fb7700_part17(&mut l, _pc),
            18 => sub_fb7700_part18(&mut l, _pc),
            19 => sub_fb7700_part19(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
