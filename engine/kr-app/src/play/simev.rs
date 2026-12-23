// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/simev.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=439 | chunks=11
#[allow(dead_code)]
struct Locals846980 {
    a1: i64,
    a2: i64,
    a3: f64,
    i: i64,
    n: i64,
    ptr: i64,
    s2: i64,
    v10: i64,
    v100: f32,
    v101: f32,
    v102: i64,
    v103: i128,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: u64,
    v113: i64,
    v114: i64,
    v115: i128,
    v116: i128,
    v117: i64,
    v118: u64,
    v119: i128,
    v12: i64,
    v121: i64,
    v122: i32,
    v123: i64,
    v124: u64,
    v125: i64,
    v128: i8,
    v129: i64,
    v13: bool,
    v130: i64,
    v131: u64,
    v132: i64,
    v135: i8,
    v136: i64,
    v137: bool,
    v138: u32,
    v139: u8,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i32,
    v144: u64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i32,
    v152: i64,
    v153: u64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: f64,
    v163: f64,
    v164: f64,
    v165: f32,
    v166: f32,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: bool,
    v170: i64,
    v171: u64,
    v172: i64,
    v173: i8,
    v174: i64,
    v175: u64,
    v176: i64,
    v177: u64,
    v178: i64,
    v179: f32,
    v18: i64,
    v180: f64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: f64,
    v185: i64,
    v186: i64,
    v187: f32,
    v188: f32,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: f64,
    v193: f64,
    v194: f32,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: u8,
    v200: i64,
    v201: i128,
    v202: f64,
    v203: i128,
    v204: i64,
    v205: u64,
    v206: i128,
    v207: f32,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: u64,
    v211: f64,
    v212: i128,
    v213: f64,
    v214: i128,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i128,
    v22: i64,
    v220: i64,
    v221: i64,
    v224: f64,
    v225: i64,
    v226: i64,
    v227: u32,
    v228: i64,
    v229: u64,
    v23: i64,
    v230: i32,
    v231: i64,
    v232: i32,
    v233: i64,
    v234: i32,
    v235: i64,
    v236: i64,
    v238: i64,
    v239: i64,
    v24: i64,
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
    v254: i32,
    v255: i32,
    v256: i32,
    v257: i32,
    v258: i64,
    v259: f32,
    v26: i64,
    v260: i32,
    v261: i32,
    v262: i32,
    v263: i32,
    v264: i32,
    v265: i32,
    v266: i32,
    v267: i32,
    v268: i32,
    v269: i32,
    v27: i64,
    v270: i32,
    v271: i32,
    v272: i32,
    v273: i32,
    v274: i32,
    v275: i32,
    v276: i32,
    v277: i32,
    v278: i32,
    v279: i32,
    v28: i64,
    v280: i32,
    v281: i32,
    v282: i32,
    v283: i32,
    v284: i32,
    v285: i32,
    v286: i32,
    v287: i32,
    v288: i32,
    v289: i32,
    v29: i64,
    v290: i32,
    v291: i32,
    v292: i32,
    v293: i32,
    v294: i32,
    v295: i32,
    v296: i32,
    v297: i32,
    v298: i32,
    v299: i32,
    v3: i64,
    v30: i64,
    v300: i32,
    v301: i64,
    v302: i32,
    v303: i32,
    v304: i32,
    v305: i32,
    v306: i32,
    v307: i32,
    v308: i32,
    v309: i32,
    v31: i32,
    v310: i32,
    v311: i32,
    v312: i32,
    v313: i32,
    v314: i32,
    v315: i32,
    v316: i32,
    v317: i32,
    v318: i32,
    v319: i32,
    v32: i64,
    v320: i32,
    v321: i32,
    v322: f32,
    v323: i32,
    v324: f32,
    v325: i32,
    v326: i8,
    v327: i8,
    v328: i8,
    v329: i8,
    v33: i64,
    v330: i8,
    v331: i64,
    v332: i64,
    v333: i32,
    v334: i64,
    v335: i32,
    v336: i64,
    v337: i32,
    v338: i8,
    v339: i32,
    v34: i64,
    v340: i8,
    v341: i64,
    v342: i32,
    v343: i64,
    v344: i64,
    v345: i32,
    v346: i8,
    v347: i8,
    v348: i8,
    v349: i32,
    v35: i64,
    v350: i8,
    v351: i64,
    v352: i8,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: u64,
    v4: i64,
    v40: u64,
    v41: i64,
    v42: u64,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i128,
    v47: i64,
    v48: i32,
    v49: i64,
    v5: i64,
    v50: f64,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: i128,
    v55: f64,
    v56: f64,
    v57: f64,
    v58: i64,
    v59: i64,
    v6: bool,
    v60: u32,
    v61: u8,
    v62: i32,
    v63: i64,
    v64: i64,
    v65: i32,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: f64,
    v71: f32,
    v72: i64,
    v73: i64,
    v74: u64,
    v76: i64,
    v77: i64,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i64,
    v81: u64,
    v82: i128,
    v84: i64,
    v85: i32,
    v86: i64,
    v87: f64,
    v88: f32,
    v89: f64,
    v9: i64,
    v90: f64,
    v91: f64,
    v92: f64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: f32,
    v99: f32,
}

// split-helper 1/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part0(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_82cb70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = l.a2;
            l.v5 = l.a2;
            let _ = ((((l.n.wrapping_add(0_i64)) as u32) as i64), (l.a2.wrapping_add(2_i64)));
            l.v6 = ((if ((l.a1.wrapping_add(6808_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((l.v219 as i64).wrapping_add(0_i64)), l.a1);
            return Some(if (!((l.v6 as i64) != 0_i64)) { 1 } else { 74 });
        }
        1 => {
            l.v7 = ((l.a1.wrapping_add(6810_i64)) as u64);
            return Some(if ((l.v7 as i64) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            let _ = ((l.s2.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(6);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v8 = (l.a1.wrapping_add(6809_i64));
            l.v9 = malloc(&[(l.a1.wrapping_add(6810_i64))]);
            return Some(if (l.v9 != 0_i64) { 5 } else { 72 });
        }
        5 => {
            let _ = ((l.s2.wrapping_add(0_i64)), l.v9);
            let _ = memcpy(&[l.v9, l.v8, (l.v7 as i64)]);
            return Some(6);
        }
        6 => {
            l.v220 = l.v4;
            l.v221 = l.v5;
            l.v10 = (l.v5.wrapping_sub(2_i64));
            l.v11 = 32_i64;
            return Some(if (l.v5 >= 2_i64) { 7 } else { 8 });
        }
        7 => {
            l.v11 = (l.v5.wrapping_sub(2_i64));
            return Some(8);
        }
        8 => {
            return Some(if (l.v11 != 44_i64) { 9 } else { 34 });
        }
        9 => {
            return Some(if (l.v11 != 45_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(36);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v3 = (4616_i64.wrapping_mul((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42664_i64))));
            l.v12 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42656_i64));
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 28 });
        }
        14 => {
            return Some(if (l.v3 == 0_i64) { 15 } else { 17 });
        }
        15 => {
            let _ = sub_82cb70(&[((l.v219 as i64).wrapping_add(0_i64)), 0_i64]);
            return Some(36);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = sub_b765a0(&[l.v236]);
            return Some(if (l.v238 == (l.v7 as i64)) { 18 } else { 20 });
        }
        18 => {
            return Some(28);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v13 = (0_i64 != 0_i64);
            return Some(if (l.v236 != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(32);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v12 = (l.v12 as i64).wrapping_add(4616_i64);
            l.v3 = (l.v3 as i64).wrapping_sub(4616_i64);
            return Some(if ((l.v13 as i64) != 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(36);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(13);
        }
        28 => {
            l.v13 = ((if (bcmp(&[l.ptr, (l.s2.wrapping_add(0_i64)), (l.v7 as i64)]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v236 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(24);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = free(&[l.ptr]);
            return Some(24);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if (((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57409_i64)) == 0_i64) || (({ l.v14 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42664_i64)); (l.v14 as i64) }) == 0_i64)) { 35 } else { 41 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if ((l.v7 as i64) == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(56);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(59);
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part1(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_848e40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v15 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42656_i64));
            l.v3 = (4616_i64.wrapping_mul(l.v14));
            l.v16 = 0_i64;
            return Some(42);
        }
        42 => {
            return Some(if true { 43 } else { 66 });
        }
        43 => {
            return Some(if ((l.v15.wrapping_add((l.v16.wrapping_add(4528_i64)))) != (((l.n.wrapping_add(0_i64)) as u32) as i64)) { 44 } else { 46 });
        }
        44 => {
            return Some(62);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_b765a0(&[l.v236]);
            return Some(if (l.v238 != (l.v7 as i64)) { 47 } else { 49 });
        }
        47 => {
            return Some(66);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v17 = ((if (bcmp(&[l.ptr, (l.s2.wrapping_add(0_i64)), (l.v7 as i64)]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v236 != 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(70);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(if ((l.v17 as i64) != 0_i64) { 54 } else { 61 });
        }
        54 => {
            let _ = sub_848e40(&[((l.v219 as i64).wrapping_add(0_i64)), (l.s2.wrapping_add(0_i64)), (l.v7 as i64), 0_i64, 0_i64]);
            return Some(if ((l.v7 as i64) == 0_i64) { 55 } else { 58 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v4 = l.v220;
            l.v5 = l.v221;
            return Some(75);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = free(&[(l.s2.wrapping_add(0_i64))]);
            return Some(56);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v16 = (l.v16 as i64).wrapping_add(4616_i64);
            return Some(if (l.v3 == l.v16) { 63 } else { 65 });
        }
        63 => {
            return Some(36);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(42);
        }
        66 => {
            l.v17 = (0_i64 != 0_i64);
            return Some(if (l.v236 == 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(53);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = free(&[l.ptr]);
            return Some(53);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = sub_16c973(&[1_i64, (l.v7 as i64)]);
            return Some(73);
        }
        73 => {
            let _ = sub_172658(&[(l.v39 as i64), (l.v40 as i64), 0_i64]);
            return Some(74);
        }
        74 => {
            l.v10 = (l.v5.wrapping_sub(2_i64));
            return Some(75);
        }
        75 => {
            l.v18 = 32_i64;
            return Some(if (l.v5 >= 2_i64) { 76 } else { 77 });
        }
        76 => {
            l.v18 = l.v10;
            return Some(77);
        }
        77 => {
            l.v19 = (l.v4.wrapping_add(8_i64));
            return Some(match l.v18 {
                7_i64 => 79, /* unrecovered variant at 0x846980 */
                8_i64 => 84, /* unrecovered variant at 0x846980 */
                49_i64 => 194, /* unrecovered variant at 0x846980 */
                53_i64 => 202, /* unrecovered variant at 0x846980 */
                66_i64 => 226, /* unrecovered variant at 0x846980 */
                82_i64 => 302, /* unrecovered variant at 0x846980 */
                83_i64 => 330, /* unrecovered variant at 0x846980 */
                85_i64 => 353, /* unrecovered variant at 0x846980 */
                86_i64 => 377, /* unrecovered variant at 0x846980 */
                95_i64 => 398, /* unrecovered variant at 0x846980 */
                100_i64 => 431, /* unrecovered variant at 0x846980 */
                _ => 436, /* unrecovered default arm at 0x846980 */
            });
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v20 = ((l.v4.wrapping_add(32_i64)) as u8);
            return Some(if (((l.v4.wrapping_add(2_i64)) == 1_i64) && (({ l.a3 = ((l.v4.wrapping_add(2_i64)) as f64); (l.a3 as i64) }) > ((0.0_f64).to_bits() as i64))) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part2(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_849550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c9360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.a3 = (((l.a3 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            l.v21 = (l.v20 as i64);
            l.v22 = 1_i64;
            l.v23 = ((l.v219 as i64).wrapping_add(0_i64));
            return Some(82);
        }
        81 => {
            l.v21 = (l.v20 as i64);
            l.v23 = ((l.v219 as i64).wrapping_add(0_i64));
            l.v22 = 0_i64;
            return Some(82);
        }
        82 => {
            let _ = sub_849550(&[l.v23, (l.v4.wrapping_add(3_i64)), l.v21, l.v22, (l.a3 as i64)]);
            return None;
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = sub_b765a0(&[l.v228]);
            l.v64 = ((l.v219 as i64).wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(((l.v219 as i64).wrapping_add(0_i64)))) == -1_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(190);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v221 = (0_i64.wrapping_add(((l.v219 as i64).wrapping_add(0_i64))));
            return Some(if ((l.v4.wrapping_add(92_i64)) == 0_i64) { 88 } else { 109 });
        }
        88 => {
            l.v142 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55536_i64));
            return Some(if (l.v142 != 0_i64) { 89 } else { 107 });
        }
        89 => {
            l.v143 = ((l.v4.wrapping_add(22_i64)) as i32);
            l.v220 = (l.v228.wrapping_add(1_i64));
            l.v144 = ((l.v229 as i64) as u64);
            l.v145 = (l.v142.wrapping_neg());
            l.v146 = (5_i64.wrapping_mul(l.v142));
            l.v43 = (l.v142.wrapping_sub(1_i64));
            l.v147 = ((8_i64.wrapping_mul(l.v146)).wrapping_sub(40_i64));
            let _ = ((((l.s2.wrapping_add(0_i64)) as u32) as i64), (l.v143 as i64));
            let _ = ((l.n.wrapping_add(0_i64)), (l.v229 as i64));
            return Some(90);
        }
        90 => {
            return Some(if true { 91 } else { 106 });
        }
        91 => {
            l.v148 = ((l.v64.wrapping_add(55536_i64)) as u64);
            return Some(if (l.v43 >= (l.v148 as i64)) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_172658(&[l.v43, (l.v64.wrapping_add(55536_i64)), 0_i64]);
            return Some(93);
        }
        93 => {
            l.v149 = (l.v64.wrapping_add(55528_i64));
            return Some(if (((l.v149.wrapping_add((l.v147.wrapping_add(24_i64)))) == (l.v143 as i64)) && ((l.v149.wrapping_add((l.v147.wrapping_add(16_i64)))) == (l.v144 as i64))) { 94 } else { 102 });
        }
        94 => {
            l.v150 = (l.v149.wrapping_add((l.v147.wrapping_add(8_i64))));
            l.v151 = (bcmp(&[l.v150, l.v220, (l.v144 as i64)]) as i32);
            l.v144 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v143 = ((l.s2.wrapping_add(0_i64)) as i32);
            return Some(if ((l.v151 as i64) == 0_i64) { 95 } else { 101 });
        }
        95 => {
            l.v235 = l.v150;
            l.v152 = (l.v149.wrapping_add(l.v147));
            l.v227 = ((l.v149.wrapping_add((l.v147.wrapping_add(28_i64)))) as u32);
            l.v224 = ((((((l.v224 as i64) >> 32) << 32) | (((l.v149.wrapping_add((l.v147.wrapping_add(32_i64)))) as u32) as i64))) as f64);
            let _ = memmove(&[(l.v149.wrapping_add(l.v147)), (l.v149.wrapping_add((l.v147.wrapping_add(40_i64)))), (40_i64.wrapping_mul((l.v145.wrapping_add((l.v148 as i64)))))]);
            l.v3 = ((l.v148 as i64).wrapping_sub(1_i64));
            let _ = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55536_i64)), l.v3);
            return Some(if (l.v152 != 0_i64) { 96 } else { 100 });
        }
        96 => {
            return Some(if (l.v152 == -1_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(370);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = free(&[l.v235]);
            return Some(100);
        }
        100 => {
            let _ = sub_9c9360(&[l.v221, (l.v227 as i64), (((l.v224 as i64) as u32) as i64)]);
            l.v143 = ((l.s2.wrapping_add(0_i64)) as i32);
            l.v144 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v43 = (l.v43.wrapping_sub(1_i64));
            l.v147 = (l.v147 as i64).wrapping_sub(40_i64);
            l.v145 = (l.v145 as i64).wrapping_add(1_i64) as i64;
            l.v64 = ((l.v219 as i64).wrapping_add(0_i64));
            return Some(if (l.v145 == 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(190);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(90);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(190);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v65 = ((l.v4.wrapping_add(22_i64)) as i32);
            l.v66 = (l.v4.wrapping_add(48_i64));
            l.v67 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v68 = (4616_i64.wrapping_mul((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42664_i64))));
            return Some(110);
        }
        110 => {
            return Some(if (l.v68 != 0_i64) { 111 } else { 115 });
        }
        111 => {
            l.v69 = (l.v67.wrapping_add(4616_i64));
            l.v68 = (l.v68 as i64).wrapping_sub(4616_i64);
            l.v6 = ((if ((l.v67.wrapping_add(9144_i64)) == (l.v65 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v67 = (l.v67 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v6 as i64) != 0_i64) { 112 } else { 114 });
        }
        112 => {
            l.v70 = (((l.v69.wrapping_add(218_i64)).wrapping_add(0_i64)) as f64);
            let _ = (l.n, _mm_cvtpd_ps(&[(l.v69.wrapping_add(217_i64))]));
            l.v71 = ((l.v70 as i64) as f32);
            return Some(116);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(110);
        }
        115 => {
            let _ = (l.n, 0_i64);
            l.v71 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(116);
        }
        116 => {
            let _ = (l.s2, (l.v71 as i64));
            l.v168 = sub_b7cca0(&[l.v66, 0_i64, 4_i64, l.v68, l.v63]);
            return Some(if (l.v168 != 0_i64) { 117 } else { 146 });
        }
        117 => {
            l.v169 = (l.v168 as u64);
            l.v171 = (5_i64 as u64);
            return Some(if ((l.v168 ^ -9223372036854775808_i64) < 10_i64) { 118 } else { 119 });
        }
        118 => {
            l.v171 = ((l.v168 ^ -9223372036854775808_i64) as u64);
            return Some(119);
        }
        119 => {
            return Some(match (l.v171 as i64) {
                0_i64 => 121, /* unrecovered variant at 0x846980 */
                _ => 143, /* unrecovered default arm at 0x846980 */
            });
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part3(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(147);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v172 = l.v66;
            l.v173 = ((l.v168.wrapping_add(8_i64)) as i8);
            return Some(145);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v169 = ((l.v168.wrapping_add(16_i64)) as u64);
            l.v172 = l.v66;
            return Some(if ((l.v168.wrapping_add(8_i64)) != 0_i64) { 126 } else { 127 });
        }
        126 => {
            l.v202 = ((l.v169 as i64) as f64);
            return Some(128);
        }
        127 => {
            l.v201 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v169 as i64), 0_i64]), 0_i64]) as i128);
            l.v202 = (((_mm_unpackhi_pd(&[(l.v201 as i64), (l.v201 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v201 as i64).wrapping_add(0_i64)))) as f64);
            return Some(128);
        }
        128 => {
            l.v173 = ((if ((l.v202 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(145);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v172 = l.v66;
            return Some(if ((l.v168.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 131 } else { 133 });
        }
        131 => {
            return Some(148);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(139);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v172 = l.v66;
            return Some(if ((l.v168.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 136 } else { 138 });
        }
        136 => {
            return Some(148);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v173 = (1_i64 as i8);
            return Some(145);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v172 = l.v66;
            l.v173 = ((if ((l.v168.wrapping_add(((8_i64.wrapping_mul((if ((l.v169 as i64) == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(145);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v172 = l.v66;
            l.v173 = (1_i64 as i8);
            return Some(145);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(149);
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v172 = l.v66;
            return Some(148);
        }
        148 => {
            l.v173 = (0_i64 as i8);
            return Some(149);
        }
        149 => {
            l.v174 = (l.v228.wrapping_add(1_i64));
            l.v175 = ((l.v229 as i64) as u64);
            l.v176 = sub_b7cca0(&[l.v172, 0_i64, 3_i64, (l.v169 as i64), l.v170]);
            l.v179 = (0_i64 as f32);
            return Some(if (l.v176 == 0_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(165);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v177 = ((l.v176 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v177 as i64) == 4_i64) { 153 } else { 154 });
        }
        153 => {
            l.v180 = ((l.v176.wrapping_add(8_i64)) as f64);
            return Some(164);
        }
        154 => {
            return Some(if ((l.v177 as i64) == 3_i64) { 155 } else { 156 });
        }
        155 => {
            l.v180 = ((l.v176.wrapping_add(8_i64)) as f64);
            return Some(163);
        }
        156 => {
            l.v179 = (0_i64 as f32);
            return Some(if ((l.v177 as i64) != 2_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(165);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v177 = ((l.v176.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v176.wrapping_add(8_i64)) != 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part4(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c9e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9ca3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v180 = ((l.v177 as i64) as f64);
            return Some(162);
        }
        161 => {
            l.v203 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v177 as i64), 0_i64]), 0_i64]) as i128);
            l.v180 = (((_mm_unpackhi_pd(&[(l.v203 as i64), (l.v203 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v203 as i64).wrapping_add(0_i64)))) as f64);
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v179 = ((l.v180 as i64) as f32);
            return Some(165);
        }
        165 => {
            let _ = (l.v220, (l.v179 as i64));
            l.v204 = sub_b7cca0(&[l.v172, 0_i64, 4_i64, (l.v177 as i64), l.v178]);
            return Some(if (l.v204 != 0_i64) { 166 } else { 179 });
        }
        166 => {
            l.v205 = ((l.v204 ^ -9223372036854775808_i64) as u64);
            l.v206 = (l.n as i128);
            return Some(if ((l.v205 as i64) == 4_i64) { 167 } else { 168 });
        }
        167 => {
            l.v211 = ((l.v204.wrapping_add(8_i64)) as f64);
            l.v208 = ((l.v219 as i64).wrapping_add(0_i64));
            l.v207 = (l.v220 as f32);
            return Some(178);
        }
        168 => {
            l.v207 = (l.v220 as f32);
            return Some(if ((l.v205 as i64) == 3_i64) { 169 } else { 170 });
        }
        169 => {
            l.v211 = ((l.v204.wrapping_add(8_i64)) as f64);
            l.v208 = ((l.v219 as i64).wrapping_add(0_i64));
            return Some(177);
        }
        170 => {
            l.v6 = ((if ((l.v205 as i64) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v208 = ((l.v219 as i64).wrapping_add(0_i64));
            l.v209 = 2143289344_i64;
            return Some(if (!((l.v6 as i64) != 0_i64)) { 171 } else { 173 });
        }
        171 => {
            return Some(181);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v210 = ((l.v204.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v204.wrapping_add(8_i64)) != 0_i64) { 174 } else { 175 });
        }
        174 => {
            l.v211 = ((l.v210 as i64) as f64);
            return Some(176);
        }
        175 => {
            l.v212 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v210 as i64), 0_i64]), 0_i64]) as i128);
            l.v211 = (((_mm_unpackhi_pd(&[(l.v212 as i64), (l.v212 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v212 as i64).wrapping_add(0_i64)))) as f64);
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v209 = (((l.v209 as u32) as i64) | (0_i64.wrapping_shl(32)));
            let _ = (l.v209, (l.v211 as i64));
            return Some(180);
        }
        179 => {
            l.v208 = ((l.v219 as i64).wrapping_add(0_i64));
            l.v206 = (l.n as i128);
            l.v209 = 2143289344_i64;
            l.v207 = (l.v220 as f32);
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            let _ = ((l.v213 as i64), (_mm_shuffle_ps(&[(l.v206 as i64), (l.v206 as i64), 85_i64]).wrapping_add(0_i64)));
            return Some(if ((l.v173 as i64) != 0_i64) { 182 } else { 183 });
        }
        182 => {
            let _ = sub_9ca3f0(&[l.v236, l.v221, l.v174, (l.v175 as i64), 0_i64, 0_i64, ((l.v206 as i64).wrapping_add(0_i64)), (l.v213 as i64), l.s2, (l.v207 as i64), l.v209, 0_i64, 0_i64, 1_i64]);
            return Some(184);
        }
        183 => {
            let _ = sub_9c9e10(&[l.v236, l.v221, l.v174, (l.v175 as i64), 0_i64, (l.v206 as i64), (l.v213 as i64), _mm_cvtsi32_si128(&[(l.s2.wrapping_add(0_i64))]), (l.v207 as i64), l.v209, 0_i64, 0_i64]);
            return Some(184);
        }
        184 => {
            return Some(if (l.v236 == 1_i64) { 185 } else { 189 });
        }
        185 => {
            l.v214 = (_mm_loadl_epi64(&[(l.v236.wrapping_add(4_i64))]) as i128);
            l.v215 = l.v208;
            l.v216 = (l.v208.wrapping_add(55536_i64));
            return Some(if (l.v216 == (l.v215.wrapping_add(6940_i64))) { 186 } else { 187 });
        }
        186 => {
            l.v219 = ((l.v214 as i64) as i128);
            let _ = sub_18d350(&[(l.v215.wrapping_add(6940_i64))]);
            let _ = (((l.v214 as i64).wrapping_add(0_i64)), (_mm_load_si128(&[(l.v219 as i64)]).wrapping_add(0_i64)));
            return Some(187);
        }
        187 => {
            l.v217 = (l.v215.wrapping_add(6941_i64));
            l.v218 = (5_i64.wrapping_mul(l.v216));
            let _ = ((l.v217.wrapping_add(((8_i64.wrapping_mul(l.v218)).wrapping_add(16_i64)))), (l.v229 as i64));
            let _ = ((l.v217.wrapping_add((8_i64.wrapping_mul(l.v218)))), _mm_loadu_si128(&[l.v228]));
            let _ = ((l.v217.wrapping_add(((8_i64.wrapping_mul(l.v218)).wrapping_add(24_i64)))), (l.v65 as i64));
            let _ = ((l.v217.wrapping_add(((8_i64.wrapping_mul(l.v218)).wrapping_add(28_i64)))), ((l.v214 as i64).wrapping_add(0_i64)));
            let _ = ((l.v215.wrapping_add(6942_i64)), (l.v216.wrapping_add(1_i64)));
            return None;
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(if ((l.v228.wrapping_add(0_i64)) != 0_i64) { 191 } else { 192 });
        }
        191 => {
            let _ = free(&[(l.v228.wrapping_add(1_i64))]);
            return Some(192);
        }
        192 => {
            return None;
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(if ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42672_i64)) != 0_i64) { 195 } else { 200 });
        }
        195 => {
            l.v62 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42676_i64)) as i32);
            return Some(if ((l.v4.wrapping_add(4_i64)) == (l.v62 as i64)) { 196 } else { 197 });
        }
        196 => {
            let _ = ({ let _ = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(25504_i64)); ({ let _ = 11_i64; ({ let _ = 0_i64; 16_i64 }) }) });
            return Some(197);
        }
        197 => {
            return Some(if (((((l.n.wrapping_add(0_i64)) as u32) as i64) == 1_i64) && ((l.v4.wrapping_add(3_i64)) == (l.v62 as i64))) { 198 } else { 199 });
        }
        198 => {
            let _ = ({ let _ = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(25504_i64)); ({ let _ = 14_i64; ({ let _ = 0_i64; 15_i64 }) }) });
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part5(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return None;
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(if ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(50988_i64)) != 0_i64) { 203 } else { 217 });
        }
        203 => {
            l.v58 = (l.v4.wrapping_add(1_i64));
            l.v59 = (l.v4.wrapping_add(2_i64));
            return Some(if ((l.v58 < 0_i64) || (({ l.v60 = ((l.v58.wrapping_add(1_i64)) as u32); (l.v60 as i64) }) > 63_i64)) { 204 } else { 205 });
        }
        204 => {
            l.v61 = (0_i64 as u8);
            return Some(206);
        }
        205 => {
            l.v61 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(((l.v60 as i64).wrapping_add(49016_i64)))) as u8);
            return Some(206);
        }
        206 => {
            l.v137 = ((if (l.v59 < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v138 = ((l.v59.wrapping_add(1_i64)) as u32);
            return Some(if ((!((l.v137 as i64) != 0_i64)) && ((l.v138 as i64) < 64_i64)) { 207 } else { 216 });
        }
        207 => {
            l.v139 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(((l.v138 as i64).wrapping_add(49016_i64)))) as u8);
            return Some(if ((l.v139 as i64) != 2_i64) { 208 } else { 215 });
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(if ((((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(52534_i64)) & (l.v61 as i64)) != 1_i64) || (((l.v139 as i64) & 1_i64) != 0_i64)) { 210 } else { 212 });
        }
        210 => {
            return None;
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            let _ = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(52534_i64)), 0_i64);
            return None;
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(221);
        }
        217 => {
            l.v139 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(49016_i64)) as u8);
            l.v61 = ((l.v139 as i64) as u8);
            return Some(if ((l.v139 as i64) != 2_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(209);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(if ((((l.v61 as i64) & 1_i64) != 0_i64) && ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(52534_i64)) != 0_i64)) { 222 } else { 224 });
        }
        222 => {
            return Some(213);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return None;
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) { 227 } else { 229 });
        }
        227 => {
            return None;
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v30 = -1_i64;
            return Some(if ((l.v4.wrapping_add(1_i64)) != 0_i64) { 230 } else { 233 });
        }
        230 => {
            l.v31 = (0_i64 as i32);
            return Some(if ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(6384_i64)) == 1_i64) { 231 } else { 232 });
        }
        231 => {
            l.v31 = ((((l.v4.wrapping_add(2_i64)) | ((l.v4.wrapping_add(2_i64)).wrapping_shr((31_i64 as u32)))).wrapping_add(1_i64)) as i32);
            return Some(232);
        }
        232 => {
            l.v30 = ((l.v31 as i64).wrapping_sub(1_i64));
            return Some(233);
        }
        233 => {
            l.v32 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26096_i64));
            let _ = ((l.v225.wrapping_add(0_i64)), l.v30);
            return Some(if ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42672_i64)) != 1_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(274);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v33 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42656_i64));
            l.v34 = (4616_i64.wrapping_mul((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42664_i64))));
            return Some(237);
        }
        237 => {
            return Some(if (l.v34 == 0_i64) { 238 } else { 240 });
        }
        238 => {
            return Some(274);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part6(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let COERCE_VOID_ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4f710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v34 = (l.v34 as i64).wrapping_sub(4616_i64);
            l.v6 = ((if ((l.v33.wrapping_add(4528_i64)) == (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v33 = (l.v33 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v6 as i64) != 0_i64)) { 237 } else { 241 });
        }
        241 => {
            return Some(if (l.v30 >= 0_i64) { 242 } else { 273 });
        }
        242 => {
            let _ = ((l.v226.wrapping_add(0_i64)), l.v225);
            let _ = ((l.v226.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v236, 0_i64, l.v226]);
            l.v35 = l.v236;
            l.v36 = l.ptr;
            l.v37 = l.v238;
            l.v38 = sub_a4a440(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26120_i64)), l.ptr, l.v238]);
            l.v220 = l.v35;
            l.v221 = l.v36;
            return Some(if (l.v38 != 0_i64) { 243 } else { 247 });
        }
        243 => {
            l.v39 = (l.v38 as u64);
            l.v40 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26232_i64)) as u64);
            return Some(if (l.v38 >= (l.v40 as i64)) { 244 } else { 246 });
        }
        244 => {
            return Some(73);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v41 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v39 as i64)))));
            return Some(271);
        }
        247 => {
            l.v41 = sub_a4f710(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26096_i64)), l.v36, l.v37]);
            return Some(if (l.v41 == 0_i64) { 248 } else { 270 });
        }
        248 => {
            l.v181 = 0_i64;
            return Some(249);
        }
        249 => {
            let _ = ((l.v226.wrapping_add(0_i64)), l.v225);
            let _ = ((l.v226.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v236, 0_i64, l.v226]);
            l.v195 = l.v236;
            l.v196 = l.ptr;
            l.v197 = l.v238;
            l.v198 = sub_a4a440(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26120_i64)), l.ptr, l.v238]);
            return Some(if (l.v198 != 0_i64) { 250 } else { 254 });
        }
        250 => {
            l.v39 = (l.v198 as u64);
            l.v40 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26232_i64)) as u64);
            return Some(if (l.v198 >= (l.v40 as i64)) { 251 } else { 253 });
        }
        251 => {
            return Some(73);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v199 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v39 as i64)))));
            l.v200 = l.v221;
            return Some(265);
        }
        254 => {
            l.v199 = sub_a4f710(&[l.v32, l.v196, l.v197]);
            l.v200 = l.v221;
            return Some(if (l.v199 == 0_i64) { 255 } else { 264 });
        }
        255 => {
            l.v185 = 0_i64;
            let _ = (l.n, (l.v184 as i64));
            return Some(if (l.v195 == 0_i64) { 256 } else { 261 });
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(if (l.v220 != ((0.0_f64).to_bits() as i64)) { 258 } else { 259 });
        }
        258 => {
            let _ = free(&[l.v200]);
            l.v184 = (l.n as f64);
            return Some(259);
        }
        259 => {
            return Some(288);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            let _ = free(&[l.v196]);
            l.v184 = (l.n as f64);
            return Some(257);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v184 = (sub_a32e70(&[l.v199]) as f64);
            l.v185 = 1_i64;
            let _ = (l.n, (l.v184 as i64));
            return Some(if (l.v195 == 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(257);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(262);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            let _ = ((l.s2.wrapping_add(0_i64)), COERCE_VOID_(&[sub_a32e70(&[l.v41])]));
            l.v181 = 1_i64;
            return Some(249);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v140 = sub_a4a440(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26120_i64)), 0_i64, 3_i64]);
            return Some(if (l.v140 != 0_i64) { 275 } else { 279 });
        }
        275 => {
            l.v39 = (l.v140 as u64);
            l.v40 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26232_i64)) as u64);
            return Some(if (l.v140 >= (l.v40 as i64)) { 276 } else { 278 });
        }
        276 => {
            return Some(73);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v141 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v39 as i64)))));
            return Some(300);
        }
        279 => {
            l.v141 = sub_a4f710(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26096_i64)), 0_i64, 3_i64]);
            return Some(if (l.v141 == 0_i64) { 280 } else { 299 });
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part7(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let COERCE_VOID_ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let asin = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_612930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_732390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4f710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1bdd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v181 = 0_i64;
            return Some(281);
        }
        281 => {
            l.v182 = sub_a4a440(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26120_i64)), 0_i64, 6_i64]);
            return Some(if (l.v182 != 0_i64) { 282 } else { 286 });
        }
        282 => {
            l.v39 = (l.v182 as u64);
            l.v40 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26232_i64)) as u64);
            return Some(if (l.v182 >= (l.v40 as i64)) { 283 } else { 285 });
        }
        283 => {
            return Some(73);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v183 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v39 as i64)))));
            return Some(297);
        }
        286 => {
            l.v183 = sub_a4f710(&[l.v32, 0_i64, 6_i64]);
            return Some(if (l.v183 == 0_i64) { 287 } else { 296 });
        }
        287 => {
            l.v185 = 0_i64;
            return Some(288);
        }
        288 => {
            l.v186 = ((l.v219 as i64).wrapping_add(0_i64));
            return Some(if (l.v181 == 1_i64) { 289 } else { 290 });
        }
        289 => {
            l.v187 = (l.s2 as f32);
            let _ = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(6316_i64)), (l.v187 as i64));
            return Some(290);
        }
        290 => {
            return Some(if (l.v185 == 1_i64) { 291 } else { 294 });
        }
        291 => {
            l.v188 = ((l.v184 as i64) as f32);
            return Some(if ((l.v186.wrapping_add(6328_i64)) != (l.v188 as i64)) { 292 } else { 293 });
        }
        292 => {
            let _ = ((l.v186.wrapping_add(6328_i64)), (l.v188 as i64));
            let _ = ((l.v186.wrapping_add(6332_i64)), (l.v188 as i64));
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return None;
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v184 = (sub_a32e70(&[l.v183]) as f64);
            l.v185 = 1_i64;
            return Some(288);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            let _ = ((l.s2.wrapping_add(0_i64)), COERCE_VOID_(&[sub_a32e70(&[l.v141])]));
            l.v181 = 1_i64;
            return Some(281);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) { 303 } else { 305 });
        }
        303 => {
            return None;
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v42 = ((l.v4.wrapping_add(72_i64)) as u64);
            return Some(if ((l.v42 as i64) >= 4_i64) { 306 } else { 308 });
        }
        306 => {
            l.v230 = (0_i64 as i32);
            return None;
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v43 = (l.v4.wrapping_add(8_i64));
            l.v44 = malloc(&[7_i64]);
            return Some(if (l.v44 == 0_i64) { 309 } else { 311 });
        }
        309 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(369);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v47 = (88_i64.wrapping_mul((l.v42 as i64)));
            l.v48 = ((0_i64.wrapping_add(((22_i64.wrapping_mul((l.v42 as i64))).wrapping_add(18_i64)))) as i32);
            l.v49 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(48_i64));
            let _ = ((l.v44.wrapping_add(3_i64)), 811560553_i64);
            let _ = (l.v44, 1767993959_i64);
            let _ = ((l.v240.wrapping_add(0_i64)), 7_i64);
            let _ = ((l.v240.wrapping_add(1_i64)), l.v44);
            let _ = ((l.v240.wrapping_add(2_i64)), 7_i64);
            l.v241 = -1_i64;
            l.v346 = (-1_i64 as i8);
            l.v254 = (0_i64 as i32);
            l.v242 = -1_i64;
            l.v255 = (0_i64 as i32);
            l.v243 = -1_i64;
            l.v256 = (0_i64 as i32);
            l.v257 = (1_i64 as i32);
            let _ = (((l.v45 as i64).wrapping_add(0_i64)), (((((l.v48 as i64) as u64) >> 8) as u8) as i64));
            let _ = (((l.v46 as i64).wrapping_add(0_i64)), (((((l.v48 as i64) as u64) >> 16) as u8) as i64));
            let _ = _mm_storel_ps(&[l.v258, _mm_div_ps(&[_mm_unpacklo_ps(&[(l.v46 as i64), (l.v45 as i64)]), 0_i64])]);
            l.v259 = (({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v48 as i64).wrapping_div(_d) } }) as f32);
            l.v260 = (0_i64 as i32);
            l.v261 = (0_i64 as i32);
            l.v336 = 0_i64;
            l.v244 = -1_i64;
            l.v262 = (0_i64 as i32);
            l.v263 = (0_i64 as i32);
            l.v264 = (0_i64 as i32);
            l.v331 = 0_i64;
            l.v245 = -1_i64;
            l.v265 = (0_i64 as i32);
            l.v347 = (-1_i64 as i8);
            l.v266 = (0_i64 as i32);
            l.v267 = (0_i64 as i32);
            l.v326 = (-1_i64 as i8);
            l.v268 = (0_i64 as i32);
            l.v269 = (0_i64 as i32);
            l.v337 = (0_i64 as i32);
            l.v270 = (0_i64 as i32);
            l.v333 = (-1_i64 as i32);
            l.v271 = (0_i64 as i32);
            l.v272 = (0_i64 as i32);
            l.v273 = (0_i64 as i32);
            l.v274 = (0_i64 as i32);
            l.v275 = (0_i64 as i32);
            l.v246 = -1_i64;
            l.v247 = -1_i64;
            l.v338 = (0_i64 as i8);
            l.v248 = -1_i64;
            l.v276 = (0_i64 as i32);
            l.v277 = (0_i64 as i32);
            l.v278 = (0_i64 as i32);
            l.v279 = (0_i64 as i32);
            l.v280 = (0_i64 as i32);
            l.v281 = (0_i64 as i32);
            l.v282 = (0_i64 as i32);
            l.v283 = (0_i64 as i32);
            l.v284 = (0_i64 as i32);
            l.v285 = (0_i64 as i32);
            l.v286 = (0_i64 as i32);
            l.v339 = (0_i64 as i32);
            l.v340 = (0_i64 as i8);
            l.v236 = 0_i64;
            l.v327 = (-1_i64 as i8);
            l.v238 = 0_i64;
            l.v328 = (-1_i64 as i8);
            l.v329 = (-1_i64 as i8);
            l.v330 = (-1_i64 as i8);
            l.v287 = (0_i64 as i32);
            l.v288 = (0_i64 as i32);
            l.v289 = (0_i64 as i32);
            l.v290 = (0_i64 as i32);
            l.v291 = (0_i64 as i32);
            l.v292 = (0_i64 as i32);
            l.v293 = (0_i64 as i32);
            l.v344 = 144680345676153346_i64;
            l.v294 = (0_i64 as i32);
            l.v295 = (0_i64 as i32);
            l.v296 = (0_i64 as i32);
            l.v297 = (0_i64 as i32);
            l.v345 = (-65022_i64 as i32);
            l.v298 = (0_i64 as i32);
            l.v249 = -1_i64;
            l.v299 = (0_i64 as i32);
            l.v239 = 0_i64;
            l.v300 = (0_i64 as i32);
            let _ = (l.v341, 0_i64);
            l.v301 = (((((l.v301 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v252 = -1_i64;
            let _ = ((l.v341.wrapping_add(16_i64)), 0_i64);
            l.v253 = -1_i64;
            l.v302 = (0_i64 as i32);
            l.v303 = (0_i64 as i32);
            l.v342 = (0_i64 as i32);
            l.v348 = (-1_i64 as i8);
            l.v304 = (0_i64 as i32);
            l.v305 = (0_i64 as i32);
            l.v306 = (0_i64 as i32);
            l.v307 = (0_i64 as i32);
            l.v308 = (0_i64 as i32);
            l.v309 = (0_i64 as i32);
            l.v310 = (0_i64 as i32);
            l.v332 = 0_i64;
            l.v311 = (0_i64 as i32);
            l.v312 = (0_i64 as i32);
            l.v313 = (0_i64 as i32);
            l.v314 = (0_i64 as i32);
            l.v315 = (0_i64 as i32);
            l.v316 = (0_i64 as i32);
            l.v317 = (0_i64 as i32);
            l.v318 = (0_i64 as i32);
            l.v319 = (0_i64 as i32);
            l.v334 = 0_i64;
            l.v335 = (0_i64 as i32);
            l.v320 = (0_i64 as i32);
            l.v321 = (0_i64 as i32);
            l.v323 = (0_i64 as i32);
            l.v325 = (0_i64 as i32);
            let _ = memset(&[l.v343, 0_i64, 0_i64]);
            l.v50 = ((l.v4.wrapping_add(3_i64)) as f64);
            l.v51 = ((l.v4.wrapping_add(6_i64)) as f64);
            l.v52 = ((l.v4.wrapping_add(7_i64)) as f64);
            return Some(if ((0_i64.wrapping_add((l.v47.wrapping_add(80_i64)))) != 0_i64) { 312 } else { 316 });
        }
        312 => {
            let _ = ((l.n.wrapping_add(0_i64)), (l.v4.wrapping_add(5_i64)));
            l.v224 = ((l.v4.wrapping_add(8_i64)) as f64);
            let _ = (l.v220, sqrt(&[(((l.v52 as i64).wrapping_mul((l.v52 as i64))).wrapping_add(((l.v51 as i64).wrapping_mul((l.v51 as i64)))))]));
            let _ = ((l.s2.wrapping_add(0_i64)), (l.v50 as i64));
            let _ = (l.v221, (l.v51 as i64));
            l.v53 = (asin(&[({ let _d = l.v220; if _d == 0 { 0_i64 } else { (l.v51 as i64).wrapping_div(_d) } })]) as f64);
            let _ = (((l.v54 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v55 = ((_mm_cmpgt_sd(&[(l.v224 as i64), (l.v54 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v56 as i64), (((!(l.v55 as i64)) & (((l.v53 as i64).wrapping_add(((-1.570796326794897_f64).to_bits() as i64))).wrapping_neg())) | (((l.v53 as i64).wrapping_add(((-1.570796326794897_f64).to_bits() as i64))) & (l.v55 as i64))));
            l.v50 = ((l.s2.wrapping_add(((l.v221.wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((-1.0_f64).to_bits() as i64))))) as f64);
            return Some(if (((l.v224 as i64) == ((0.0_f64).to_bits() as i64)) || ((l.v224 as i64) == ((3.141592653589793_f64).to_bits() as i64))) { 313 } else { 314 });
        }
        313 => {
            l.v323 = (1_i64 as i32);
            l.v324 = ((l.v56 as i64) as f32);
            l.v51 = (((2.0_f64).to_bits() as i64) as f64);
            l.v52 = (l.n as f64);
            l.v57 = (l.v220 as f64);
            return Some(315);
        }
        314 => {
            l.v321 = (1_i64 as i32);
            l.v322 = ((l.v56 as i64) as f32);
            l.v51 = (((2.0_f64).to_bits() as i64) as f64);
            l.v52 = (l.v220 as f64);
            l.v57 = (l.n as f64);
            return Some(315);
        }
        315 => {
            return Some(317);
        }
        316 => {
            l.v57 = ((l.v4.wrapping_add(5_i64)) as f64);
            return Some(317);
        }
        317 => {
            l.v192 = ((l.v4.wrapping_add(2_i64)) as f64);
            l.v193 = ((l.v4.wrapping_add(4_i64)) as f64);
            let _ = ((l.v192 as i64), (l.v192 as i64));
            l.v194 = ((l.v50 as i64) as f32);
            let _ = ((l.v193 as i64), (l.v193 as i64));
            let _ = ((l.v57 as i64), (l.v57 as i64));
            let _ = ((l.v51 as i64), (l.v51 as i64));
            let _ = ((l.v52 as i64), (l.v52 as i64));
            let _ = sub_c1bdd0(&[l.v226, l.v49, 0_i64, l.v236, (l.v192 as i64), (l.v194 as i64), (l.v193 as i64), (l.v57 as i64), (l.v51 as i64), (l.v52 as i64)]);
            l.v97 = (l.v226.wrapping_add(0_i64));
            return Some(if ((l.v226.wrapping_add(0_i64)) == -1_i64) { 318 } else { 324 });
        }
        318 => {
            l.v232 = ((l.v226.wrapping_add(2_i64)) as i32);
            l.v231 = (l.v226.wrapping_add(1_i64));
            l.v230 = (1_i64 as i32);
            let _ = sub_612930(&[l.v236, l.v95, l.v93, l.v94, l.v96]);
            let _ = sub_732390(&[(l.v349 as i64), (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57088_i64)), l.v43, l.v231]);
            return Some(if ((l.v349 as i64) != 1_i64) { 319 } else { 321 });
        }
        319 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part8(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c17e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v167 = (l.v350 as i64);
            return Some(322);
        }
        322 => {
            let _ = sub_c17e20(&[l.v49, l.v167]);
            return None;
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v230 = (0_i64 as i32);
            return Some(325);
        }
        325 => {
            let _ = sub_612930(&[l.v236, l.v95, l.v93, l.v94, l.v96]);
            return Some(if (l.v97 != 0_i64) { 326 } else { 328 });
        }
        326 => {
            l.v29 = (l.v226.wrapping_add(1_i64));
            return Some(327);
        }
        327 => {
            let _ = free(&[l.v29]);
            return Some(328);
        }
        328 => {
            return None;
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v72 = l.v19;
            l.v73 = ((l.v219 as i64).wrapping_add(0_i64));
            l.v74 = (sub_5891a0(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57120_i64)), (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57128_i64)), l.v19]) as u64);
            l.v76 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57088_i64));
            l.v77 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57096_i64));
            l.v78 = (_mm_cvtsi32_si128(&[((l.v74 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v79 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v78 as i64), (l.v78 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v80 = 0_i64;
            return Some(331);
        }
        331 => {
            return Some(if (2_i64 != 0_i64) { 332 } else { 352 });
        }
        332 => {
            l.v81 = ((l.v77 & (l.v74 as i64)) as u64);
            l.v82 = (_mm_loadu_si128(&[(l.v76.wrapping_add((l.v81 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v82 as i64), (l.v79 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(347);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v77 & ((l.v81 as i64).wrapping_add(0_i64))));
            l.v84 = (-3_i64.wrapping_mul(0_i64));
            return Some(if (l.v72 == (l.v76.wrapping_sub(((24_i64.wrapping_mul(0_i64)).wrapping_sub(24_i64))))) { 337 } else { 345 });
        }
        337 => {
            l.v123 = (8_i64.wrapping_mul(0_i64));
            l.v124 = ((-6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v123)).wrapping_shr((3_i64 as u32))))) as u64);
            l.v125 = (l.v77 & ((l.v124 as i64).wrapping_sub(16_i64)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(l.v76.wrapping_sub((6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v123)).wrapping_shr((3_i64 as u32)))))))]); -1_i64 })])]));
            let _ = _BitScanReverse(&[l.v123, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v76.wrapping_add(l.v125))]), -1_i64])])]);
            let _ = (0_i64, 65536_i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v128 = (128_i64 as i8);
            return Some(if (((l.v123 ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 338 } else { 339 });
        }
        338 => {
            let _ = ((0_i64.wrapping_add(3569_i64)).wrapping_add(0_i64));
            l.v128 = (-1_i64 as i8);
            return Some(339);
        }
        339 => {
            let _ = ((l.v76.wrapping_add((l.v124 as i64))), (l.v128 as i64));
            let _ = ((l.v76.wrapping_add((l.v125.wrapping_add(16_i64)))), (l.v128 as i64));
            let _ = ((((l.v73.wrapping_add(3569_i64)).wrapping_add(1_i64)).wrapping_neg()).wrapping_neg());
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.v73.wrapping_add(3_i64))]), 0_i64])]) != 65535_i64) { 340 } else { 343 });
        }
        340 => {
            l.v129 = (l.v76.wrapping_add((8_i64.wrapping_mul(l.v84))));
            l.ptr = (((((l.ptr as i64) >> 32) << 32) | (((l.v129.wrapping_sub(8_i64)) as u32) as i64)));
            l.v236 = (l.v129.wrapping_sub(16_i64));
            let _ = sub_c17e20(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(48_i64)), l.v236]);
            return Some(if ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(6525_i64)) == 1_i64) { 341 } else { 342 });
        }
        341 => {
            let _ = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(6522_i64)), 1_i64);
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return None;
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v85 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v85 = ((((((l.v85 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v85 as i64));
            return Some(if ((l.v85 as i64) != 0_i64) { 336 } else { 346 });
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v82 as i64), -1_i64])]) == 0_i64) { 348 } else { 350 });
        }
        348 => {
            l.v74 = ((l.v80.wrapping_add(((l.v81 as i64).wrapping_add(16_i64)))) as u64);
            l.v80 = (l.v80 as i64).wrapping_add(16_i64);
            l.v73 = ((l.v219 as i64).wrapping_add(0_i64));
            return Some(331);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return None;
        }
        351 => {
            return Some(331);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) { 354 } else { 356 });
        }
        354 => {
            return None;
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v43 = (l.v4.wrapping_add(1_i64));
            l.v86 = (l.v4.wrapping_add(2_i64));
            l.v49 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(48_i64));
            return Some(if (l.v86 != 0_i64) { 357 } else { 364 });
        }
        357 => {
            return Some(if ((l.v86.wrapping_add(1192_i64)) != 2_i64) { 358 } else { 360 });
        }
        358 => {
            return None;
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part9(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60cae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_732390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c17e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c1bdd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c6c560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = sub_60cae0(&[l.v236, l.v86]);
            let _ = ((l.v341.wrapping_add(11_i64)), 1_i64);
            l.v87 = ((l.v86.wrapping_add(1200_i64)) as f64);
            let _ = ((l.v87 as i64), (l.v87 as i64));
            l.v88 = ((l.v86.wrapping_add(1208_i64)) as f32);
            l.v89 = ((l.v86.wrapping_add(1216_i64)) as f64);
            let _ = ((l.v89 as i64), (l.v89 as i64));
            l.v90 = ((l.v86.wrapping_add(1224_i64)) as f64);
            let _ = ((l.v90 as i64), (l.v90 as i64));
            l.v91 = ((l.v86.wrapping_add(1232_i64)) as f64);
            let _ = ((l.v91 as i64), (l.v91 as i64));
            l.v92 = ((l.v86.wrapping_add(1240_i64)) as f64);
            let _ = ((l.v92 as i64), (l.v92 as i64));
            let _ = sub_c1bdd0(&[l.v226, l.v49, ({ let _ = (((l.v86.wrapping_add(1252_i64)).wrapping_shl((40_i64 as u32))).wrapping_add((((l.v86.wrapping_add(1248_i64)).wrapping_shl((8_i64 as u32))).wrapping_add(1_i64)))); ({ let _ = l.v236; ({ let _ = (l.v87 as i64); ({ let _ = (l.v88 as i64); ({ let _ = (l.v89 as i64); ({ let _ = (l.v90 as i64); ({ let _ = (l.v91 as i64); (l.v92 as i64) }) }) }) }) }) }) })]);
            l.v97 = (l.v226.wrapping_add(0_i64));
            return Some(if ((l.v226.wrapping_add(0_i64)) != -1_i64) { 361 } else { 363 });
        }
        361 => {
            return Some(325);
        }
        362 => {
            return Some(363);
        }
        363 => {
            l.v234 = ((l.v226.wrapping_add(2_i64)) as i32);
            l.v233 = (l.v226.wrapping_add(1_i64));
            return Some(372);
        }
        364 => {
            l.v159 = (l.v4.wrapping_add(3_i64));
            return Some(if (l.v159 == 0_i64) { 365 } else { 367 });
        }
        365 => {
            return None;
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v160 = malloc(&[3_i64]);
            return Some(if (l.v160 == 0_i64) { 368 } else { 371 });
        }
        368 => {
            return Some(369);
        }
        369 => {
            let _ = sub_16c973(&[1_i64, 3_i64]);
            return Some(370);
        }
        370 => {
            let _ = sub_16cbb7(&[l.v43, l.v3, 0_i64]);
            return Some(371);
        }
        371 => {
            l.v161 = l.v160;
            let _ = ((l.v160.wrapping_add(2_i64)), 98_i64);
            let _ = (l.v160, 27751_i64);
            l.v236 = l.v159;
            l.ptr = 0_i64;
            let _ = sub_30d440(&[l.v226, 0_i64, l.v236]);
            let _ = qmemcpy(&[l.v240, l.v226, 0_i64]);
            l.v241 = -1_i64;
            l.v346 = (-1_i64 as i8);
            l.v254 = (0_i64 as i32);
            l.v242 = -1_i64;
            l.v255 = (0_i64 as i32);
            l.v243 = -1_i64;
            l.v256 = (0_i64 as i32);
            l.v257 = (0_i64 as i32);
            l.v260 = (0_i64 as i32);
            l.v261 = (0_i64 as i32);
            l.v336 = 1_i64;
            l.v244 = -1_i64;
            l.v262 = (0_i64 as i32);
            l.v263 = (0_i64 as i32);
            l.v264 = (0_i64 as i32);
            l.v331 = 0_i64;
            l.v245 = -1_i64;
            l.v265 = (0_i64 as i32);
            l.v347 = (-1_i64 as i8);
            l.v266 = (0_i64 as i32);
            l.v267 = (0_i64 as i32);
            l.v326 = (-1_i64 as i8);
            l.v268 = (0_i64 as i32);
            l.v269 = (0_i64 as i32);
            l.v337 = (0_i64 as i32);
            l.v270 = (0_i64 as i32);
            l.v333 = (-1_i64 as i32);
            l.v271 = (0_i64 as i32);
            l.v272 = (0_i64 as i32);
            l.v273 = (0_i64 as i32);
            l.v274 = (0_i64 as i32);
            l.v275 = (0_i64 as i32);
            l.v246 = -1_i64;
            l.v247 = -1_i64;
            l.v338 = (0_i64 as i8);
            l.v248 = -1_i64;
            l.v276 = (0_i64 as i32);
            l.v277 = (0_i64 as i32);
            l.v278 = (0_i64 as i32);
            l.v279 = (0_i64 as i32);
            l.v280 = (0_i64 as i32);
            l.v281 = (0_i64 as i32);
            l.v282 = (0_i64 as i32);
            l.v283 = (0_i64 as i32);
            l.v284 = (0_i64 as i32);
            l.v285 = (0_i64 as i32);
            l.v286 = (0_i64 as i32);
            l.v339 = (0_i64 as i32);
            l.v340 = (0_i64 as i8);
            l.v236 = 0_i64;
            l.v327 = (-1_i64 as i8);
            l.v238 = 0_i64;
            l.v328 = (-1_i64 as i8);
            l.v329 = (-1_i64 as i8);
            l.v330 = (-1_i64 as i8);
            l.v287 = (0_i64 as i32);
            l.v288 = (0_i64 as i32);
            l.v289 = (0_i64 as i32);
            l.v290 = (0_i64 as i32);
            l.v291 = (0_i64 as i32);
            l.v292 = (0_i64 as i32);
            l.v293 = (0_i64 as i32);
            l.v344 = 144680345676153346_i64;
            l.v294 = (0_i64 as i32);
            l.v295 = (0_i64 as i32);
            l.v296 = (0_i64 as i32);
            l.v297 = (0_i64 as i32);
            l.v345 = (-254_i64 as i32);
            let _ = (l.v341, 0_i64);
            let _ = ((l.v341.wrapping_add(8_i64)), 1_i64);
            l.v298 = (0_i64 as i32);
            let _ = ((l.v341.wrapping_add(9_i64)), 0_i64);
            l.v249 = 3_i64;
            l.v250 = l.v161;
            l.v251 = 3_i64;
            l.v299 = (0_i64 as i32);
            l.v239 = 0_i64;
            l.v300 = (0_i64 as i32);
            l.v301 = 4575657221408423937_i64;
            l.v252 = -1_i64;
            l.v253 = -1_i64;
            l.v302 = (0_i64 as i32);
            l.v303 = (0_i64 as i32);
            l.v342 = (0_i64 as i32);
            l.v348 = (-1_i64 as i8);
            l.v304 = (0_i64 as i32);
            l.v305 = (0_i64 as i32);
            l.v306 = (0_i64 as i32);
            l.v307 = (0_i64 as i32);
            l.v308 = (0_i64 as i32);
            l.v309 = (0_i64 as i32);
            l.v310 = (0_i64 as i32);
            l.v332 = 0_i64;
            l.v311 = (0_i64 as i32);
            l.v312 = (0_i64 as i32);
            l.v313 = (0_i64 as i32);
            l.v314 = (0_i64 as i32);
            l.v315 = (0_i64 as i32);
            l.v316 = (0_i64 as i32);
            l.v317 = (0_i64 as i32);
            l.v318 = (0_i64 as i32);
            l.v319 = (0_i64 as i32);
            l.v334 = 0_i64;
            l.v335 = (0_i64 as i32);
            l.v320 = (0_i64 as i32);
            l.v321 = (0_i64 as i32);
            l.v323 = (0_i64 as i32);
            l.v325 = (0_i64 as i32);
            let _ = memset(&[l.v343, 0_i64, 0_i64]);
            l.v162 = ((l.v159.wrapping_add(3_i64)) as f64);
            l.v163 = ((l.v159.wrapping_add(4_i64)) as f64);
            let _ = ((l.v162 as i64), (l.v162 as i64));
            let _ = ((l.v163 as i64), (l.v163 as i64));
            l.v164 = ((l.v159.wrapping_add(5_i64)) as f64);
            let _ = ((l.v164 as i64), (l.v164 as i64));
            l.v165 = ((l.v159.wrapping_add(7_i64)) as f32);
            let _ = ((l.v225.wrapping_add(1_i64)), (l.v165 as i64));
            let _ = ((((l.v225.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            l.v166 = ((l.v159.wrapping_add(6_i64)) as f32);
            let _ = ((((l.v226.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            let _ = sub_c6c560(&[l.v233, l.v49, l.v236, l.v225, l.v226, 0_i64, (l.v162 as i64), (l.v163 as i64), (l.v164 as i64), (l.v166 as i64)]);
            return Some(372);
        }
        372 => {
            let _ = sub_612930(&[l.v236, l.v95, l.v93, l.v94, l.v96]);
            let _ = sub_732390(&[l.v351, (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57040_i64)), l.v43, l.v233]);
            return Some(if ((l.v351.wrapping_add(0_i64)) == 0_i64) { 373 } else { 375 });
        }
        373 => {
            return None;
        }
        374 => {
            return Some(375);
        }
        375 => {
            l.v167 = (l.v352 as i64);
            return Some(322);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v109 = l.v19;
            l.v110 = ((l.v219 as i64).wrapping_add(0_i64));
            l.v111 = (sub_5891a0(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57072_i64)), (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57080_i64)), l.v19]) as u64);
            l.v113 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57040_i64));
            l.v114 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(57048_i64));
            l.v115 = (_mm_cvtsi32_si128(&[((l.v111 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v116 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v115 as i64), (l.v115 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v117 = 0_i64;
            return Some(378);
        }
        378 => {
            return Some(if (2_i64 != 0_i64) { 379 } else { 397 });
        }
        379 => {
            l.v118 = ((l.v114 & (l.v111 as i64)) as u64);
            l.v119 = (_mm_loadu_si128(&[(l.v113.wrapping_add((l.v118 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v119 as i64), (l.v116 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(392);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v114 & ((l.v118 as i64).wrapping_add(0_i64))));
            l.v121 = (-3_i64.wrapping_mul(0_i64));
            return Some(if (l.v109 == (l.v113.wrapping_sub(((24_i64.wrapping_mul(0_i64)).wrapping_sub(24_i64))))) { 384 } else { 390 });
        }
        384 => {
            l.v130 = (8_i64.wrapping_mul(0_i64));
            l.v131 = ((-6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v130)).wrapping_shr((3_i64 as u32))))) as u64);
            l.v132 = (l.v114 & ((l.v131 as i64).wrapping_sub(16_i64)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(l.v113.wrapping_sub((6148914691236517205_i64.wrapping_mul(((3_i64.wrapping_mul(l.v130)).wrapping_shr((3_i64 as u32)))))))]); -1_i64 })])]));
            let _ = _BitScanReverse(&[l.v130, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v113.wrapping_add(l.v132))]), -1_i64])])]);
            let _ = (0_i64, 65536_i64);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v135 = (128_i64 as i8);
            return Some(if (((l.v130 ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 385 } else { 386 });
        }
        385 => {
            let _ = ((0_i64.wrapping_add(3566_i64)).wrapping_add(0_i64));
            l.v135 = (-1_i64 as i8);
            return Some(386);
        }
        386 => {
            let _ = ((l.v113.wrapping_add((l.v131 as i64))), (l.v135 as i64));
            let _ = ((l.v113.wrapping_add((l.v132.wrapping_add(16_i64)))), (l.v135 as i64));
            let _ = ((((l.v110.wrapping_add(3566_i64)).wrapping_add(1_i64)).wrapping_neg()).wrapping_neg());
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.v110.wrapping_add(3_i64))]), 0_i64])]) != 65535_i64) { 387 } else { 388 });
        }
        387 => {
            l.v136 = (l.v113.wrapping_add((8_i64.wrapping_mul(l.v121))));
            l.ptr = (((((l.ptr as i64) >> 32) << 32) | (((l.v136.wrapping_sub(8_i64)) as u32) as i64)));
            l.v236 = (l.v136.wrapping_sub(16_i64));
            let _ = sub_c17e20(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(48_i64)), l.v236]);
            return Some(388);
        }
        388 => {
            return None;
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v122 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v122 = ((((((l.v122 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v122 as i64));
            return Some(if ((l.v122 as i64) != 0_i64) { 383 } else { 391 });
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v119 as i64), -1_i64])]) == 0_i64) { 393 } else { 395 });
        }
        393 => {
            l.v111 = ((l.v117.wrapping_add(((l.v118 as i64).wrapping_add(16_i64)))) as u64);
            l.v117 = (l.v117 as i64).wrapping_add(16_i64);
            l.v110 = ((l.v219 as i64).wrapping_add(0_i64));
            return Some(378);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return None;
        }
        396 => {
            return Some(378);
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(if ((0_i64.wrapping_add(((l.v219 as i64).wrapping_add(0_i64)))) == -1_i64) { 399 } else { 401 });
        }
        399 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0x846980 | source=crates/kr-app/src/play/simev.rs:93 | blocks=400..439
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_846980_part10(l: &mut Locals846980, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18aac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c7c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9ca3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(if ((l.v4.wrapping_add(72_i64)) == 0_i64) { 402 } else { 425 });
        }
        402 => {
            let _ = ((l.s2.wrapping_add(0_i64)), (0_i64.wrapping_add(((l.v219 as i64).wrapping_add(0_i64)))));
            l.v153 = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55560_i64)) as u64);
            return Some(if ((l.v153 as i64) == 0_i64) { 403 } else { 405 });
        }
        403 => {
            return None;
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v154 = l.v4;
            l.v155 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55552_i64));
            l.v156 = (l.v154.wrapping_add(4_i64));
            l.v157 = 0_i64;
            l.i = l.v155;
            return Some(406);
        }
        406 => {
            return Some(if ((l.i.wrapping_add(0_i64)) != l.v156) { 407 } else { 412 });
        }
        407 => {
            return Some(if ((l.v153 as i64) == 0_i64) { 409 } else { 411 });
        }
        408 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(406);
        }
        409 => {
            return None;
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(406);
        }
        412 => {
            let _ = sub_9c7c10(&[(l.s2.wrapping_add(0_i64)), ({ let _ = (l.i.wrapping_add(2_i64)); (l.i.wrapping_add(3_i64)) })]);
            return Some(if ((l.v157.wrapping_add(1_i64)) < (l.v153 as i64)) { 413 } else { 422 });
        }
        413 => {
            l.v189 = (l.i.wrapping_add(1_i64));
            l.v190 = ((l.v153 as i64).wrapping_sub((1_i64.wrapping_sub(l.v157))));
            l.v191 = (l.s2.wrapping_add(0_i64));
            return Some(414);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(if ((l.v189.wrapping_add(0_i64)) != l.v156) { 416 } else { 420 });
        }
        416 => {
            let _ = ((l.v155.wrapping_add(0_i64)), _mm_loadu_si128(&[0_i64]));
            return Some(if (((l.v190.wrapping_neg()).wrapping_neg()) == 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(423);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(415);
        }
        420 => {
            let _ = sub_9c7c10(&[l.v191, ({ let _ = (l.v189.wrapping_add(2_i64)); (l.v189.wrapping_add(3_i64)) })]);
            l.v189 = (l.v189 as i64).wrapping_add(1_i64) as i64;
            l.v190 = (l.v190 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v190 != 0_i64) { 414 } else { 421 });
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(423);
        }
        423 => {
            let _ = ((((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55560_i64)), l.v157);
            return None;
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v98 = ((l.v4.wrapping_add(5_i64)) as f32);
            l.v99 = ((l.v4.wrapping_add(6_i64)) as f32);
            l.v100 = ((l.v4.wrapping_add(7_i64)) as f32);
            l.v101 = ((l.v4.wrapping_add(8_i64)) as f32);
            let _ = sub_9ca3f0(&[l.v236, (0_i64.wrapping_add(((l.v219 as i64).wrapping_add(0_i64)))), (l.v4.wrapping_add(2_i64)), (l.v4.wrapping_add(3_i64)), 0_i64, 0_i64, (l.v98 as i64), (l.v99 as i64), (l.v100 as i64), (l.v101 as i64), ((1.0_f64).to_bits() as i64), 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v236 == 1_i64) { 426 } else { 429 });
        }
        426 => {
            l.v103 = (_mm_loadl_epi64(&[(l.v236.wrapping_add(4_i64))]) as i128);
            l.v104 = (l.v4.wrapping_add(4_i64));
            l.v105 = ((l.v219 as i64).wrapping_add(0_i64));
            l.v106 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55560_i64));
            return Some(if (l.v106 == (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55544_i64))) { 427 } else { 428 });
        }
        427 => {
            let _ = (l.s2, (l.v103 as i64));
            let _ = sub_18aac0(&[(((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55544_i64)), l.v102]);
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), (_mm_load_si128(&[l.s2]).wrapping_add(0_i64)));
            return Some(428);
        }
        428 => {
            l.v107 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(55552_i64));
            l.v108 = (16_i64.wrapping_mul(l.v106));
            let _ = ((l.v107.wrapping_add(l.v108)), l.v104);
            let _ = ((l.v107.wrapping_add((l.v108.wrapping_add(8_i64)))), ((l.v103 as i64).wrapping_add(0_i64)));
            let _ = ((l.v105.wrapping_add(55560_i64)), (l.v106.wrapping_add(1_i64)));
            return Some(429);
        }
        429 => {
            return None;
        }
        430 => {
            return Some(431);
        }
        431 => {
            let _ = ((l.v225.wrapping_add(0_i64)), (l.v4.wrapping_add(8_i64)));
            l.v24 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(25504_i64));
            l.v25 = (((l.v219 as i64).wrapping_add(0_i64)).wrapping_add(25512_i64));
            l.v26 = (l.v4.wrapping_add(6_i64));
            let _ = ((l.v226.wrapping_add(0_i64)), l.v225);
            let _ = ((l.v226.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v236, 0_i64, l.v226]);
            l.v27 = l.ptr;
            l.v28 = l.v236;
            let _ = ({ let _ = l.v24; ({ let _ = l.v26; ({ let _ = l.ptr; l.v238 }) }) });
            return Some(if (l.v28 == 0_i64) { 432 } else { 434 });
        }
        432 => {
            return None;
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v29 = l.v27;
            return Some(327);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return None;
        }
        437 => {
            return Some(438);
        }
        438 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x846980 | size=8750B | source=crates/kr-app/src/play/simev.rs:93
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_846980(mut a1: i64, mut a2: i64, mut a3: f64) {
    let mut l = Locals846980 {
        a1,
        a2,
        a3,
        i: 0_i64,
        n: 0_i64,
        ptr: 0_i64,
        s2: 0_i64,
        v10: 0_i64,
        v100: 0.0_f32,
        v101: 0.0_f32,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_u64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_i128,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0_i32,
        v123: 0_i64,
        v124: 0_u64,
        v125: 0_i64,
        v128: 0_i8,
        v129: 0_i64,
        v13: false,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v135: 0_i8,
        v136: 0_i64,
        v137: false,
        v138: 0_u32,
        v139: 0_u8,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i32,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i32,
        v152: 0_i64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0.0_f64,
        v163: 0.0_f64,
        v164: 0.0_f64,
        v165: 0.0_f32,
        v166: 0.0_f32,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: false,
        v170: 0_i64,
        v171: 0_u64,
        v172: 0_i64,
        v173: 0_i8,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_u64,
        v178: 0_i64,
        v179: 0.0_f32,
        v18: 0_i64,
        v180: 0.0_f64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0.0_f64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0.0_f32,
        v188: 0.0_f32,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0.0_f64,
        v193: 0.0_f64,
        v194: 0.0_f32,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_u8,
        v200: 0_i64,
        v201: 0_i128,
        v202: 0.0_f64,
        v203: 0_i128,
        v204: 0_i64,
        v205: 0_u64,
        v206: 0_i128,
        v207: 0.0_f32,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_u64,
        v211: 0.0_f64,
        v212: 0_i128,
        v213: 0.0_f64,
        v214: 0_i128,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v224: 0.0_f64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_u32,
        v228: 0_i64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_i32,
        v231: 0_i64,
        v232: 0_i32,
        v233: 0_i64,
        v234: 0_i32,
        v235: 0_i64,
        v236: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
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
        v254: 0_i32,
        v255: 0_i32,
        v256: 0_i32,
        v257: 0_i32,
        v258: 0_i64,
        v259: 0.0_f32,
        v26: 0_i64,
        v260: 0_i32,
        v261: 0_i32,
        v262: 0_i32,
        v263: 0_i32,
        v264: 0_i32,
        v265: 0_i32,
        v266: 0_i32,
        v267: 0_i32,
        v268: 0_i32,
        v269: 0_i32,
        v27: 0_i64,
        v270: 0_i32,
        v271: 0_i32,
        v272: 0_i32,
        v273: 0_i32,
        v274: 0_i32,
        v275: 0_i32,
        v276: 0_i32,
        v277: 0_i32,
        v278: 0_i32,
        v279: 0_i32,
        v28: 0_i64,
        v280: 0_i32,
        v281: 0_i32,
        v282: 0_i32,
        v283: 0_i32,
        v284: 0_i32,
        v285: 0_i32,
        v286: 0_i32,
        v287: 0_i32,
        v288: 0_i32,
        v289: 0_i32,
        v29: 0_i64,
        v290: 0_i32,
        v291: 0_i32,
        v292: 0_i32,
        v293: 0_i32,
        v294: 0_i32,
        v295: 0_i32,
        v296: 0_i32,
        v297: 0_i32,
        v298: 0_i32,
        v299: 0_i32,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i32,
        v301: 0_i64,
        v302: 0_i32,
        v303: 0_i32,
        v304: 0_i32,
        v305: 0_i32,
        v306: 0_i32,
        v307: 0_i32,
        v308: 0_i32,
        v309: 0_i32,
        v31: 0_i32,
        v310: 0_i32,
        v311: 0_i32,
        v312: 0_i32,
        v313: 0_i32,
        v314: 0_i32,
        v315: 0_i32,
        v316: 0_i32,
        v317: 0_i32,
        v318: 0_i32,
        v319: 0_i32,
        v32: 0_i64,
        v320: 0_i32,
        v321: 0_i32,
        v322: 0.0_f32,
        v323: 0_i32,
        v324: 0.0_f32,
        v325: 0_i32,
        v326: 0_i8,
        v327: 0_i8,
        v328: 0_i8,
        v329: 0_i8,
        v33: 0_i64,
        v330: 0_i8,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i32,
        v334: 0_i64,
        v335: 0_i32,
        v336: 0_i64,
        v337: 0_i32,
        v338: 0_i8,
        v339: 0_i32,
        v34: 0_i64,
        v340: 0_i8,
        v341: 0_i64,
        v342: 0_i32,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i32,
        v346: 0_i8,
        v347: 0_i8,
        v348: 0_i8,
        v349: 0_i32,
        v35: 0_i64,
        v350: 0_i8,
        v351: 0_i64,
        v352: 0_i8,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i32,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0.0_f64,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0_i128,
        v55: 0.0_f64,
        v56: 0.0_f64,
        v57: 0.0_f64,
        v58: 0_i64,
        v59: 0_i64,
        v6: false,
        v60: 0_u32,
        v61: 0_u8,
        v62: 0_i32,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0.0_f64,
        v71: 0.0_f32,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_u64,
        v82: 0_i128,
        v84: 0_i64,
        v85: 0_i32,
        v86: 0_i64,
        v87: 0.0_f64,
        v88: 0.0_f32,
        v89: 0.0_f64,
        v9: 0_i64,
        v90: 0.0_f64,
        v91: 0.0_f64,
        v92: 0.0_f64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0.0_f32,
        v99: 0.0_f32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_846980_part0(&mut l, _pc),
            1 => sub_846980_part1(&mut l, _pc),
            2 => sub_846980_part2(&mut l, _pc),
            3 => sub_846980_part3(&mut l, _pc),
            4 => sub_846980_part4(&mut l, _pc),
            5 => sub_846980_part5(&mut l, _pc),
            6 => sub_846980_part6(&mut l, _pc),
            7 => sub_846980_part7(&mut l, _pc),
            8 => sub_846980_part8(&mut l, _pc),
            9 => sub_846980_part9(&mut l, _pc),
            10 => sub_846980_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
