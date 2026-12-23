// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/canvas_text.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=374 | chunks=10
#[allow(dead_code)]
struct Locals79D450 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    a5: i64,
    dest: i64,
    i: i64,
    j: u64,
    n: u64,
    p_src: i64,
    ptr: i64,
    ptra: i64,
    ptrb: u64,
    ptrc: i128,
    ptrd: f32,
    size: u64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i128,
    v103: i128,
    v104: i32,
    v105: i64,
    v106: i64,
    v107: u64,
    v108: i64,
    v109: i64,
    v110: bool,
    v111: u64,
    v112: f32,
    v113: f32,
    v114: i32,
    v115: f32,
    v116: i32,
    v117: i128,
    v118: i128,
    v119: i64,
    v12: i64,
    v120: u64,
    v121: u32,
    v122: u64,
    v123: u64,
    v124: i128,
    v125: i128,
    v126: f32,
    v127: i128,
    v128: i128,
    v129: i128,
    v13: i64,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i32,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: u64,
    v141: u64,
    v143: i64,
    v144: i64,
    v145: i128,
    v146: i128,
    v148: u64,
    v149: i128,
    v15: i64,
    v151: i32,
    v152: u64,
    v153: i64,
    v154: i128,
    v155: i128,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i8,
    v160: i64,
    v161: f32,
    v162: f32,
    v163: f32,
    v164: f32,
    v165: f32,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i8,
    v170: f64,
    v171: f32,
    v172: f32,
    v173: f32,
    v174: f32,
    v175: f32,
    v176: f32,
    v177: f32,
    v178: f32,
    v179: f64,
    v18: i64,
    v180: f64,
    v181: i64,
    v182: i64,
    v183: i64,
    v185: i64,
    v186: i64,
    v187: i128,
    v188: i128,
    v189: i64,
    v19: i64,
    v190: u64,
    v191: i64,
    v192: i64,
    v193: f32,
    v194: f32,
    v195: i32,
    v196: u64,
    v197: i64,
    v198: i128,
    v199: i128,
    v20: u64,
    v200: i128,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: u64,
    v210: i64,
    v211: i64,
    v212: u64,
    v213: u64,
    v214: i128,
    v215: i128,
    v216: i128,
    v218: f64,
    v219: f32,
    v22: i64,
    v220: i32,
    v221: i128,
    v222: i64,
    v223: f32,
    v226: f64,
    v227: i32,
    v228: i64,
    v23: i64,
    v230: u32,
    v231: i128,
    v232: i64,
    v233: i32,
    v234: i32,
    v235: i128,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: u64,
    v241: u64,
    v242: i64,
    v243: i64,
    v244: i32,
    v245: i32,
    v246: i32,
    v247: f32,
    v248: i64,
    v249: i128,
    v25: bool,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i128,
    v254: i64,
    v255: i64,
    v256: i128,
    v257: u64,
    v258: i128,
    v259: i128,
    v26: i64,
    v260: i128,
    v261: i64,
    v262: i64,
    v263: i128,
    v264: i128,
    v265: i128,
    v266: i128,
    v267: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i128,
    v272: i128,
    v273: i64,
    v274: i64,
    v275: i8,
    v276: i64,
    v277: u64,
    v278: i64,
    v279: u64,
    v28: i16,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: u64,
    v285: i64,
    v286: i32,
    v287: i32,
    v288: i64,
    v289: i128,
    v29: i32,
    v290: i64,
    v291: i128,
    v292: i64,
    v293: i16,
    v294: u128,
    v295: i128,
    v296: i64,
    v297: f32,
    v298: i8,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i8,
    v303: i32,
    v304: i32,
    v305: i32,
    v306: i64,
    v307: i8,
    v308: i8,
    v309: i8,
    v31: i64,
    v310: i8,
    v311: i8,
    v312: i8,
    v313: u64,
    v314: f64,
    v315: f64,
    v316: f64,
    v317: f64,
    v318: f64,
    v319: f64,
    v32: u64,
    v320: f64,
    v321: f64,
    v322: i64,
    v323: i128,
    v324: u64,
    v325: u64,
    v326: i64,
    v327: u64,
    v328: u64,
    v329: i64,
    v33: i64,
    v330: u64,
    v331: u64,
    v332: f32,
    v333: i8,
    v334: i8,
    v336: u64,
    v337: i64,
    v338: u64,
    v339: u64,
    v34: i64,
    v340: i64,
    v341: u64,
    v342: u64,
    v343: i64,
    v344: u64,
    v345: i32,
    v346: i32,
    v347: i128,
    v348: i64,
    v349: i128,
    v35: i64,
    v350: i128,
    v351: i64,
    v352: i128,
    v353: f64,
    v354: i8,
    v355: i8,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: u64,
    v40: i64,
    v41: u64,
    v42: u64,
    v43: i64,
    v44: i64,
    v45: i32,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i128,
    v51: u64,
    v52: f64,
    v53: i128,
    v54: f64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: i64,
    v6: u64,
    v60: i64,
    v61: i128,
    v62: f32,
    v63: i128,
    v64: f32,
    v65: f32,
    v66: i32,
    v67: i32,
    v68: i64,
    v69: f32,
    v7: i64,
    v70: i32,
    v71: i32,
    v72: i32,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i128,
    v78: i64,
    v79: u32,
    v8: i64,
    v80: i128,
    v81: u64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i32,
    v93: i128,
    v94: u64,
    v95: u8,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part0(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_79f7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i src;
            l.v276 = 0_i64;
            l.v240 = ((l.a4 as i64) as u64);
            return Some(if (l.a5 != -9223372036854775801_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v5 = ((l.a5.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v5 as i64) == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v6 = ((l.a3.wrapping_add(736_i64)) as u64);
            return Some(if ((l.a4 as i64) >= (l.v6 as i64)) { 7 } else { 9 });
        }
        7 => {
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v236 = l.a1;
            l.v7 = (l.a3.wrapping_add(728_i64));
            l.v8 = (1368_i64.wrapping_mul((l.a4 as i64)));
            l.v9 = (l.v7.wrapping_add((1368_i64.wrapping_mul((l.a4 as i64)))));
            l.v235 = ((l.v9.wrapping_add(81_i64)) as i128);
            let _ = sub_79f7e0(&[0_i64, l.v9]);
            l.v10 = ((l.v7.wrapping_add((l.v8.wrapping_add(1208_i64)))) as u64);
            return Some(if ((l.v10 as i64) != 0_i64) { 10 } else { 14 });
        }
        10 => {
            l.p_src = (l.v7.wrapping_add((l.v8.wrapping_add(1200_i64))));
            l.v12 = malloc(&[(l.v10 as i64)]);
            return Some(if (l.v12 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(150);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v228 = l.v12;
            let _ = memcpy(&[l.v12, l.p_src, (l.v10 as i64)]);
            return Some(15);
        }
        14 => {
            l.v228 = (0_i64.wrapping_add(1_i64));
            return Some(15);
        }
        15 => {
            l.v196 = ((l.v6 as i64) as u64);
            l.v212 = ((l.v5 as i64) as u64);
            let _ = (l.ptr, (l.v9.wrapping_add(1336_i64)));
            l.v226 = ((l.v9.wrapping_add(169_i64)) as f64);
            return Some(if ((l.v9.wrapping_add(152_i64)) == -1_i64) { 16 } else { 28 });
        }
        16 => {
            l.v6 = (-1_i64 as u64);
            l.n = (-1_i64 as u64);
            l.size = ((l.v10 as i64) as u64);
            return Some(if ((l.v9.wrapping_add(155_i64)) == -1_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(41);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v10 = ((l.v9.wrapping_add(157_i64)) as u64);
            l.v14 = l.v7;
            return Some(if ((l.v10 as i64) != 0_i64) { 21 } else { 25 });
        }
        21 => {
            l.p_src = (l.v9.wrapping_add(156_i64));
            l.v15 = malloc(&[(l.v9.wrapping_add(157_i64))]);
            return Some(if (l.v15 == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(150);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v7 = l.v15;
            let _ = memcpy(&[l.v15, l.p_src, (l.v10 as i64)]);
            return Some(26);
        }
        25 => {
            l.v7 = (0_i64.wrapping_add(1_i64));
            l.v10 = (0_i64 as u64);
            return Some(26);
        }
        26 => {
            return Some(42);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v6 = ((l.v9.wrapping_add(154_i64)) as u64);
            return Some(if ((l.v6 as i64) == 0_i64) { 29 } else { 34 });
        }
        29 => {
            l.v238 = (0_i64.wrapping_add(1_i64));
            l.v6 = (0_i64 as u64);
            l.n = (0_i64 as u64);
            l.size = ((l.v10 as i64) as u64);
            return Some(if ((l.v9.wrapping_add(155_i64)) == -1_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(41);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(20);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.p_src = (l.v9.wrapping_add(153_i64));
            l.v13 = malloc(&[(l.v9.wrapping_add(154_i64))]);
            return Some(if (l.v13 == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(151);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v238 = l.v13;
            let _ = memcpy(&[l.v13, l.p_src, (l.v6 as i64)]);
            l.n = ((l.v6 as i64) as u64);
            l.size = ((l.v10 as i64) as u64);
            return Some(if ((l.v9.wrapping_add(155_i64)) != -1_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(20);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part1(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612b40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb9dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fbb600 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v14 = l.v7;
            l.v10 = (-1_i64 as u64);
            return Some(42);
        }
        42 => {
            l.v16 = ((l.v9.wrapping_add(1360_i64)) as i8);
            l.v17 = ((l.v9.wrapping_add(1361_i64)) as i8);
            l.v220 = ((l.v9.wrapping_add(316_i64)) as i32);
            l.v207 = (((((l.v207 as i64) >> 32) << 32) | (((l.v9.wrapping_add(317_i64)) as u32) as i64)));
            l.v348 = (l.v9.wrapping_add(161_i64));
            l.v347 = ((l.v9.wrapping_add(1272_i64)) as i128);
            l.v350 = ((l.v9.wrapping_add(82_i64)) as i128);
            l.v351 = (l.v9.wrapping_add(166_i64));
            let _ = memcpy(&[l.dest, 0_i64, 0_i64]);
            l.v340 = l.v238;
            l.v341 = ((l.n as i64) as u64);
            l.v255 = l.v7;
            l.v343 = l.v7;
            l.v344 = ((l.v10 as i64) as u64);
            l.v336 = ((l.size as i64) as u64);
            l.v337 = l.v228;
            l.v338 = ((l.size as i64) as u64);
            l.v339 = ((l.n as i64) as u64);
            l.v241 = ((l.v10 as i64) as u64);
            l.v342 = ((l.v10 as i64) as u64);
            l.v345 = ((l.v220 as i64) as i32);
            l.v346 = (l.v207 as i32);
            l.v349 = ((l.v235 as i64) as i128);
            l.v352 = (l.ptr as i128);
            l.v353 = ((l.v226 as i64) as f64);
            let _ = (((l.v258 as i64).wrapping_add(0_i64)), (l.v16 as i64));
            l.v354 = ((l.v16 as i64) as i8);
            let _ = (((l.v259 as i64).wrapping_add(0_i64)), (l.v17 as i64));
            l.v355 = ((l.v17 as i64) as i8);
            return Some(if ((l.v240 as i64) >= (l.v196 as i64)) { 43 } else { 52 });
        }
        43 => {
            l.v20 = ((l.size as i64) as u64);
            l.v21 = ((l.n as i64) as u64);
            return Some(44);
        }
        44 => {
            let _ = sub_612b40(&[l.dest]);
            return Some(if ((l.v20 as i64) != 0_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = free(&[l.v228]);
            return Some(46);
        }
        46 => {
            l.v190 = ((l.v241 as i64) as u64);
            return Some(if (((l.v21 as i64).wrapping_sub(1_i64)) <= -3_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = free(&[l.v238]);
            return Some(48);
        }
        48 => {
            return Some(if (((l.v190 as i64).wrapping_sub(1_i64)) <= -3_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = free(&[l.v255]);
            return Some(50);
        }
        50 => {
            return None;
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), (l.a3.wrapping_add(1076_i64)));
            l.v242 = (l.v240 as i64);
            l.p_src = (l.v14.wrapping_add((1368_i64.wrapping_mul((l.v240 as i64)))));
            l.v221 = (((l.p_src.wrapping_add(40_i64)).wrapping_add(2_i64)) as i128);
            let _ = sub_fb9dc0(&[l.v322, l.p_src]);
            l.v6 = (((l.p_src.wrapping_add(37_i64)).wrapping_add(3_i64)) as u64);
            l.v239 = (1368_i64.wrapping_mul((l.v240 as i64)));
            return Some(if ((l.v6 as i64) != 0_i64) { 53 } else { 57 });
        }
        53 => {
            l.v18 = (l.v14.wrapping_add(((1368_i64.wrapping_mul((l.v240 as i64))).wrapping_add(1200_i64))));
            l.v19 = malloc(&[(l.v6 as i64)]);
            return Some(if (l.v19 == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(151);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v10 = (l.v19 as u64);
            let _ = memcpy(&[l.v19, l.v18, (l.v6 as i64)]);
            return Some(58);
        }
        57 => {
            l.v10 = (1_i64 as u64);
            return Some(58);
        }
        58 => {
            let _ = (l.v248, ((l.p_src.wrapping_add(41_i64)).wrapping_add(3_i64)));
            l.v243 = ((l.p_src.wrapping_add(42_i64)).wrapping_add(1_i64));
            return Some(if (((l.p_src.wrapping_add(38_i64)).wrapping_add(0_i64)) == -1_i64) { 59 } else { 60 });
        }
        59 => {
            l.v22 = -1_i64;
            return Some(67);
        }
        60 => {
            l.v22 = ((l.p_src.wrapping_add(38_i64)).wrapping_add(2_i64));
            return Some(if (l.v22 != 0_i64) { 61 } else { 65 });
        }
        61 => {
            l.v23 = ((l.p_src.wrapping_add(38_i64)).wrapping_add(1_i64));
            l.v24 = malloc(&[((l.p_src.wrapping_add(38_i64)).wrapping_add(2_i64))]);
            return Some(if (l.v24 == 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(149);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v207 = l.v24;
            let _ = memcpy(&[l.v24, l.v23, l.v22]);
            return Some(66);
        }
        65 => {
            l.v207 = (0_i64.wrapping_add(1_i64));
            l.v22 = 0_i64;
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v197 = l.v22;
            l.v25 = ((if (((l.p_src.wrapping_add(38_i64)).wrapping_add(3_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((l.v260 as i64).wrapping_add(0_i64)), (l.v6 as i64));
            l.ptra = (l.v10 as i64);
            return Some(if ((l.v25 as i64) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v22 = -1_i64;
            return Some(76);
        }
        69 => {
            l.v22 = ((l.p_src.wrapping_add(39_i64)).wrapping_add(1_i64));
            return Some(if (l.v22 != 0_i64) { 70 } else { 74 });
        }
        70 => {
            l.v26 = ((l.p_src.wrapping_add(39_i64)).wrapping_add(0_i64));
            l.v27 = malloc(&[((l.p_src.wrapping_add(39_i64)).wrapping_add(1_i64))]);
            return Some(if (l.v27 == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(149);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v10 = (l.v27 as u64);
            let _ = memcpy(&[l.v27, l.v26, l.v22]);
            return Some(75);
        }
        74 => {
            l.v10 = (1_i64 as u64);
            l.v22 = 0_i64;
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v28 = (((l.p_src.wrapping_add(42_i64)).wrapping_add(8_i64)) as i16);
            l.v29 = (((l.p_src.wrapping_add(39_i64)).wrapping_add(4_i64)) as i32);
            l.v30 = ((l.p_src.wrapping_add(39_i64)).wrapping_add(5_i64));
            let _ = qmemcpy(&[l.v288, ((l.p_src.wrapping_add(39_i64)).wrapping_add(3_i64)), 24_i64]);
            let _ = ((l.v288.wrapping_add(3_i64)), (l.v221 as i64));
            l.v289 = ((l.p_src.wrapping_add(41_i64)) as i128);
            l.v290 = ((l.p_src.wrapping_add(41_i64)).wrapping_add(2_i64));
            let _ = memcpy(&[0_i64, l.v322, 1192_i64]);
            l.v31 = l.v30;
            l.v32 = (((l.v260 as i64).wrapping_add(0_i64)) as u64);
            l.v277 = (((l.v260 as i64).wrapping_add(0_i64)) as u64);
            l.v278 = l.ptra;
            l.v279 = (((l.v260 as i64).wrapping_add(0_i64)) as u64);
            l.v291 = (l.v248 as i128);
            l.v292 = l.v243;
            l.v280 = l.v197;
            l.v281 = l.v207;
            l.v282 = l.v197;
            l.v283 = l.v22;
            let _ = ((l.v248.wrapping_add(0_i64)), (l.v10 as i64));
            l.v284 = ((l.v10 as i64) as u64);
            l.v285 = l.v22;
            l.v293 = ((l.v28 as i64) as i16);
            l.v286 = ((l.v29 as i64) as i32);
            l.v287 = (l.v31 as i32);
            return Some(if ((((l.v249 as i64).wrapping_add(0_i64)) == 0_i64) || ((l.v29 as i64) != 0_i64)) { 77 } else { 87 });
        }
        77 => {
            l.v254 = l.v31;
            let _ = sub_fbb600(&[0_i64]);
            l.v20 = ((l.size as i64) as u64);
            return Some(if (((l.v260 as i64).wrapping_add(0_i64)) != 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = free(&[l.ptra]);
            return Some(79);
        }
        79 => {
            l.v21 = ((l.n as i64) as u64);
            return Some(if (l.v197 > 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part2(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb9dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fbb600 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[l.v207]);
            return Some(81);
        }
        81 => {
            return Some(if (l.v22 > 0_i64) { 82 } else { 83 });
        }
        82 => {
            let _ = free(&[(l.v248.wrapping_add(0_i64))]);
            return Some(83);
        }
        83 => {
            return Some(if (((l.v249 as i64).wrapping_add(0_i64)) == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(44);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(106);
        }
        87 => {
            let _ = sub_fb9dc0(&[(l.v294 as i64), 0_i64]);
            l.v307 = (1_i64 as i8);
            l.v310 = (1_i64 as i8);
            l.v306 = 4581421828931458171_i64;
            l.v299 = 1_i64;
            l.v300 = 4645744490609377280_i64;
            l.v308 = (1_i64 as i8);
            l.v312 = (2_i64 as i8);
            return Some(if ((l.v309 as i64) != 0_i64) { 88 } else { 91 });
        }
        88 => {
            l.v33 = 0_i64;
            l.v34 = l.a3;
            return Some(if ((l.v302 as i64) != 0_i64) { 89 } else { 90 });
        }
        89 => {
            l.v33 = (((((l.v33 as i64) >> 32) << 32) | (((l.v303 as i64) as u32) as i64)));
            return Some(90);
        }
        90 => {
            l.v304 = (1_i64 as i32);
            l.v305 = (l.v33 as i32);
            l.v311 = (4_i64 as i8);
            let _ = qmemcpy(&[l.v250, l.v288, 0_i64]);
            l.v35 = 6_i64;
            return Some(92);
        }
        91 => {
            let _ = qmemcpy(&[l.v250, l.v288, 0_i64]);
            l.v231 = ((l.v289 as i64) as i128);
            l.v232 = l.v290;
            l.v35 = 5_i64;
            l.v34 = l.a3;
            return Some(92);
        }
        92 => {
            l.v36 = (l.v34.wrapping_add(101_i64));
            return Some(if (l.v36 == (l.v34.wrapping_add(99_i64))) { 93 } else { 94 });
        }
        93 => {
            let _ = sub_1c9730(&[(l.v34.wrapping_add(99_i64))]);
            l.v34 = l.a3;
            return Some(94);
        }
        94 => {
            l.v37 = (l.v34.wrapping_add(100_i64));
            l.v38 = (1320_i64.wrapping_mul(l.v36));
            let _ = memcpy(&[(l.v37.wrapping_add((1320_i64.wrapping_mul(l.v36)))), (l.v294 as i64), 1192_i64]);
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1192_i64)))), l.v35);
            let _ = qmemcpy(&[(l.v37.wrapping_add((l.v38.wrapping_add(1200_i64)))), l.v250, 24_i64]);
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1224_i64)))), (l.v221 as i64));
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1240_i64)))), (l.v231 as i64));
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1256_i64)))), l.v232);
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1288_i64)))), 0_i64);
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1296_i64)))), 0_i64);
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v37.wrapping_add((l.v38.wrapping_add(1312_i64)))), 5121_i64);
            l.p_src = (l.v36.wrapping_add(1_i64));
            let _ = ((l.a3.wrapping_add(808_i64)), l.p_src);
            l.v39 = ((l.p_src.wrapping_sub(1_i64)) as u64);
            return Some(if (l.p_src <= (l.v39 as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(152);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v40 = (1320_i64.wrapping_mul((l.v39 as i64)));
            let _ = ((l.v37.wrapping_add((l.v40.wrapping_add(1296_i64)))), 1_i64);
            l.v41 = (l.v242 as u64);
            let _ = ((l.v37.wrapping_add((l.v40.wrapping_add(1300_i64)))), l.v242);
            l.v42 = ((l.a3.wrapping_add(736_i64)) as u64);
            return Some(if ((l.v41 as i64) >= (l.v42 as i64)) { 98 } else { 99 });
        }
        98 => {
            let _ = sub_172658(&[(l.v41 as i64), (l.v42 as i64), 0_i64]);
            return Some(99);
        }
        99 => {
            l.v43 = (l.a3.wrapping_add(728_i64));
            l.v44 = l.v239;
            let _ = ((l.v43.wrapping_add((l.v239.wrapping_add(1264_i64)))), 1_i64);
            l.v254 = (l.p_src.wrapping_sub(1_i64));
            let _ = ((l.v43.wrapping_add((l.v44.wrapping_add(1268_i64)))), (l.v39 as i64));
            let _ = sub_fbb600(&[0_i64]);
            return Some(if ((l.v32 as i64) != 0_i64) { 100 } else { 101 });
        }
        100 => {
            let _ = free(&[l.ptra]);
            return Some(101);
        }
        101 => {
            return Some(if (l.v197 > 0_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = free(&[l.v207]);
            return Some(103);
        }
        103 => {
            return Some(if (l.v22 > 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = free(&[(l.v248.wrapping_add(0_i64))]);
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = sub_30bae0(&[0_i64, l.v228]);
            return Some(if ((0_i64.wrapping_add(2_i64)) == 4_i64) { 107 } else { 108 });
        }
        107 => {
            l.v45 = ((0_i64.wrapping_add(2_i64)) as i32);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | (((if ((0_i64.wrapping_add(1_i64)) == 1701669236_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), (l.v45 as i64));
            return Some(109);
        }
        108 => {
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(109);
        }
        109 => {
            l.v46 = l.a5;
            l.v6 = ((l.v212 as i64) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v46 = l.a5;
            return Some(111);
        }
        111 => {
            let _ = ((l.v256 as i64), 0_i64);
            let _ = (((l.v256 as i64).wrapping_add(1_i64)), 8_i64);
            l.v257 = (0_i64 as u64);
            l.v47 = (l.v46.wrapping_add(2_i64));
            l.v208 = 8_i64;
            l.v48 = 0_i64;
            l.v10 = (0_i64 as u64);
            return Some(112);
        }
        112 => {
            l.v49 = 2_i64;
            return Some(if ((l.v6 as i64) < 2_i64) { 113 } else { 114 });
        }
        113 => {
            l.v49 = (l.v6 as i64);
            return Some(114);
        }
        114 => {
            let _ = sub_b765a0(&[0_i64]);
            l.v222 = (0_i64.wrapping_add(2_i64));
            l.v213 = ((l.v6 as i64) as u64);
            l.v50 = (0_i64 as i128);
            return Some(if ((l.v6 as i64) == 1_i64) { 115 } else { 119 });
        }
        115 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            l.v295 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v296 = (l.v269.wrapping_add(0_i64));
            l.v294 = (__PAIR128__(&[(0_i64.wrapping_add(1_i64)), -9223372036854775808_i64]) as u128);
            return Some(if (((l.v249 as i64).wrapping_add(0_i64)) == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(121);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(128);
        }
        119 => {
            let _ = sub_613a90(&[(l.v294 as i64), (l.v47.wrapping_add(40_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_60a220(&[0_i64]);
            return Some(if (((l.v249 as i64).wrapping_add(0_i64)) == 0_i64) { 120 } else { 127 });
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part3(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a07e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            let _ = sub_b765a0(&[(l.v266 as i64)]);
            return Some(if ((l.v10 as i64) != (l.v256 as i64)) { 122 } else { 124 });
        }
        122 => {
            return Some(143);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            let _ = sub_1a07e0(&[(l.v256 as i64)]);
            l.v208 = ((l.v256 as i64).wrapping_add(1_i64));
            return Some(143);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v51 = (((l.v294 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(if (((l.v294 as i64) ^ -9223372036854775808_i64) == 2_i64) { 129 } else { 133 });
        }
        129 => {
            return Some(if (BYTE8(&[(l.v294 as i64)]) != 0_i64) { 130 } else { 131 });
        }
        130 => {
            l.v52 = ((l.v295 as i64) as f64);
            return Some(132);
        }
        131 => {
            l.v53 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v295 as i64), 0_i64]), 0_i64]) as i128);
            l.v52 = (((_mm_unpackhi_pd(&[(l.v53 as i64), (l.v53 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v53 as i64).wrapping_add(0_i64)))) as f64);
            return Some(132);
        }
        132 => {
            return Some(139);
        }
        133 => {
            return Some(if ((l.v51 as i64) == 3_i64) { 134 } else { 135 });
        }
        134 => {
            l.v52 = (((l.v294 as i64).wrapping_add(2_i64)) as f64);
            return Some(138);
        }
        135 => {
            l.v52 = (0_i64 as f64);
            return Some(if ((l.v51 as i64) == 4_i64) { 136 } else { 137 });
        }
        136 => {
            l.v52 = (((l.v294 as i64).wrapping_add(1_i64)) as f64);
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v218 = ((l.v52 as i64) as f64);
            l.v54 = (sub_1fa2550(&[(l.v52 as i64)]) as f64);
            let _ = sub_a50760(&[(l.v266 as i64), 1_i64, ({ let _ = (if ((l.v54 as i64) >= ((3600000.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }); ({ let _ = (if ((l.v54 as i64) >= ((86400000.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }); ({ let _ = (l.v218 as i64); ((1.0_f64).to_bits() as i64) }) }) })]);
            return Some(if ((l.v10 as i64) == (l.v256 as i64)) { 140 } else { 142 });
        }
        140 => {
            return Some(125);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v47 = (l.v47 as i64).wrapping_add((8_i64.wrapping_mul((5_i64.wrapping_mul(l.v49)))));
            l.v6 = ((l.v6 as i64).wrapping_sub(l.v49) as u64);
            let _ = ((l.v208.wrapping_add(l.v48)), (l.v50 as i64));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v208.wrapping_add((l.v48.wrapping_add(16_i64)))), l.v222);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = ((l.v208.wrapping_add((l.v48.wrapping_add(24_i64)))), (l.v266 as i64));
            let _ = ((l.v208.wrapping_add((l.v48.wrapping_add(40_i64)))), l.v267);
            l.v257 = (0_i64 as u64);
            let _ = sub_60a220(&[(l.v294 as i64)]);
            l.v48 = (l.v48 as i64).wrapping_add(48_i64);
            return Some(if ((l.v213 as i64) != l.v49) { 112 } else { 144 });
        }
        144 => {
            l.v55 = (0_i64.wrapping_add(1_i64));
            l.v56 = 1_i64;
            l.v22 = (l.size as i64);
            l.p_src = (l.n as i64);
            return Some(if ((l.size as i64) != 0_i64) { 145 } else { 153 });
        }
        145 => {
            l.v57 = malloc(&[(l.size as i64)]);
            return Some(if (l.v57 != 0_i64) { 146 } else { 148 });
        }
        146 => {
            l.v56 = l.v57;
            let _ = memcpy(&[l.v57, l.v228, (l.size as i64)]);
            return Some(154);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            let _ = sub_16c973(&[1_i64, l.v22]);
            return Some(150);
        }
        150 => {
            let _ = sub_16c973(&[1_i64, (l.v10 as i64)]);
            return Some(151);
        }
        151 => {
            let _ = sub_16c973(&[1_i64, (l.v6 as i64)]);
            return Some(152);
        }
        152 => {
            let _ = sub_172658(&[(l.v39 as i64), l.p_src, 0_i64]);
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v58 = (0_i64 as u64);
            return Some(if (((l.n as i64) == -1_i64) || ((l.n as i64) == 0_i64)) { 155 } else { 370 });
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v6 = (0_i64 as u64);
            l.p_src = (0_i64.wrapping_add(1_i64));
            return Some(if (((l.v241 as i64) != -1_i64) && ((l.v241 as i64) != 0_i64)) { 157 } else { 161 });
        }
        157 => {
            l.v6 = ((l.v241 as i64) as u64);
            l.v60 = malloc(&[(l.v241 as i64)]);
            return Some(if (l.v60 == 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(151);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part4(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13065e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.p_src = l.v60;
            let _ = memcpy(&[l.v60, l.v255, (l.v241 as i64)]);
            return Some(161);
        }
        161 => {
            l.v61 = (_mm_cvtpd_ps(&[(l.v235 as i64)]) as i128);
            l.v62 = ((l.v226 as i64) as f32);
            l.v331 = (((l.v61 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((l.v322.wrapping_add(0_i64)), (l.size as i64));
            let _ = ((l.v322.wrapping_add(1_i64)), l.v56);
            let _ = ((l.v322.wrapping_add(2_i64)), (l.size as i64));
            l.v323 = ((l.v256 as i64) as i128);
            l.v324 = ((l.v257 as i64) as u64);
            let _ = (((l.v214 as i64).wrapping_add(0_i64)), (l.v62 as i64));
            l.v332 = ((l.v62 as i64) as f32);
            l.v325 = ((l.v58 as i64) as u64);
            l.v326 = l.v55;
            l.v327 = ((l.v58 as i64) as u64);
            l.v328 = ((l.v6 as i64) as u64);
            l.v329 = l.p_src;
            l.v330 = ((l.v6 as i64) as u64);
            l.v333 = (((l.v258 as i64).wrapping_add(0_i64)) as i8);
            l.v334 = (((l.v259 as i64).wrapping_add(0_i64)) as i8);
            l.v63 = (_mm_add_ps(&[(l.v61 as i64), (l.v61 as i64)]) as i128);
            l.v64 = ((_mm_shuffle_ps(&[(l.v63 as i64), (l.v63 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v198 = ((l.v63 as i64) as i128);
            return Some(if ((l.v64 as i64) <= ((l.v63 as i64).wrapping_add(0_i64))) { 162 } else { 363 });
        }
        162 => {
            l.v68 = 1024_i64;
            return Some(if (((l.v63 as i64).wrapping_add(0_i64)) > (l.v64 as i64)) { 163 } else { 362 });
        }
        163 => {
            l.v69 = ((({ let _d = ((l.v63 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { (l.v64 as i64).wrapping_div(_d) } }).wrapping_mul(((1024.0_f64).to_bits() as i64))) as f32);
            l.v70 = (0_i64 as i32);
            return Some(if ((l.v69 as i64) >= ((0.0_f64).to_bits() as i64)) { 164 } else { 165 });
        }
        164 => {
            l.v70 = ((l.v69 as i64) as i32);
            return Some(165);
        }
        165 => {
            l.v68 = 1024_i64;
            l.v71 = (-1_i64 as i32);
            return Some(if ((l.v69 as i64) <= ((4294967000.0_f64).to_bits() as i64)) { 166 } else { 167 });
        }
        166 => {
            l.v71 = ((l.v70 as i64) as i32);
            return Some(167);
        }
        167 => {
            l.v72 = (((if ((l.v71 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v71 as i64))) as i32);
            return Some(168);
        }
        168 => {
            l.v209 = l.v56;
            l.v195 = ((l.v72 as i64) as i32);
            l.v22 = (4_i64.wrapping_mul(((l.v72 as i64).wrapping_mul(l.v68))));
            return Some(if (l.v22 != 0_i64) { 169 } else { 173 });
        }
        169 => {
            l.ptrb = ((l.v58 as i64) as u64);
            l.v10 = (l.v55 as u64);
            l.v73 = l.p_src;
            l.p_src = (l.v6 as i64);
            l.v6 = (l.v68 as u64);
            l.v74 = calloc(&[(4_i64.wrapping_mul(((l.v72 as i64).wrapping_mul(l.v68)))), 1_i64]);
            return Some(if (l.v74 == 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(149);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v75 = l.v74;
            l.v68 = (l.v6 as i64);
            l.v6 = (l.p_src as u64);
            l.p_src = l.v73;
            l.v55 = (l.v10 as i64);
            l.v58 = ((l.ptrb as i64) as u64);
            return Some(174);
        }
        173 => {
            l.v75 = 1_i64;
            return Some(174);
        }
        174 => {
            l.v237 = l.v68;
            l.v233 = (l.v68 as i32);
            l.v234 = ((l.v195 as i64) as i32);
            let _ = ((l.v231 as i64), l.v22);
            let _ = (((l.v231 as i64).wrapping_add(1_i64)), l.v75);
            l.v76 = 4_i64;
            return Some(if ((l.v58 as i64) != 0_i64) { 175 } else { 176 });
        }
        175 => {
            l.v76 = (l.v58 as i64);
            return Some(176);
        }
        176 => {
            l.v232 = l.v22;
            return Some(if ((l.v58 as i64) == 0_i64) { 177 } else { 178 });
        }
        177 => {
            l.v55 = 0_i64;
            return Some(178);
        }
        178 => {
            let _ = sub_13065e0(&[0_i64, l.v55, l.v76]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 179 } else { 182 });
        }
        179 => {
            let _ = (((((l.v235 as i64).wrapping_add(0_i64)) as u32) as i64), -16777216_i64);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 180 } else { 181 });
        }
        180 => {
            let _ = free(&[(l.v269.wrapping_add(0_i64))]);
            return Some(181);
        }
        181 => {
            return Some(183);
        }
        182 => {
            l.v77 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_min_ps(&[0_i64, _mm_max_ps(&[0_i64, (0_i64.wrapping_add(4_i64))])]), 0_i64]), 0_i64]) as i128);
            let _ = (((((l.v235 as i64).wrapping_add(0_i64)) as u32) as i64), (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v77 as i64).wrapping_add(0_i64))])]) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v77 as i64), (l.v77 as i64), 85_i64]).wrapping_add(0_i64))])]).wrapping_shl((8_i64 as u32))) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), _mm_unpackhi_pd(&[(l.v77 as i64), (l.v77 as i64)])])]).wrapping_shl((16_i64 as u32))) | (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v77 as i64), (l.v77 as i64), 255_i64]).wrapping_add(0_i64))])]).wrapping_shl((24_i64 as u32)))))));
            return Some(183);
        }
        183 => {
            return Some(if (((l.v258 as i64).wrapping_add(0_i64)) == 0_i64) { 184 } else { 207 });
        }
        184 => {
            return Some(if ((l.v6 as i64) == 0_i64) { 185 } else { 186 });
        }
        185 => {
            l.p_src = 0_i64;
            return Some(186);
        }
        186 => {
            l.v78 = 4_i64;
            return Some(if ((l.v6 as i64) != 0_i64) { 187 } else { 188 });
        }
        187 => {
            l.v78 = (l.v6 as i64);
            return Some(188);
        }
        188 => {
            let _ = sub_13065e0(&[0_i64, l.p_src, l.v78]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 189 } else { 192 });
        }
        189 => {
            l.v79 = (-16777216_i64 as u32);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 190 } else { 191 });
        }
        190 => {
            let _ = free(&[(l.v269.wrapping_add(0_i64))]);
            return Some(191);
        }
        191 => {
            return Some(193);
        }
        192 => {
            l.v80 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_min_ps(&[0_i64, _mm_max_ps(&[0_i64, (0_i64.wrapping_add(4_i64))])]), 0_i64]), 0_i64]) as i128);
            l.v79 = ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v80 as i64).wrapping_add(0_i64))])]) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v80 as i64), (l.v80 as i64), 85_i64]).wrapping_add(0_i64))])]).wrapping_shl((8_i64 as u32))) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), _mm_unpackhi_pd(&[(l.v80 as i64), (l.v80 as i64)])])]).wrapping_shl((16_i64 as u32))) | (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v80 as i64), (l.v80 as i64), 255_i64]).wrapping_add(0_i64))])]).wrapping_shl((24_i64 as u32)))))) as u32);
            return Some(193);
        }
        193 => {
            return Some(if (l.v22 != 0_i64) { 194 } else { 206 });
        }
        194 => {
            l.v81 = (((-4611686018427387903_i64.wrapping_mul(l.v22)).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v81 as i64) < 28_i64) { 195 } else { 200 });
        }
        195 => {
            l.v82 = l.v75;
            return Some(196);
        }
        196 => {
            l.v87 = 0_i64;
            return Some(197);
        }
        197 => {
            let _ = ((l.v82.wrapping_add(l.v87)), (l.v79 as i64));
            l.v87 = (l.v87 as i64).wrapping_add(4_i64);
            return Some(if (l.v22 != l.v87) { 197 } else { 198 });
        }
        198 => {
            return Some(208);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part5(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_128e730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f89c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13065e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15ef448 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_391930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd2e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd3ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v83 = (((l.v81 as i64).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64));
            l.v84 = (l.v83 & 9223372036854775800_i64);
            l.v22 = (l.v22 as i64).wrapping_sub((4_i64.wrapping_mul((l.v83 & 9223372036854775800_i64))));
            l.v82 = (l.v75.wrapping_add((4_i64.wrapping_mul((l.v83 & 9223372036854775800_i64)))));
            l.v85 = (_mm_shuffle_epi32(&[_mm_cvtsi32_si128(&[(l.v79 as i64)]), 0_i64]) as i128);
            l.v86 = 0_i64;
            return Some(201);
        }
        201 => {
            let _ = ((l.v75.wrapping_add((4_i64.wrapping_mul(l.v86)))), (l.v85 as i64));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v75.wrapping_add(((4_i64.wrapping_mul(l.v86)).wrapping_add(16_i64)))), (l.v85 as i64));
            l.v86 = (l.v86 as i64).wrapping_add(8_i64);
            return Some(if (l.v84 != l.v86) { 201 } else { 202 });
        }
        202 => {
            return Some(if (l.v83 != l.v84) { 203 } else { 205 });
        }
        203 => {
            return Some(196);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v88 = (_mm_cmpneq_ss(&[0_i64, (l.v214 as i64)]) as i128);
            l.v219 = ((((((l.v219 as i64) >> 32) << 32) | ((((_mm_andnot_ps(&[(l.v88 as i64), 1092616192_i64]).wrapping_add(0_i64)) | (((l.v214 as i64).wrapping_add(0_i64)) & ((l.v88 as i64).wrapping_add(0_i64)))) as u32) as i64))) as f32);
            return Some(if (((l.v259 as i64).wrapping_add(0_i64)) != 0_i64) { 209 } else { 210 });
        }
        209 => {
            l.v89 = (_mm_div_ps(&[0_i64, (l.v198 as i64)]) as i128);
            l.v90 = (_mm_shuffle_ps(&[(l.v89 as i64), (l.v89 as i64), 85_i64]) as i128);
            l.v91 = (_mm_cmpunord_ss(&[(l.v90 as i64), (l.v90 as i64)]) as i128);
            l.v92 = ((((l.v91 as i64).wrapping_add(0_i64)) & ((l.v89 as i64).wrapping_add(0_i64))) as i32);
            let _ = (((l.v89 as i64).wrapping_add(0_i64)), fminf(&[((l.v89 as i64).wrapping_add(0_i64)), ((l.v90 as i64).wrapping_add(0_i64))]));
            l.v219 = (((l.v219 as i64).wrapping_mul(((((_mm_andnot_ps(&[(l.v91 as i64), (l.v89 as i64)]).wrapping_add(0_i64)) | (l.v92 as i64)) as u32) as i64))) as f32);
            return Some(210);
        }
        210 => {
            let _ = sub_13065e0(&[0_i64, 0_i64, 7_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 211 } else { 214 });
        }
        211 => {
            l.v10 = (4278190080_i64 as u64);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 212 } else { 213 });
        }
        212 => {
            let _ = free(&[(l.v269.wrapping_add(0_i64))]);
            return Some(213);
        }
        213 => {
            return Some(215);
        }
        214 => {
            l.v93 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_min_ps(&[0_i64, _mm_max_ps(&[0_i64, (0_i64.wrapping_add(4_i64))])]), 0_i64]), 0_i64]) as i128);
            l.v10 = ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v93 as i64).wrapping_add(0_i64))])]) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v93 as i64), (l.v93 as i64), 85_i64]).wrapping_add(0_i64))])]).wrapping_shl((8_i64 as u32))) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), _mm_unpackhi_pd(&[(l.v93 as i64), (l.v93 as i64)])])]).wrapping_shl((16_i64 as u32))) | (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v93 as i64), (l.v93 as i64), 255_i64]).wrapping_add(0_i64))])]).wrapping_shl((24_i64 as u32)))))) as u64);
            return Some(215);
        }
        215 => {
            l.v94 = ((__readfsqword(&[0_i64]).wrapping_sub(4480_i64)) as u64);
            l.v95 = (__readfsbyte(&[4294963904_i64]) as u8);
            return Some(if ((l.v95 as i64) != 0_i64) { 216 } else { 357 });
        }
        216 => {
            return Some(if ((l.v95 as i64) != 1_i64) { 217 } else { 218 });
        }
        217 => {
            let _ = sub_225610(&[0_i64]);
            return Some(218);
        }
        218 => {
            let _ = sub_182f040(&[(l.v94 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294963904_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294962816_i64]) == 0_i64) { 219 } else { 356 });
        }
        219 => {
            return Some(220);
        }
        220 => {
            let _ = __writefsqword(&[4294962816_i64, -1_i64]);
            l.v96 = ((l.v94 as i64).wrapping_add(8_i64));
            return Some(if (__readfsqword(&[4294962824_i64]) == -1_i64) { 221 } else { 236 });
        }
        221 => {
            let _ = sub_12f89c0(&[(l.v294 as i64)]);
            return Some(if (0_i64 == 0_i64) { 222 } else { 233 });
        }
        222 => {
            l.v22 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 223 } else { 227 });
        }
        223 => {
            l.p_src = 0_i64;
            l.v97 = malloc(&[0_i64]);
            return Some(if (l.v97 == 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(149);
        }
        225 => {
            return Some(226);
        }
        226 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v22);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v97);
            let _ = memcpy(&[l.v97, l.p_src, l.v22]);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v22);
            return Some(228);
        }
        227 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            return Some(228);
        }
        228 => {
            l.v98 = sub_128e730(&[(l.v294 as i64), 0_i64, 0_i64, 1_i64]);
            return Some(if (l.v98 != 0_i64) { 229 } else { 232 });
        }
        229 => {
            return Some(if (_InterlockedDecrement64(&[(l.v301.wrapping_add(0_i64))]) == 0_i64) { 230 } else { 231 });
        }
        230 => {
            l.v100 = l.v98;
            l.v101 = l.v99;
            let _ = sub_15ef448(&[l.v301]);
            l.v99 = l.v101;
            l.v98 = l.v100;
            return Some(231);
        }
        231 => {
            let _ = ((l.v301.wrapping_add(0_i64)), l.v98);
            let _ = ((l.v301.wrapping_add(1_i64)), l.v99);
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            let _ = memcpy(&[0_i64, (l.v294 as i64), 1080_i64]);
            let _ = sub_bd2e00(&[l.v96]);
            let _ = memcpy(&[l.v96, 0_i64, 1080_i64]);
            return Some(if (__readfsqword(&[4294962824_i64]) == -1_i64) { 234 } else { 235 });
        }
        234 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            let _ = sub_bd3ac0(&[0_i64]);
            let _ = ((l.v250.wrapping_add(2_i64)), l.v269);
            let _ = (l.v250, l.v270);
            l.v253 = (_mm_shuffle_ps(&[(l.v271 as i64), 0_i64, 76_i64]) as i128);
            l.v251 = ((l.v271 as i64).wrapping_add(4_i64));
            l.v252 = 0_i64;
            l.ptrc = (0_i64 as i128);
            return Some(237);
        }
        237 => {
            return Some(if true { 238 } else { 243 });
        }
        238 => {
            let _ = sub_391930(&[(l.v294 as i64), l.v250]);
            return Some(if ((l.v298 as i64) == 2_i64) { 240 } else { 242 });
        }
        239 => {
            l.ptrc = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v102 as i64), (l.v103 as i64)]), _mm_and_ps(&[(l.v102 as i64), (l.ptrc as i64)])]) as i128);
            return Some(237);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part6(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpnlt_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtepi32_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_move_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd3cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd4850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(243);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v102 = (_mm_cmpunord_ss(&[(((l.v297 as i64) as u32) as i64), (((l.v297 as i64) as u32) as i64)]) as i128);
            l.v103 = ((l.ptrc as i64) as i128);
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), fmaxf(&[((l.ptrc as i64).wrapping_add(0_i64)), (l.v297 as i64)]));
            return Some(237);
        }
        243 => {
            l.p_src = 0_i64;
            let _ = sub_bd3cc0(&[0_i64]);
            l.v193 = ((((1.25_f64).to_bits() as i64).wrapping_mul((l.v219 as i64))) as f32);
            l.v239 = (((((l.v239 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = sub_1fa2470(&[((l.v219 as i64).wrapping_add((l.v219 as i64)))]);
            let _ = ((l.v250.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v250.wrapping_add(1_i64)), (l.v10 as i64));
            let _ = ((l.v250.wrapping_add(2_i64)), 1065353216_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), ((l.v10 as i64) | 4575657221408423936_i64));
            l.v104 = (0_i64 as i32);
            let _ = sub_bd4850(&[l.v96, (l.v231 as i64), 0_i64, 6_i64, 0_i64, ((((l.v235 as i64).wrapping_add(0_i64)) as u32) as i64), 0_i64]);
            l.v22 = (l.size as i64);
            l.v227 = (l.v96 as i32);
            return Some(if ((l.size as i64) == 0_i64) { 244 } else { 246 });
        }
        244 => {
            l.v106 = (0_i64.wrapping_add(1_i64));
            l.v110 = (1_i64 != 0_i64);
            return Some(251);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v105 = malloc(&[(l.size as i64)]);
            return Some(if (l.v105 == 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(149);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v106 = l.v105;
            let _ = memcpy(&[l.v105, l.v209, (l.size as i64)]);
            return Some(if (((l.size as i64) != 1_i64) && ((l.v106.wrapping_add(1_i64)) <= -65_i64)) { 250 } else { 347 });
        }
        250 => {
            l.v110 = (0_i64 != 0_i64);
            l.v104 = ((l.size as i64) as i32);
            return Some(251);
        }
        251 => {
            l.v111 = (l.v237 as u64);
            l.v247 = (sub_1fa2470(&[(l.v237.wrapping_sub((((0.5_f64).to_bits() as i64).wrapping_mul(((l.ptrc as i64).wrapping_add(0_i64))))))]) as f32);
            let _ = sub_bd4850(&[l.v96, (l.v231 as i64), l.v106, (l.v104 as i64), 2_i64, ((((l.v235 as i64).wrapping_add(0_i64)) as u32) as i64), l.v250]);
            return Some(if (!((l.v110 as i64) != 0_i64)) { 252 } else { 253 });
        }
        252 => {
            let _ = free(&[l.v106]);
            return Some(253);
        }
        253 => {
            l.v112 = (((l.v193 as i64).wrapping_add((l.v193 as i64))) as f32);
            l.v113 = (fmaxf(&[({ let _d = ((3.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v219 as i64).wrapping_div(_d) } }), ((1.0_f64).to_bits() as i64)]) as f32);
            l.v114 = (((l.v193 as i64).wrapping_add((l.v193 as i64))) as i32);
            return Some(if (((l.v193 as i64).wrapping_add((l.v193 as i64))) > ((2147483500.0_f64).to_bits() as i64)) { 254 } else { 255 });
        }
        254 => {
            l.v114 = (2147483647_i64 as i32);
            return Some(255);
        }
        255 => {
            l.v194 = (((l.v193 as i64).wrapping_add((l.v193 as i64))) as f32);
            l.v115 = (((l.v113 as i64).wrapping_add((l.v112 as i64))) as f32);
            l.v116 = ((l.v115 as i64) as i32);
            return Some(if ((l.v115 as i64) > ((2147483500.0_f64).to_bits() as i64)) { 256 } else { 257 });
        }
        256 => {
            l.v116 = (2147483647_i64 as i32);
            return Some(257);
        }
        257 => {
            l.v245 = ((l.v116 as i64) as i32);
            return Some(if (((l.v114 as i64) < (l.v116 as i64)) && (l.v237 > 0_i64)) { 258 } else { 273 });
        }
        258 => {
            l.v117 = (0_i64 as i128);
            let _ = (((l.v117 as i64).wrapping_add(0_i64)), ({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((((((((l.v235 as i64).wrapping_add(0_i64)) as u32) as i64) as u64) >> 8) as u8) as i64).wrapping_div(_d) } }));
            return Some(if (((l.v117 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 259 } else { 272 });
        }
        259 => {
            l.v118 = (1065353216_i64 as i128);
            let _ = (((l.v118 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v117 as i64).wrapping_add(0_i64)))));
            let _ = (l.v248, _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v117 as i64), (l.v117 as i64), 0_i64]), _mm_cvtepi32_ps(&[_mm_insert_epi16(&[_mm_cvtsi32_si128(&[((((l.v235 as i64).wrapping_add(0_i64)) as u8) as i64)]), ((((((l.v235 as i64).wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), 2_i64])])]));
            let _ = (l.v243, (((((((l.v235 as i64).wrapping_add(0_i64)) as u64) >> 16) as u8) as i64).wrapping_mul(((l.v117 as i64).wrapping_add(0_i64)))));
            l.v119 = ((l.v231 as i64).wrapping_add(1_i64));
            l.v120 = (l.v232 as u64);
            l.v260 = (_mm_shuffle_ps(&[(l.v118 as i64), (l.v118 as i64), 0_i64]) as i128);
            l.v230 = ((4_i64.wrapping_mul((l.v237.wrapping_mul((l.v114 as i64))))) as u32);
            l.v244 = ((4_i64.wrapping_mul(l.v237)) as i32);
            l.v259 = ((l.v117 as i64) as i128);
            l.v258 = ((l.v118 as i64) as i128);
            l.v242 = l.v232;
            return Some(260);
        }
        260 => {
            l.v246 = ((l.v114 as i64) as i32);
            return Some(if (((l.v114 as i64) >= 0_i64) && ((l.v114 as i64) < (l.v195 as i64))) { 261 } else { 270 });
        }
        261 => {
            l.v121 = ((l.v230 as i64) as u32);
            l.v122 = (0_i64 as u64);
            return Some(262);
        }
        262 => {
            return Some(if ((l.v122 as i64) < (l.v111 as i64)) { 263 } else { 268 });
        }
        263 => {
            l.v123 = (((l.v121 as i64).wrapping_add(4_i64)) as u64);
            return Some(if ((l.v123 as i64) > (l.v120 as i64)) { 264 } else { 265 });
        }
        264 => {
            let _ = sub_172550(&[(l.v121 as i64), (l.v123 as i64), (l.v120 as i64), 0_i64]);
            return Some(265);
        }
        265 => {
            l.v124 = (0_i64 as i128);
            let _ = (((l.v124 as i64).wrapping_add(0_i64)), ({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v119.wrapping_add(((l.v121 as i64).wrapping_add(3_i64)))).wrapping_div(_d) } }));
            l.v125 = ((l.v118 as i64) as i128);
            let _ = (((l.v125 as i64).wrapping_add(0_i64)), ((((l.v118 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v124 as i64).wrapping_add(0_i64)))).wrapping_add(((l.v117 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v125 as i64).wrapping_add(0_i64)) > ((0.0_f64).to_bits() as i64)) { 266 } else { 267 });
        }
        266 => {
            l.v215 = ((l.v124 as i64) as i128);
            l.v199 = ((l.v125 as i64) as i128);
            l.v126 = (sub_1fa2330(&[({ let _d = ((l.v125 as i64).wrapping_add(0_i64)); if _d == 0 { 0_i64 } else { ((((l.v119.wrapping_add(((l.v121 as i64).wrapping_add(2_i64)))).wrapping_mul(((l.v124 as i64).wrapping_add(0_i64)))).wrapping_mul(((l.v118 as i64).wrapping_add(0_i64)))).wrapping_add(l.v243)).wrapping_div(_d) } })]) as f32);
            l.v127 = (0_i64 as i128);
            let _ = ((l.v127 as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (l.v126 as i64)]));
            let _ = (l.v210, (l.v127 as i64));
            let _ = (((l.v128 as i64).wrapping_add(0_i64)), sub_1fa2330(&[(((l.v199 as i64).wrapping_add(0_i64)).wrapping_mul(((255.0_f64).to_bits() as i64)))]));
            l.v249 = ((l.v128 as i64) as i128);
            l.v216 = (_mm_div_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v215 as i64), (l.v215 as i64), 0_i64]), _mm_cvtepi32_ps(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v119.wrapping_add((l.v121 as i64)))]), 0_i64]), 0_i64])])]), (l.v260 as i64)]), l.v248]), _mm_shuffle_ps(&[(l.v199 as i64), (l.v199 as i64), 0_i64])]) as i128);
            let _ = (((l.v129 as i64).wrapping_add(0_i64)), sub_1fa2330(&[((l.v216 as i64).wrapping_add(0_i64))]));
            l.v200 = ((l.v129 as i64) as i128);
            let _ = (((l.v130 as i64).wrapping_add(0_i64)), sub_1fa2330(&[(_mm_shuffle_ps(&[(l.v216 as i64), (l.v216 as i64), 85_i64]).wrapping_add(0_i64))]));
            l.v118 = ((l.v258 as i64) as i128);
            l.v131 = (_mm_unpacklo_ps(&[(l.v200 as i64), (l.v130 as i64)]) as i128);
            l.v132 = (_mm_min_ps(&[0_i64, _mm_movelh_ps(&[_mm_and_ps(&[_mm_cmpnlt_ps(&[_mm_move_epi64(&[(l.v131 as i64)]), 0_i64]), (l.v131 as i64)]), _mm_unpacklo_ps(&[l.v210, (l.v249 as i64)])])]) as i128);
            let _ = (((l.v117 as i64).wrapping_add(0_i64)), ((l.v259 as i64).wrapping_add(0_i64)));
            let _ = ((l.v119.wrapping_add((l.v121 as i64))), (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v132 as i64).wrapping_add(0_i64))])]) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v132 as i64), (l.v132 as i64), 85_i64]).wrapping_add(0_i64))])]).wrapping_shl((8_i64 as u32))) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), _mm_unpackhi_pd(&[(l.v132 as i64), (l.v132 as i64)])])]).wrapping_shl((16_i64 as u32))) | (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v132 as i64), (l.v132 as i64), 255_i64]).wrapping_add(0_i64))])]).wrapping_shl((24_i64 as u32)))))));
            l.v120 = (l.v242 as u64);
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v122 = (l.v122 as i64).wrapping_add(1_i64) as u64;
            l.v121 = ((l.v121 as i64).wrapping_add(4_i64) as u32);
            return Some(if ((l.v111 as i64) != (l.v122 as i64)) { 262 } else { 269 });
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v114 = (((l.v246 as i64).wrapping_add(1_i64)) as i32);
            l.v230 = ((l.v230 as i64).wrapping_add((l.v244 as i64)) as u32);
            return Some(if (((l.v246 as i64).wrapping_add(1_i64)) != (l.v245 as i64)) { 260 } else { 271 });
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if ((l.v324 as i64) != 0_i64) { 274 } else { 282 });
        }
        274 => {
            l.ptrd = ((((l.ptrc as i64).wrapping_add(0_i64)).wrapping_mul(((1.2_f64).to_bits() as i64))) as f32);
            l.v133 = ((l.v323 as i64).wrapping_add(1_i64));
            l.v223 = ((((l.v219 as i64).wrapping_add((l.v219 as i64))).wrapping_add((l.v194 as i64))) as f32);
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v211 = (((l.v323 as i64).wrapping_add(1_i64)).wrapping_add((48_i64.wrapping_mul((l.v324 as i64)))));
            l.v134 = 1_i64;
            return Some(275);
        }
        275 => {
            l.v261 = l.v133;
            l.v262 = l.v134;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v262);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v261);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v294 as i64), 0_i64, 0_i64]);
            l.v135 = ((l.v294 as i64).wrapping_add(1_i64));
            l.v136 = ((l.v295 as i64) as i32);
            l.v137 = (l.v294 as i64);
            let _ = sub_1fa2470(&[(l.v223 as i64)]);
            let _ = sub_bd4850(&[(l.v227 as i64), (l.v231 as i64), l.v135, (l.v136 as i64), 0_i64, ((((l.v235 as i64).wrapping_add(0_i64)) as u32) as i64), l.v250]);
            return Some(if (l.v137 != 0_i64) { 276 } else { 277 });
        }
        276 => {
            let _ = free(&[l.v135]);
            return Some(277);
        }
        277 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = sub_bd4850(&[(l.v227 as i64), (l.v231 as i64), (l.v133.wrapping_add(32_i64)), (l.v133.wrapping_add(40_i64)), 2_i64, ((((l.v235 as i64).wrapping_add(0_i64)) as u32) as i64), l.v250]);
            l.v223 = (((l.v223 as i64).wrapping_add((l.ptrd as i64))) as f32);
            return Some(if ((l.v223 as i64) > (l.v195 as i64)) { 278 } else { 280 });
        }
        278 => {
            return Some(281);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part7(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60cae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a1020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_903f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c51210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v133 = (l.v133 as i64).wrapping_add(48_i64);
            l.v134 = (l.v134 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v133 != l.v211) { 275 } else { 281 });
        }
        281 => {
            return Some(282);
        }
        282 => {
            let _ = __incfsqword(&[4294962816_i64]);
            let _ = (0_i64, (l.v231 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v232);
            l.v138 = malloc(&[56_i64]);
            return Some(if (l.v138 == 0_i64) { 283 } else { 284 });
        }
        283 => {
            let _ = sub_16c986(&[8_i64, 56_i64]);
            return Some(284);
        }
        284 => {
            l.v139 = l.v138;
            let _ = ((l.v138.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v138.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v138.wrapping_add(1_i64)), _mm_load_si128(&[0_i64]));
            let _ = (((l.v138.wrapping_add(2_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (((l.v138.wrapping_add(2_i64)).wrapping_add(2_i64)), l.v237);
            let _ = (((l.v138.wrapping_add(2_i64)).wrapping_add(3_i64)), (l.v195 as i64));
            let _ = (((l.v138.wrapping_add(3_i64)).wrapping_add(0_i64)), 0_i64);
            l.v20 = ((l.size as i64) as u64);
            l.v21 = ((l.n as i64) as u64);
            return Some(if ((l.a2.wrapping_add(12_i64)) != 0_i64) { 285 } else { 307 });
        }
        285 => {
            l.v140 = ((l.v240 as i64) as u64);
            l.v141 = (sub_5891a0(&[(l.a2.wrapping_add(13_i64)), (l.a2.wrapping_add(14_i64)), (l.v240 as i64)]) as u64);
            l.v143 = (l.a2.wrapping_add(9_i64));
            l.v144 = (l.a2.wrapping_add(10_i64));
            l.v145 = (_mm_cvtsi32_si128(&[((l.v141 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v146 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v145 as i64), (l.v145 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(286);
        }
        286 => {
            return Some(if true { 287 } else { 296 });
        }
        287 => {
            l.v148 = ((l.v144 & (l.v141 as i64)) as u64);
            l.v149 = (_mm_loadu_si128(&[(l.v143.wrapping_add((l.v148 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v149 as i64), (l.v146 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 289 } else { 291 });
        }
        288 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(286);
        }
        289 => {
            return Some(296);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v149 as i64), -1_i64])]) != 0_i64) { 293 } else { 295 });
        }
        293 => {
            return Some(308);
        }
        294 => {
            return Some(295);
        }
        295 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v141 = ((l.i.wrapping_add(((l.v148 as i64).wrapping_add(16_i64)))) as u64);
            return Some(286);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(if true { 298 } else { 305 });
        }
        298 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul((l.v144 & ((l.v148 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v140 as i64) == (l.v143.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 299 } else { 301 });
        }
        299 => {
            return Some(305);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v151 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v151 = ((((((l.v151 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v151 as i64));
            return Some(if ((l.v151 as i64) == 0_i64) { 302 } else { 304 });
        }
        302 => {
            return Some(292);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(297);
        }
        305 => {
            let _ = sub_c51210(&[l.v236, (l.v143.wrapping_sub((0_i64.wrapping_sub(8_i64)))), (l.v143.wrapping_sub((0_i64.wrapping_sub(4_i64)))), (l.v139.wrapping_add(1_i64)), (l.v146 as i64), 0_i64]);
            return Some(310);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v152 = (l.v254 as u64);
            return Some(if ((l.a3.wrapping_add(808_i64)) <= l.v254) { 309 } else { 314 });
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(if (_InterlockedDecrement64(&[l.v139]) == 0_i64) { 311 } else { 312 });
        }
        311 => {
            let _ = sub_903f50(&[l.v139]);
            return Some(312);
        }
        312 => {
            return Some(338);
        }
        313 => {
            return Some(314);
        }
        314 => {
            let _ = sub_7a1020(&[0_i64, ((l.a3.wrapping_add(800_i64)).wrapping_add((1320_i64.wrapping_mul(l.v254))))]);
            let _ = memcpy(&[(l.v294 as i64), 0_i64, 1320_i64]);
            let _ = sub_60cae0(&[0_i64, (l.v294 as i64), l.v153, (l.v154 as i64), (l.v155 as i64)]);
            l.v275 = (0_i64 as i8);
            l.v156 = l.v274;
            return Some(if ((l.v274 != 0_i64) && (_InterlockedDecrement64(&[l.v274]) == 0_i64)) { 315 } else { 316 });
        }
        315 => {
            let _ = sub_903f50(&[l.v156]);
            return Some(316);
        }
        316 => {
            l.v274 = l.v139;
            let _ = ((l.v231 as i64), (l.v240 as i64));
            let _ = (((l.v231 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v250, 0_i64, (l.v231 as i64)]);
            return Some(if (((l.v272 as i64).wrapping_add(0_i64)) > 0_i64) { 317 } else { 318 });
        }
        317 => {
            let _ = free(&[((l.v272 as i64).wrapping_add(1_i64))]);
            return Some(318);
        }
        318 => {
            l.v273 = (l.v250.wrapping_add(4_i64));
            l.v272 = (_mm_loadu_si128(&[l.v250]) as i128);
            l.v160 = 8_i64;
            return Some(if ((l.v313 as i64) >= 2_i64) { 319 } else { 320 });
        }
        319 => {
            l.v160 = ((l.v313 as i64).wrapping_sub(2_i64));
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part8(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30c7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_612b40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a1200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a1290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a1430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7a14e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c12550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c19ce0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c7cc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c8b940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2a464 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(if (l.v160 == 3_i64) { 321 } else { 336 });
        }
        321 => {
            l.v171 = ((l.v314 as i64) as f32);
            l.v172 = ((l.v315 as i64) as f32);
            l.v173 = ((l.v316 as i64) as f32);
            l.v174 = ((l.v317 as i64) as f32);
            l.v175 = ((l.v318 as i64) as f32);
            l.v176 = ((l.v319 as i64) as f32);
            l.v177 = ((l.v320 as i64) as f32);
            l.v178 = ((l.v321 as i64) as f32);
            let _ = sub_c19ce0(&[(l.v263 as i64), l.v236, 0_i64, (l.v171 as i64), (l.v172 as i64), (l.v173 as i64), (l.v174 as i64), (l.v175 as i64), (l.v176 as i64), (l.v177 as i64), (l.v178 as i64)]);
            return Some(if ((l.v263 as i64) != -1_i64) { 322 } else { 335 });
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v183 = l.a2;
            l.j = ((l.a2.wrapping_add(2_i64)) as u64);
            return Some(324);
        }
        324 => {
            return Some(if ((l.j as i64) <= (l.v152 as i64)) { 325 } else { 331 });
        }
        325 => {
            return Some(if ((l.j as i64) == l.v183) { 327 } else { 328 });
        }
        326 => {
            let _ = ((l.v183.wrapping_add(5_i64)), (l.v189.wrapping_add(1_i64)));
            return Some(324);
        }
        327 => {
            let _ = sub_18d620(&[l.v183, (l.v170 as i64), (l.v179 as i64), (l.v180 as i64)]);
            l.v183 = l.a2;
            return Some(328);
        }
        328 => {
            // field: SceneSlot::generations (Vec<u32> @ +48)
            let _ = (((l.v183.wrapping_add(1_i64)).wrapping_add((48_i64.wrapping_mul(0_i64)))), -2_i64);
            let _ = ((l.v183.wrapping_add(2_i64)), (l.j as i64));
            l.v189 = (l.v183.wrapping_add(5_i64));
            return Some(if (l.v189 == (l.v183.wrapping_add(3_i64))) { 329 } else { 330 });
        }
        329 => {
            let _ = sub_d2a464(&[(l.a2.wrapping_add(3_i64))]);
            l.v183 = l.a2;
            l.j = ((l.a2.wrapping_add(2_i64)) as u64);
            return Some(330);
        }
        330 => {
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = (((l.v183.wrapping_add(4_i64)).wrapping_add((16_i64.wrapping_mul(l.v189)))), 0_i64);
            return Some(324);
        }
        331 => {
            l.v185 = (48_i64.wrapping_mul((l.v152 as i64)));
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v186 = ((l.v183.wrapping_add(1_i64)).wrapping_add((48_i64.wrapping_mul((l.v152 as i64)))));
            return Some(if (l.v186 > 0_i64) { 332 } else { 333 });
        }
        332 => {
            let _ = free(&[(l.v186.wrapping_add(8_i64))]);
            return Some(333);
        }
        333 => {
            l.v187 = ((l.v263 as i64) as i128);
            l.v188 = (_mm_loadu_si128(&[(l.v264 as i64)]) as i128);
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v186.wrapping_add(32_i64)), _mm_loadu_si128(&[(l.v265 as i64)]));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v186.wrapping_add(16_i64)), (l.v188 as i64));
            let _ = (l.v186, (l.v187 as i64));
            let _ = sub_612930(&[0_i64, l.v168, l.v166, l.v185, l.v169]);
            let _ = sub_612b40(&[(l.v294 as i64)]);
            let _ = sub_7a1430(&[l.v322]);
            let _ = sub_7a14e0(&[l.dest]);
            return None;
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(341);
        }
        336 => {
            return Some(if (l.v160 != 4_i64) { 337 } else { 340 });
        }
        337 => {
            let _ = sub_612930(&[0_i64, l.v158, l.v157, ((l.v313 as i64).wrapping_sub(2_i64)), l.v159]);
            let _ = sub_612b40(&[(l.v294 as i64)]);
            return Some(338);
        }
        338 => {
            let _ = sub_7a1430(&[l.v322]);
            return Some(44);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v161 = ((l.v314 as i64) as f32);
            l.v162 = ((l.v315 as i64) as f32);
            l.v163 = ((l.v316 as i64) as f32);
            l.v164 = ((l.v317 as i64) as f32);
            l.v165 = ((l.v318 as i64) as f32);
            let _ = sub_c12550(&[((l.v263 as i64).wrapping_add(8_i64)), l.v236, 0_i64, (l.v161 as i64), (l.v162 as i64), (l.v163 as i64), (l.v164 as i64), (l.v165 as i64)]);
            let _ = ((l.v263 as i64), -1_i64);
            return Some(341);
        }
        341 => {
            l.v181 = sub_c8b940(&[l.v236, l.v168, l.v166, l.v167, l.v169, (l.v170 as i64)]);
            l.v182 = sub_c7cc10(&[l.v181, DWORD2(&[(l.v263 as i64)]), ((((l.v263 as i64) as u64) >> 32) as i64)]);
            return Some(if (l.v182 != 0_i64) { 342 } else { 345 });
        }
        342 => {
            let _ = sub_7a1200(&[(l.v231 as i64), l.v182]);
            return Some(if ((l.v231 as i64) != 0_i64) { 343 } else { 344 });
        }
        343 => {
            let _ = sub_7a1290(&[l.v250, (l.a2.wrapping_add(9_i64)), (l.v240 as i64), DWORD1(&[(l.v231 as i64)]), DWORD2(&[(l.v231 as i64)])]);
            return Some(344);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(323);
        }
        346 => {
            return Some(347);
        }
        347 => {
            let _ = sub_30c7e0(&[0_i64, l.v106]);
            l.v107 = (((l.size as i64).wrapping_sub(1_i64)) as u64);
            l.v108 = (0_i64.wrapping_add(0_i64));
            l.v109 = (0_i64.wrapping_add(2_i64));
            return Some(if (((l.size as i64).wrapping_sub(1_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_add(2_i64))))) { 348 } else { 349 });
        }
        348 => {
            let _ = sub_1b97a0(&[0_i64, (0_i64.wrapping_add(2_i64)), (l.v107 as i64), 1_i64, 1_i64]);
            l.v108 = (0_i64.wrapping_add(0_i64));
            l.v109 = (0_i64.wrapping_add(2_i64));
            return Some(353);
        }
        349 => {
            return Some(if ((l.size as i64) == 1_i64) { 350 } else { 352 });
        }
        350 => {
            l.v96 = (0_i64.wrapping_add(1_i64));
            return Some(354);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v96 = (0_i64.wrapping_add(1_i64));
            let _ = memcpy(&[((0_i64.wrapping_add(1_i64)).wrapping_add(l.v109)), (l.v106.wrapping_add(1_i64)), (l.v107 as i64)]);
            return Some(354);
        }
        354 => {
            l.v104 = (((l.v107 as i64).wrapping_add(l.v109)) as i32);
            let _ = free(&[l.v106]);
            l.v110 = ((if (l.v108 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v106 = l.v96;
            l.v96 = (((((l.v96 as i64) >> 32) << 32) | (((l.v227 as i64) as u32) as i64)));
            return Some(251);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(361);
        }
        357 => {
            return Some(if (__readfsqword(&[4294962816_i64]) == 0_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(220);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x79d450 | source=crates/kr-render/src/canvas_text.rs:65 | blocks=360..374
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_79d450_part9(l: &mut Locals79D450, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_79f7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(362);
        }
        362 => {
            return Some(368);
        }
        363 => {
            l.v65 = ((({ let _d = (l.v64 as i64); if _d == 0 { 0_i64 } else { ((l.v63 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }).wrapping_mul(((1024.0_f64).to_bits() as i64))) as f32);
            l.v66 = (0_i64 as i32);
            return Some(if ((l.v65 as i64) >= ((0.0_f64).to_bits() as i64)) { 364 } else { 365 });
        }
        364 => {
            l.v66 = ((l.v65 as i64) as i32);
            return Some(365);
        }
        365 => {
            l.v67 = (-1_i64 as i32);
            return Some(if ((l.v65 as i64) <= ((4294967000.0_f64).to_bits() as i64)) { 366 } else { 367 });
        }
        366 => {
            l.v67 = ((l.v66 as i64) as i32);
            return Some(367);
        }
        367 => {
            l.v68 = ((if ((l.v67 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v67 as i64)));
            return Some(368);
        }
        368 => {
            l.v72 = (1024_i64 as i32);
            return Some(168);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v59 = malloc(&[(l.n as i64)]);
            return Some(if (l.v59 != 0_i64) { 371 } else { 373 });
        }
        371 => {
            l.v55 = l.v59;
            let _ = memcpy(&[l.v59, l.v238, (l.n as i64)]);
            l.v58 = ((l.n as i64) as u64);
            return Some(156);
        }
        372 => {
            return Some(373);
        }
        373 => {
            let _ = sub_16c973(&[1_i64, (l.n as i64)]);
            let _ = sub_79f7e0(&[l.v191, l.v192]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x79d450 | size=9104B | source=crates/kr-render/src/canvas_text.rs:65
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_79d450(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: i64) {
    let mut l = Locals79D450 {
        a1,
        a2,
        a3,
        a4,
        a5,
        dest: 0_i64,
        i: 0_i64,
        j: 0_u64,
        n: 0_u64,
        p_src: 0_i64,
        ptr: 0_i64,
        ptra: 0_i64,
        ptrb: 0_u64,
        ptrc: 0_i128,
        ptrd: 0.0_f32,
        size: 0_u64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i32,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i64,
        v110: false,
        v111: 0_u64,
        v112: 0.0_f32,
        v113: 0.0_f32,
        v114: 0_i32,
        v115: 0.0_f32,
        v116: 0_i32,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_u32,
        v122: 0_u64,
        v123: 0_u64,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0.0_f32,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i32,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_u64,
        v141: 0_u64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i128,
        v146: 0_i128,
        v148: 0_u64,
        v149: 0_i128,
        v15: 0_i64,
        v151: 0_i32,
        v152: 0_u64,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i8,
        v160: 0_i64,
        v161: 0.0_f32,
        v162: 0.0_f32,
        v163: 0.0_f32,
        v164: 0.0_f32,
        v165: 0.0_f32,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i8,
        v170: 0.0_f64,
        v171: 0.0_f32,
        v172: 0.0_f32,
        v173: 0.0_f32,
        v174: 0.0_f32,
        v175: 0.0_f32,
        v176: 0.0_f32,
        v177: 0.0_f32,
        v178: 0.0_f32,
        v179: 0.0_f64,
        v18: 0_i64,
        v180: 0.0_f64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0.0_f32,
        v194: 0.0_f32,
        v195: 0_i32,
        v196: 0_u64,
        v197: 0_i64,
        v198: 0_i128,
        v199: 0_i128,
        v20: 0_u64,
        v200: 0_i128,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_u64,
        v213: 0_u64,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i128,
        v218: 0.0_f64,
        v219: 0.0_f32,
        v22: 0_i64,
        v220: 0_i32,
        v221: 0_i128,
        v222: 0_i64,
        v223: 0.0_f32,
        v226: 0.0_f64,
        v227: 0_i32,
        v228: 0_i64,
        v23: 0_i64,
        v230: 0_u32,
        v231: 0_i128,
        v232: 0_i64,
        v233: 0_i32,
        v234: 0_i32,
        v235: 0_i128,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_u64,
        v241: 0_u64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i32,
        v245: 0_i32,
        v246: 0_i32,
        v247: 0.0_f32,
        v248: 0_i64,
        v249: 0_i128,
        v25: false,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i128,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i128,
        v257: 0_u64,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i128,
        v264: 0_i128,
        v265: 0_i128,
        v266: 0_i128,
        v267: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i8,
        v276: 0_i64,
        v277: 0_u64,
        v278: 0_i64,
        v279: 0_u64,
        v28: 0_i16,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_u64,
        v285: 0_i64,
        v286: 0_i32,
        v287: 0_i32,
        v288: 0_i64,
        v289: 0_i128,
        v29: 0_i32,
        v290: 0_i64,
        v291: 0_i128,
        v292: 0_i64,
        v293: 0_i16,
        v294: 0_u128,
        v295: 0_i128,
        v296: 0_i64,
        v297: 0.0_f32,
        v298: 0_i8,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i8,
        v303: 0_i32,
        v304: 0_i32,
        v305: 0_i32,
        v306: 0_i64,
        v307: 0_i8,
        v308: 0_i8,
        v309: 0_i8,
        v31: 0_i64,
        v310: 0_i8,
        v311: 0_i8,
        v312: 0_i8,
        v313: 0_u64,
        v314: 0.0_f64,
        v315: 0.0_f64,
        v316: 0.0_f64,
        v317: 0.0_f64,
        v318: 0.0_f64,
        v319: 0.0_f64,
        v32: 0_u64,
        v320: 0.0_f64,
        v321: 0.0_f64,
        v322: 0_i64,
        v323: 0_i128,
        v324: 0_u64,
        v325: 0_u64,
        v326: 0_i64,
        v327: 0_u64,
        v328: 0_u64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_u64,
        v331: 0_u64,
        v332: 0.0_f32,
        v333: 0_i8,
        v334: 0_i8,
        v336: 0_u64,
        v337: 0_i64,
        v338: 0_u64,
        v339: 0_u64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_u64,
        v342: 0_u64,
        v343: 0_i64,
        v344: 0_u64,
        v345: 0_i32,
        v346: 0_i32,
        v347: 0_i128,
        v348: 0_i64,
        v349: 0_i128,
        v35: 0_i64,
        v350: 0_i128,
        v351: 0_i64,
        v352: 0_i128,
        v353: 0.0_f64,
        v354: 0_i8,
        v355: 0_i8,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i32,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i128,
        v51: 0_u64,
        v52: 0.0_f64,
        v53: 0_i128,
        v54: 0.0_f64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0.0_f32,
        v63: 0_i128,
        v64: 0.0_f32,
        v65: 0.0_f32,
        v66: 0_i32,
        v67: 0_i32,
        v68: 0_i64,
        v69: 0.0_f32,
        v7: 0_i64,
        v70: 0_i32,
        v71: 0_i32,
        v72: 0_i32,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_u32,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i32,
        v93: 0_i128,
        v94: 0_u64,
        v95: 0_u8,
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
            0 => sub_79d450_part0(&mut l, _pc),
            1 => sub_79d450_part1(&mut l, _pc),
            2 => sub_79d450_part2(&mut l, _pc),
            3 => sub_79d450_part3(&mut l, _pc),
            4 => sub_79d450_part4(&mut l, _pc),
            5 => sub_79d450_part5(&mut l, _pc),
            6 => sub_79d450_part6(&mut l, _pc),
            7 => sub_79d450_part7(&mut l, _pc),
            8 => sub_79d450_part8(&mut l, _pc),
            9 => sub_79d450_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

#[inline(never)]
fn panic_oob_canvas(idx: u64, len: u64, _loc: usize) -> ! {
    panic!("canvas_text index out of bounds: the len is {} but the index is {}", len, idx);
}

#[inline(never)]
fn panic_slice_oob_canvas(start: usize, end: usize, len: usize, _loc: usize) -> ! {
    panic!("canvas_text range {}..{} out of bounds for len {}", start, end, len);
}

// evidence=native-exact | addr=0xbd5250 | size=1095B | source=crates/kr-render/src/canvas_text.rs:65 | panic_locs=2
// attributed_module=kr_render::canvas_text | attr_crate=kr-render | attr_source=crates/kr-render/src/canvas_text.rs:65 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_bd5250(a1: *mut u8, a2: *const u8, a3: i32, a4: i32, a5: u32) -> u32 {
    use self::panic_oob_canvas as sub_172658;
    use self::panic_slice_oob_canvas as sub_172550;

    let glyph_w = (a2.add(32) as *const i32).read_unaligned();
    let is_color = a2.add(40).read();
    if (is_color | ((glyph_w == 0) as u8)) != 0 {
        return a5;
    }
    let glyph_h = (a2.add(36) as *const i32).read_unaligned();
    if glyph_h <= 0 || glyph_w <= 0 {
        return a5;
    }

    let mask_ptr = (a2.add(8) as *const u64).read_unaligned() as *const u8;
    let mask_len = (a2.add(16) as *const u64).read_unaligned() as usize;
    let bearing_x = (a2.add(24) as *const i32).read_unaligned();
    let bearing_y = (a2.add(28) as *const i32).read_unaligned();

    let dst_ptr = (a1.add(8) as *const u64).read_unaligned() as *mut u8;
    let dst_len = (a1.add(16) as *const u64).read_unaligned() as usize;
    let dst_w = (a1.add(24) as *const i32).read_unaligned();
    let dst_h = (a1.add(28) as *const i32).read_unaligned();

    let src_r = (a5 & 0xFF) as f32;
    let src_g = ((a5 >> 8) & 0xFF) as f32;
    let src_b = ((a5 >> 16) & 0xFF) as f32;
    let src_a = ((a5 >> 24) & 0xFF) as f32 / 255.0;

    let origin_x = a3.wrapping_add(bearing_x);
    let origin_y = a4.wrapping_sub(bearing_y);
    let row_stride = dst_w.wrapping_mul(4);
    let mut row_byte_off = (origin_y.wrapping_mul(dst_w).wrapping_add(origin_x)).wrapping_mul(4);
    let mut row_mask_idx = 0usize;
    let mut last_result = a5;

    for gy in 0..glyph_h {
        let py = origin_y.wrapping_add(gy);
        let mut px = origin_x;
        let mut byte_off = row_byte_off;
        let mut mask_idx = row_mask_idx;
        if py >= dst_h {
            for _ in 0..glyph_w {
                if mask_idx >= mask_len {
                    sub_172658(mask_idx as u64, mask_len as u64, 0x31BDAA8);
                }
                mask_idx += 1;
            }
            last_result = glyph_w as u32;
        } else {
            for _ in 0..glyph_w {
                if mask_idx >= mask_len {
                    sub_172658(mask_idx as u64, mask_len as u64, 0x31BDAA8);
                }
                let cov = mask_ptr.add(mask_idx).read();
                last_result = cov as u32;
                if cov != 0 && (py | px) >= 0 && px < dst_w {
                    let eff_a = (cov as f32 / 255.0) * src_a;
                    if eff_a > 0.0 {
                        let start = byte_off as u32 as usize;
                        let end = start.wrapping_add(4);
                        if end > dst_len {
                            sub_172550(start, end, dst_len, 0x31BDAC0);
                        }
                        let dst_r = dst_ptr.add(start).read() as f32;
                        let dst_g = dst_ptr.add(start + 1).read() as f32;
                        let dst_b = dst_ptr.add(start + 2).read() as f32;
                        let dst_a = dst_ptr.add(start + 3).read() as f32 / 255.0;
                        let inv_a = 1.0 - eff_a;
                        let out_a = inv_a * dst_a + eff_a;
                        if out_a > 0.0 {
                            let r = (((dst_r * dst_a) * inv_a + eff_a * src_r) / out_a).round().clamp(0.0, 255.0) as u8;
                            let g = (((dst_g * dst_a) * inv_a + eff_a * src_g) / out_a).round().clamp(0.0, 255.0) as u8;
                            let b = (((dst_b * dst_a) * inv_a + eff_a * src_b) / out_a).round().clamp(0.0, 255.0) as u8;
                            let a = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                            let packed = (r as u32) | ((g as u32) << 8) | ((b as u32) << 16) | ((a as u32) << 24);
                            (dst_ptr.add(start) as *mut u32).write_unaligned(packed);
                            last_result = start as u32;
                        }
                    }
                }
                byte_off = byte_off.wrapping_add(4);
                px = px.wrapping_add(1);
                mask_idx += 1;
            }
        }
        row_byte_off = row_byte_off.wrapping_add(row_stride);
        row_mask_idx += glyph_w as usize;
    }
    last_result
}

// evidence=native-exact | addr=0xbd4360 | size=1260B | source=crates/kr-render/src/canvas_text.rs:183 | panic_locs=1
// attributed_module=kr_render::canvas_text | attr_crate=kr-render | attr_source=crates/kr-render/src/canvas_text.rs:183 | confidence=high
pub fn sub_bd4360() {
    todo!()
}

// split-locals | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=1197 | chunks=30
#[allow(dead_code)]
struct Locals60CAE0 {
    a1: u64,
    a2: i64,
    a3: i64,
    a4: i128,
    a5: i128,
    dest: i64,
    i: u64,
    j: i64,
    k: u64,
    n: u64,
    na: u64,
    s1: i64,
    s1a: i64,
    s1b: f32,
    s1c: i64,
    size: u64,
    sizea: i64,
    sizeb: i128,
    sizec: i128,
    sized: f32,
    src: i64,
    srca: i64,
    srcb: i64,
    srcc: i32,
    srcd: i64,
    v10: i64,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: i128,
    v104: i128,
    v105: u64,
    v106: i128,
    v107: i64,
    v108: u64,
    v109: i128,
    v11: u64,
    v111: i64,
    v112: i64,
    v113: i32,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i128,
    v119: i128,
    v12: i64,
    v121: i64,
    v122: i64,
    v123: i128,
    v124: u64,
    v125: u8,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i32,
    v134: u64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i128,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i64,
    v143: u64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: u64,
    v148: i128,
    v149: i128,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: u64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: u64,
    v162: i64,
    v163: u64,
    v164: i32,
    v165: i64,
    v166: i32,
    v167: f32,
    v168: f32,
    v169: i64,
    v17: i64,
    v170: i32,
    v171: i32,
    v172: i32,
    v173: i64,
    v174: u64,
    v175: f32,
    v176: i128,
    v177: i64,
    v178: u64,
    v179: i64,
    v18: i128,
    v180: f32,
    v181: f32,
    v182: i64,
    v183: f32,
    v184: i64,
    v185: u64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: f32,
    v19: i128,
    v190: f32,
    v191: f32,
    v192: f32,
    v193: i64,
    v194: i128,
    v195: i128,
    v196: i128,
    v197: i64,
    v199: i64,
    v20: i32,
    v200: i128,
    v201: bool,
    v202: i64,
    v203: i64,
    v204: f32,
    v205: f32,
    v206: f32,
    v207: f32,
    v208: f32,
    v209: f32,
    v21: i128,
    v210: i64,
    v211: i64,
    v212: u64,
    v213: bool,
    v214: i64,
    v215: i64,
    v216: i32,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i128,
    v220: i64,
    v221: u64,
    v222: u64,
    v223: i64,
    v224: i32,
    v225: i8,
    v226: i64,
    v227: i8,
    v228: i64,
    v229: i64,
    v23: i32,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: u8,
    v235: u8,
    v236: i64,
    v237: i64,
    v238: f64,
    v239: bool,
    v24: i32,
    v240: i8,
    v241: i128,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: u64,
    v248: u64,
    v249: i64,
    v25: f64,
    v250: i32,
    v251: i8,
    v252: i64,
    v253: bool,
    v254: i64,
    v255: i8,
    v256: i64,
    v257: f64,
    v258: i64,
    v259: f64,
    v26: u32,
    v260: f64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: u64,
    v267: u64,
    v268: i64,
    v269: i32,
    v27: i32,
    v270: i8,
    v271: i64,
    v272: i8,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i128,
    v278: i128,
    v279: i64,
    v28: f64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: u64,
    v285: u64,
    v286: i64,
    v287: i32,
    v288: i8,
    v289: i64,
    v29: i128,
    v290: i64,
    v291: i8,
    v292: i64,
    v293: f64,
    v294: i64,
    v295: i64,
    v296: f64,
    v297: f64,
    v298: i64,
    v299: i64,
    v30: i64,
    v300: f64,
    v301: bool,
    v302: f64,
    v303: bool,
    v304: f64,
    v305: bool,
    v306: f64,
    v307: bool,
    v308: f64,
    v309: bool,
    v31: i64,
    v310: f64,
    v311: bool,
    v312: f64,
    v313: bool,
    v314: f64,
    v315: bool,
    v316: f64,
    v317: bool,
    v318: i8,
    v319: f64,
    v32: i64,
    v320: bool,
    v321: i32,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: f32,
    v327: i32,
    v328: f32,
    v329: f32,
    v33: i64,
    v330: f32,
    v331: f32,
    v332: f32,
    v333: f32,
    v334: f32,
    v335: f32,
    v336: f32,
    v337: f32,
    v338: f32,
    v339: f32,
    v34: i64,
    v340: f32,
    v341: f32,
    v342: f32,
    v343: f32,
    v344: f32,
    v345: f32,
    v346: f32,
    v347: f32,
    v348: f32,
    v349: f32,
    v350: f32,
    v351: f32,
    v352: f32,
    v353: f32,
    v354: f32,
    v355: f32,
    v356: f32,
    v358: f32,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: u64,
    v365: u64,
    v366: i64,
    v367: i32,
    v368: i8,
    v369: i64,
    v37: i32,
    v370: i64,
    v371: f32,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: u64,
    v378: u64,
    v379: i64,
    v38: i128,
    v380: i32,
    v381: i8,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: u64,
    v39: i128,
    v390: u64,
    v391: i64,
    v392: i32,
    v393: i8,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: f64,
    v40: u8,
    v400: bool,
    v401: i8,
    v402: i128,
    v403: i128,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: u64,
    v41: i64,
    v410: u64,
    v411: i64,
    v412: i32,
    v413: i8,
    v414: i64,
    v415: i64,
    v416: f32,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: u64,
    v420: i64,
    v421: i64,
    v422: u64,
    v423: u64,
    v424: i64,
    v425: i32,
    v426: i32,
    v427: i8,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i32,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: u64,
    v437: u64,
    v438: i64,
    v439: i32,
    v44: i64,
    v440: i8,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: f64,
    v446: bool,
    v447: i8,
    v448: i128,
    v449: i64,
    v45: i64,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: u64,
    v455: u64,
    v456: i64,
    v457: i32,
    v458: i8,
    v459: i64,
    v46: i8,
    v460: i8,
    v461: i64,
    v462: i64,
    v463: f64,
    v464: i128,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: u64,
    v471: u64,
    v472: i64,
    v473: i32,
    v474: i8,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: f64,
    v479: bool,
    v48: i64,
    v480: i64,
    v481: u64,
    v482: i128,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: u64,
    v489: u64,
    v49: i32,
    v490: i64,
    v491: i32,
    v492: i8,
    v493: i64,
    v494: i64,
    v495: f32,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: u64,
    v50: i128,
    v500: i64,
    v501: u64,
    v502: u64,
    v503: i64,
    v504: i32,
    v505: i8,
    v506: i64,
    v507: i64,
    v508: f32,
    v509: i64,
    v51: i32,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: u64,
    v515: u64,
    v516: i64,
    v517: i32,
    v518: i8,
    v519: i64,
    v52: i8,
    v520: i32,
    v521: i32,
    v522: i32,
    v523: i64,
    v524: i32,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: f64,
    v529: i64,
    v53: f64,
    v530: u8,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: f64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i32,
    v556: i64,
    v557: u8,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i8,
    v57: i128,
    v570: i8,
    v571: i8,
    v572: i8,
    v573: i32,
    v574: i64,
    v575: i64,
    v576: i64,
    v577: i64,
    v578: i32,
    v579: i32,
    v58: i64,
    v580: i32,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i8,
    v585: i64,
    v586: i32,
    v587: i64,
    v588: i32,
    v589: i8,
    v59: f64,
    v590: u32,
    v591: i32,
    v592: i8,
    v593: i8,
    v594: i8,
    v595: i8,
    v596: i8,
    v597: i8,
    v598: i8,
    v599: i8,
    v60: i64,
    v600: i8,
    v601: i8,
    v602: i8,
    v603: i8,
    v604: i8,
    v605: i8,
    v606: i8,
    v607: i8,
    v608: i8,
    v609: i8,
    v61: f64,
    v610: i8,
    v611: i8,
    v612: i8,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: f64,
    v617: i32,
    v62: f64,
    v623: u8,
    v624: i8,
    v625: i32,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i64,
    v63: f64,
    v630: i32,
    v631: f32,
    v632: i64,
    v633: u64,
    v634: i64,
    v635: f32,
    v636: u64,
    v64: f64,
    v641: i128,
    v642: f32,
    v643: i32,
    v644: i64,
    v645: i64,
    v646: u64,
    v647: u64,
    v648: i32,
    v649: u64,
    v65: f64,
    v650: i8,
    v651: i64,
    v652: i64,
    v658: i64,
    v659: i64,
    v66: i64,
    v662: f32,
    v663: f32,
    v664: i8,
    v665: bool,
    v666: i8,
    v667: i8,
    v668: u32,
    v669: i64,
    v67: f64,
    v670: f64,
    v671: i64,
    v672: u64,
    v673: f64,
    v674: i64,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: f64,
    v679: i64,
    v68: i64,
    v680: f32,
    v681: i32,
    v682: i32,
    v683: i32,
    v684: i32,
    v685: i32,
    v686: i128,
    v687: i64,
    v688: f64,
    v689: f64,
    v69: i64,
    v690: f64,
    v691: i64,
    v692: i64,
    v693: i64,
    v694: i64,
    v695: f64,
    v696: f64,
    v697: i64,
    v698: f64,
    v699: f64,
    v70: f64,
    v700: f64,
    v701: f64,
    v702: i64,
    v703: i64,
    v704: f32,
    v705: f32,
    v706: f32,
    v707: f32,
    v708: i32,
    v709: i128,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: i64,
    v714: i64,
    v715: i64,
    v716: i64,
    v717: i64,
    v718: f64,
    v719: i64,
    v72: i64,
    v720: i64,
    v721: i64,
    v722: i64,
    v723: i64,
    v724: f64,
    v725: i64,
    v726: f64,
    v727: i64,
    v728: f64,
    v729: i64,
    v73: i64,
    v730: f64,
    v731: f64,
    v732: f64,
    v733: f64,
    v734: f64,
    v735: i64,
    v736: f64,
    v737: i64,
    v738: f64,
    v739: f64,
    v74: i64,
    v740: i64,
    v741: f64,
    v742: i64,
    v743: f64,
    v744: i64,
    v745: f64,
    v746: i64,
    v747: i64,
    v748: i64,
    v749: f64,
    v75: i64,
    v750: f64,
    v751: i64,
    v752: f64,
    v753: f64,
    v754: f64,
    v755: i64,
    v756: f64,
    v757: i64,
    v758: f64,
    v759: i64,
    v76: i64,
    v760: f64,
    v761: i64,
    v762: f64,
    v763: i64,
    v764: f64,
    v765: f64,
    v766: i64,
    v767: f64,
    v768: f64,
    v769: f64,
    v77: i64,
    v770: f64,
    v771: i64,
    v772: i64,
    v773: f64,
    v774: i64,
    v775: f64,
    v776: i64,
    v777: f64,
    v778: i64,
    v779: i128,
    v78: i32,
    v780: i128,
    v781: i128,
    v782: i64,
    v783: i128,
    v784: i64,
    v785: i64,
    v786: i64,
    v787: i64,
    v788: i64,
    v789: i128,
    v79: i64,
    v790: i64,
    v791: u64,
    v793: i64,
    v794: i64,
    v795: i64,
    v796: u64,
    v797: u64,
    v798: i64,
    v799: u64,
    v8: i64,
    v80: i64,
    v800: f64,
    v801: u64,
    v802: f32,
    v803: i32,
    v804: i8,
    v805: i8,
    v806: i64,
    v807: i8,
    v809: i128,
    v81: u32,
    v810: i64,
    v811: i64,
    v812: i64,
    v813: i128,
    v814: i64,
    v815: i128,
    v816: i128,
    v817: i128,
    v818: i128,
    v819: i128,
    v82: f32,
    v820: i128,
    v821: i64,
    v822: i64,
    v824: i64,
    v825: i128,
    v827: i64,
    v828: i64,
    v829: i32,
    v83: i8,
    v830: i32,
    v831: i8,
    v832: i8,
    v833: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: u8,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i128,
    v93: i128,
    v94: f64,
    v95: i128,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part0(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    match pc {
        0 => {
            // __m256i ptr;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if ((l.a2.wrapping_add(70_i64)) == -1_i64) { 1 } else { 5 });
        }
        1 => {
            let _ = (l.v8, 0_i64);
            return Some(if ((l.a2.wrapping_add(73_i64)) == -1_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(13);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(19);
        }
        5 => {
            l.v8 = (l.a2.wrapping_add(72_i64));
            return Some(if (l.v8 != ((0.0_f64).to_bits() as i64)) { 6 } else { 15 });
        }
        6 => {
            l.v9 = (l.a2.wrapping_add(71_i64));
            l.v10 = malloc(&[(l.a2.wrapping_add(72_i64))]);
            return Some(if (l.v10 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(448);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v658 = l.v10;
            let _ = memcpy(&[l.v10, l.v9, l.v8]);
            return Some(if ((l.a2.wrapping_add(73_i64)) != -1_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(20);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v703 = -1_i64;
            return Some(27);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v658 = (0_i64.wrapping_add(1_i64));
            let _ = (l.v8, ((0.0_f64).to_bits() as i64));
            return Some(if ((l.a2.wrapping_add(73_i64)) == -1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(13);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v11 = ((l.a2.wrapping_add(75_i64)) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 21 } else { 25 });
        }
        21 => {
            l.v5 = (l.v8 as u64);
            l.v12 = (l.a2.wrapping_add(74_i64));
            l.v8 = (l.a2.wrapping_add(75_i64));
            l.v13 = malloc(&[(l.v11 as i64)]);
            return Some(if (l.v13 == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(448);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v716 = l.v13;
            l.v703 = l.v8;
            let _ = memcpy(&[l.v13, l.v12, l.v8]);
            l.v8 = (l.v5 as i64);
            return Some(26);
        }
        25 => {
            l.v716 = 1_i64;
            l.v703 = 0_i64;
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v611 = ((l.a2.wrapping_add(1154_i64)) as i8);
            l.v14 = (((((l.v14 as i64) >> 32) << 32) | (((l.a2.wrapping_add(1155_i64)) as u32) as i64)));
            l.v612 = ((l.a2.wrapping_add(1155_i64)) as i8);
            l.v15 = (l.a2.wrapping_add(121_i64));
            l.v539 = l.v8;
            return Some(if (l.v15 == 0_i64) { 28 } else { 33 });
        }
        28 => {
            let _ = (l.v8, 0_i64);
            l.v683 = (0_i64 as i32);
            // field: CFrag::vcolor ([f32; 4] @ +224)
            l.v239 = ((if ((l.a2.wrapping_add(224_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v778 = -1_i64;
            return Some(if (!((l.v239 as i64) != 0_i64)) { 29 } else { 31 });
        }
        29 => {
            return Some(61);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(41);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v16 = (l.a2.wrapping_add(122_i64));
            return Some(if (l.v16 < 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = sub_16c9a0(&[l.v16, l.a2, l.a3]);
            return Some(36);
        }
        36 => {
            return Some(if (l.v16 == 0_i64) { 37 } else { 54 });
        }
        37 => {
            l.v14 = (((((l.v14 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            l.v712 = 1_i64;
            let _ = (l.v8, ((0.0_f64).to_bits() as i64));
            l.v683 = (0_i64 as i32);
            // field: CFrag::vcolor ([f32; 4] @ +224)
            l.v239 = ((if ((l.a2.wrapping_add(224_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v778 = 0_i64;
            return Some(if (!((l.v239 as i64) != 0_i64)) { 38 } else { 40 });
        }
        38 => {
            return Some(61);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part1(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v14 = (((((l.v14 as i64) >> 32) << 32) | (((l.a2.wrapping_add(225_i64)) as u32) as i64)));
            let _ = (((l.a4 as i64).wrapping_add(0_i64)), ((((l.v14 as u64) >> 8) as u8) as i64));
            let _ = (((l.a5 as i64).wrapping_add(0_i64)), ((((l.v14 as u64) >> 16) as u8) as i64));
            l.v818 = (_mm_div_ps(&[_mm_unpacklo_ps(&[(l.a5 as i64), (l.a4 as i64)]), 0_i64]) as i128);
            l.v14 = (((((l.v14 as i64) >> 32) << 32) | ((l.v14 as u32) as i64)));
            l.v707 = (({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { l.v14.wrapping_div(_d) } }) as f32);
            l.v681 = (1_i64 as i32);
            return Some(if ((l.a2.wrapping_add(226_i64)) == 1_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(65);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if ((l.a2.wrapping_add(228_i64)) == 1_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(69);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v625 = (0_i64 as i32);
            l.v14 = (((((l.v14 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64)));
            l.v684 = (l.v14 as i32);
            return Some(if ((l.a2.wrapping_add(4_i64)) != 1_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(75);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(71);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v8 = (l.a2.wrapping_add(122_i64));
            l.v17 = malloc(&[l.v16]);
            return Some(if (l.v17 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(448);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v712 = l.v17;
            l.v14 = memcpy(&[l.v17, l.v15, l.v8]);
            l.v683 = (0_i64 as i32);
            // field: CFrag::vcolor ([f32; 4] @ +224)
            l.v239 = ((if ((l.a2.wrapping_add(224_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v778 = l.v8;
            return Some(if ((l.v239 as i64) != 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(41);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v681 = (0_i64 as i32);
            return Some(if ((l.a2.wrapping_add(226_i64)) != 1_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(45);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v14 = (((((l.v14 as i64) >> 32) << 32) | (((l.a2.wrapping_add(227_i64)) as u32) as i64)));
            l.v18 = (0_i64 as i128);
            let _ = (((l.v18 as i64).wrapping_add(0_i64)), ((((l.v14 as u64) >> 8) as u8) as i64));
            l.v19 = (0_i64 as i128);
            let _ = (((l.v19 as i64).wrapping_add(0_i64)), ((((l.v14 as u64) >> 16) as u8) as i64));
            l.v817 = (_mm_div_ps(&[_mm_unpacklo_ps(&[(l.v19 as i64), (l.v18 as i64)]), 0_i64]) as i128);
            l.v14 = (((((l.v14 as i64) >> 32) << 32) | ((l.v14 as u32) as i64)));
            l.v706 = (({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { l.v14.wrapping_div(_d) } }) as f32);
            l.v683 = (1_i64 as i32);
            return Some(if ((l.a2.wrapping_add(228_i64)) != 1_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(49);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v20 = ((l.a2.wrapping_add(229_i64)) as i32);
            l.v21 = (0_i64 as i128);
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), (((((l.v20 as i64) as u64) >> 8) as u8) as i64));
            l.v22 = (0_i64 as i128);
            let _ = (((l.v22 as i64).wrapping_add(0_i64)), (((((l.v20 as i64) as u64) >> 16) as u8) as i64));
            l.v789 = (_mm_div_ps(&[_mm_unpacklo_ps(&[(l.v22 as i64), (l.v21 as i64)]), 0_i64]) as i128);
            l.v20 = ((l.v20 as i64) as i32);
            l.v680 = (({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v20 as i64).wrapping_div(_d) } }) as f32);
            l.v625 = (1_i64 as i32);
            l.v20 = ((((((l.v20 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            l.v684 = ((l.v20 as i64) as i32);
            return Some(if ((l.a2.wrapping_add(4_i64)) == 1_i64) { 70 } else { 74 });
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v23 = (fmin(&[fmax(&[(l.a2.wrapping_add(3_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v24 = ((2_i64.wrapping_mul((if ((l.v23 as i64) == 2_i64) { 1_i64 } else { 0_i64 }))) as i32);
            return Some(if ((l.v23 as i64) == 1_i64) { 72 } else { 73 });
        }
        72 => {
            l.v24 = (1_i64 as i32);
            return Some(73);
        }
        73 => {
            l.v684 = ((l.v24 as i64) as i32);
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v25 = ((l.a2.wrapping_add(7_i64)) as f64);
            l.v682 = (fmin(&[fmax(&[(l.a2.wrapping_add(13_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v26 = ((l.a2.wrapping_add(1152_i64)) as u32);
            l.v690 = ((l.v25 as i64) as f64);
            return Some(if ((l.v26 as i64) != 0_i64) { 76 } else { 82 });
        }
        76 => {
            return Some(if ((l.v26 as i64) == 1_i64) { 77 } else { 78 });
        }
        77 => {
            l.v26 = ((((((l.v26 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as u32);
            l.v668 = ((l.v26 as i64) as u32);
            return Some(81);
        }
        78 => {
            l.v27 = (1_i64 as i32);
            return Some(if ((l.a2.wrapping_add(1153_i64)) < 5_i64) { 79 } else { 80 });
        }
        79 => {
            l.v27 = ((l.a2.wrapping_add(1153_i64)) as i32);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part2(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        80 => {
            l.v668 = ((l.v27 as i64) as u32);
            return Some(81);
        }
        81 => {
            return Some(83);
        }
        82 => {
            l.v668 = (1_i64 as u32);
            return Some(83);
        }
        83 => {
            l.v623 = (((l.a2.wrapping_add(6_i64)) & (if ((l.v25 as i64) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as u8);
            l.v689 = ((l.a2.wrapping_add(9_i64)) as f64);
            l.v688 = ((l.a2.wrapping_add(11_i64)) as f64);
            l.v766 = l.a2;
            l.v765 = ((l.a2.wrapping_add(1_i64)) as f64);
            l.v616 = ((l.a2.wrapping_add(123_i64)) as f64);
            l.v610 = ((l.a2.wrapping_add(1156_i64)) as i8);
            l.v609 = ((l.a2.wrapping_add(1181_i64)) as i8);
            l.v770 = ((l.a2.wrapping_add(124_i64)) as f64);
            l.v666 = ((l.a2.wrapping_add(1184_i64)) as i8);
            l.v776 = (l.a2.wrapping_add(4_i64));
            l.v775 = ((l.a2.wrapping_add(5_i64)) as f64);
            l.v777 = ((l.a2.wrapping_add(125_i64)) as f64);
            l.v768 = ((l.a2.wrapping_add(126_i64)) as f64);
            l.v769 = ((l.a2.wrapping_add(127_i64)) as f64);
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v767 = ((l.a2.wrapping_add(128_i64)) as f64);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v591 = ((l.a2.wrapping_add(16_i64)) as i32);
            // field: MeshIn::flags (u32 @ +20)
            l.v588 = ((l.a2.wrapping_add(20_i64)) as i32);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v579 = ((l.a2.wrapping_add(24_i64)) as i32);
            l.v570 = ((l.a2.wrapping_add(1157_i64)) as i8);
            l.v699 = ((l.a2.wrapping_add(129_i64)) as f64);
            l.v608 = ((l.a2.wrapping_add(1158_i64)) as i8);
            l.v607 = ((l.a2.wrapping_add(1159_i64)) as i8);
            l.v606 = ((l.a2.wrapping_add(1160_i64)) as i8);
            l.v605 = ((l.a2.wrapping_add(1161_i64)) as i8);
            l.v603 = ((l.a2.wrapping_add(1162_i64)) as i8);
            l.v702 = (l.a2.wrapping_add(14_i64));
            l.v764 = ((l.a2.wrapping_add(15_i64)) as f64);
            l.v774 = (l.a2.wrapping_add(16_i64));
            l.v773 = ((l.a2.wrapping_add(17_i64)) as f64);
            l.v604 = ((l.a2.wrapping_add(1163_i64)) as i8);
            l.v601 = ((l.a2.wrapping_add(1165_i64)) as i8);
            l.v589 = ((l.a2.wrapping_add(1183_i64)) as i8);
            // field: MeshOut::flags (u32 @ +36)
            l.v573 = ((l.a2.wrapping_add(36_i64)) as i32);
            l.v673 = ((l.a2.wrapping_add(19_i64)) as f64);
            l.v555 = ((l.a2.wrapping_add(286_i64)) as i32);
            l.v28 = ((l.a2.wrapping_add(21_i64)) as f64);
            l.v29 = ((l.a2.wrapping_add(23_i64)) as i128);
            l.v700 = ((l.a2.wrapping_add(23_i64)) as f64);
            l.v602 = ((l.a2.wrapping_add(1166_i64)) as i8);
            l.v771 = (l.a2.wrapping_add(20_i64));
            l.v772 = (l.a2.wrapping_add(22_i64));
            l.v30 = (l.a2.wrapping_add(130_i64));
            l.v717 = 0_i64;
            l.v701 = ((l.v28 as i64) as f64);
            return Some(if (l.v30 == 0_i64) { 84 } else { 89 });
        }
        84 => {
            l.v239 = ((if ((l.a2.wrapping_add(230_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v763 = 0_i64;
            return Some(if (!((l.v239 as i64) != 0_i64)) { 85 } else { 87 });
        }
        85 => {
            return Some(111);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(109);
        }
        88 => {
            return Some(89);
        }
        89 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v5 = ((l.v30.wrapping_add(32_i64)) as u64);
            return Some(if ((l.v5 as i64) == ((0.0_f64).to_bits() as i64)) { 90 } else { 95 });
        }
        90 => {
            l.v33 = 4_i64;
            l.v36 = malloc(&[40_i64]);
            return Some(if (l.v36 != 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(107);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = sub_16c986(&[8_i64, 40_i64]);
            return Some(95);
        }
        95 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v31 = (l.v30.wrapping_add(24_i64));
            l.v8 = (24_i64.wrapping_mul((l.v5 as i64)));
            l.v32 = malloc(&[(24_i64.wrapping_mul((l.v5 as i64)))]);
            return Some(if (l.v32 == 0_i64) { 96 } else { 99 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = sub_16c973(&[4_i64, l.v8]);
            return Some(322);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v33 = l.v32;
            l.v34 = 16_i64;
            l.i = ((l.v5 as i64) as u64);
            return Some(100);
        }
        100 => {
            return Some(if ((l.i as i64) != 0_i64) { 101 } else { 103 });
        }
        101 => {
            let _ = ((l.v33.wrapping_add((l.v34.wrapping_sub(16_i64)))), _mm_unpacklo_pd(&[_mm_cvtpd_ps(&[(l.v31.wrapping_add(((2_i64.wrapping_mul(l.v34)).wrapping_sub(32_i64))))]), _mm_cvtpd_ps(&[(l.v31.wrapping_add(((2_i64.wrapping_mul(l.v34)).wrapping_sub(16_i64))))])]));
            let _ = ((l.v33.wrapping_add(l.v34)), (l.v31.wrapping_add((2_i64.wrapping_mul(l.v34)))));
            l.v34 = (l.v34 as i64).wrapping_add(24_i64);
            return Some(100);
        }
        102 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as u64;
            return Some(100);
        }
        103 => {
            l.v36 = malloc(&[40_i64]);
            return Some(if (l.v36 == 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(94);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = (l.v36, 1_i64);
            let _ = ((l.v36.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v36.wrapping_add(2_i64)), (l.v5 as i64));
            let _ = ((l.v36.wrapping_add(3_i64)), l.v33);
            let _ = ((l.v36.wrapping_add(4_i64)), (l.v5 as i64));
            l.v239 = ((if ((l.a2.wrapping_add(230_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v763 = l.v36;
            return Some(if ((l.v239 as i64) != 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v37 = ((l.a2.wrapping_add(231_i64)) as i32);
            l.v38 = (0_i64 as i128);
            let _ = (((l.v38 as i64).wrapping_add(0_i64)), (((((l.v37 as i64) as u64) >> 8) as u8) as i64));
            l.v39 = (0_i64 as i128);
            let _ = (((l.v39 as i64).wrapping_add(0_i64)), (((((l.v37 as i64) as u64) >> 16) as u8) as i64));
            l.v29 = (_mm_div_ps(&[_mm_unpacklo_ps(&[(l.v39 as i64), (l.v38 as i64)]), 0_i64]) as i128);
            l.v816 = ((l.v29 as i64) as i128);
            l.v705 = (({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v37 as i64).wrapping_div(_d) } }) as f32);
            l.v717 = 1_i64;
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v670 = ((l.a2.wrapping_add(31_i64)) as f64);
            l.v742 = (l.a2.wrapping_add(62_i64));
            l.v741 = ((l.a2.wrapping_add(63_i64)) as f64);
            l.v757 = (l.a2.wrapping_add(24_i64));
            l.v756 = ((l.a2.wrapping_add(25_i64)) as f64);
            l.v753 = ((l.a2.wrapping_add(131_i64)) as f64);
            l.v744 = (l.a2.wrapping_add(26_i64));
            l.v743 = ((l.a2.wrapping_add(27_i64)) as f64);
            l.v740 = (l.a2.wrapping_add(28_i64));
            l.v739 = ((l.a2.wrapping_add(29_i64)) as f64);
            l.v40 = ((l.a2.wrapping_add(1167_i64)) as u8);
            l.v584 = ((l.a2.wrapping_add(1168_i64)) as i8);
            l.v580 = ((l.a2.wrapping_add(60_i64)) as i32);
            l.v600 = ((l.a2.wrapping_add(1169_i64)) as i8);
            l.v746 = (l.a2.wrapping_add(32_i64));
            l.v745 = ((l.a2.wrapping_add(33_i64)) as f64);
            l.v751 = (l.a2.wrapping_add(34_i64));
            l.v752 = ((l.a2.wrapping_add(35_i64)) as f64);
            l.v599 = ((l.a2.wrapping_add(1171_i64)) as i8);
            l.v759 = (l.a2.wrapping_add(36_i64));
            l.v758 = ((l.a2.wrapping_add(37_i64)) as f64);
            l.v761 = (l.a2.wrapping_add(38_i64));
            l.v760 = ((l.a2.wrapping_add(39_i64)) as f64);
            l.v755 = (l.a2.wrapping_add(40_i64));
            l.v754 = ((l.a2.wrapping_add(41_i64)) as f64);
            l.v750 = ((l.a2.wrapping_add(43_i64)) as f64);
            l.v598 = ((l.a2.wrapping_add(1172_i64)) as i8);
            l.v749 = ((l.a2.wrapping_add(45_i64)) as f64);
            l.v597 = ((l.a2.wrapping_add(1173_i64)) as i8);
            l.v820 = ((l.a2.wrapping_add(66_i64)) as i128);
            l.v762 = ((l.a2.wrapping_add(134_i64)) as f64);
            l.v596 = ((l.a2.wrapping_add(1174_i64)) as i8);
            l.v595 = ((l.a2.wrapping_add(1175_i64)) as i8);
            l.v748 = (l.a2.wrapping_add(42_i64));
            l.v747 = (l.a2.wrapping_add(44_i64));
            l.v41 = (l.a2.wrapping_add(936_i64));
            l.v685 = ((l.a2.wrapping_add(936_i64)) as i32);
            return Some(match l.v41 {
                1_i64 => 113, /* unrecovered variant at 0x60cae0 */
                2_i64 => 115, /* unrecovered variant at 0x60cae0 */
                3_i64 => 117, /* unrecovered variant at 0x60cae0 */
                4_i64 => 1184, /* unrecovered variant at 0x60cae0 */
                5_i64 => 1186, /* unrecovered variant at 0x60cae0 */
                _ => 1194, /* unrecovered default arm at 0x60cae0 */
            });
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a2.wrapping_add(937_i64)));
            return Some(124);
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a2.wrapping_add(59_i64)));
            return Some(124);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v42 = ((l.a2.wrapping_add(120_i64)) as u64);
            return Some(if ((l.v42 as i64) != 0_i64) { 118 } else { 122 });
        }
        118 => {
            l.v5 = ((l.a2.wrapping_add(119_i64)) as u64);
            l.v43 = malloc(&[(l.a2.wrapping_add(120_i64))]);
            return Some(if (l.v43 == 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(466);
        }
        _ => None,
    }
}

// split-helper 4/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part3(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v44 = l.v43;
            let _ = memcpy(&[l.v43, (l.v5 as i64), (l.v42 as i64)]);
            return Some(123);
        }
        122 => {
            l.v44 = 1_i64;
            return Some(123);
        }
        123 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v42 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v44);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v42 as i64));
            return Some(124);
        }
        124 => {
            l.v593 = ((l.a2.wrapping_add(1176_i64)) as i8);
            l.v735 = (l.a2.wrapping_add(50_i64));
            l.v732 = ((l.a2.wrapping_add(51_i64)) as f64);
            l.v737 = (l.a2.wrapping_add(52_i64));
            l.v734 = ((l.a2.wrapping_add(53_i64)) as f64);
            l.v698 = ((l.a2.wrapping_add(135_i64)) as f64);
            l.v46 = ((l.a2.wrapping_add(1177_i64)) as i8);
            l.v733 = ((l.a2.wrapping_add(136_i64)) as f64);
            l.v736 = ((l.a2.wrapping_add(137_i64)) as f64);
            l.v664 = ((l.a2.wrapping_add(1182_i64)) as i8);
            l.v738 = ((l.a2.wrapping_add(138_i64)) as f64);
            l.v594 = ((l.v46 as i64) as i8);
            return Some(if ((l.a2.wrapping_add(106_i64)) == -1_i64) { 125 } else { 131 });
        }
        125 => {
            l.v697 = -1_i64;
            return Some(if ((l.a2.wrapping_add(232_i64)) != 1_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(144);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v49 = ((l.a2.wrapping_add(233_i64)) as i32);
            l.v50 = (0_i64 as i128);
            let _ = (((l.v50 as i64).wrapping_add(0_i64)), (((((l.v49 as i64) as u64) >> 8) as u8) as i64));
            let _ = (((l.v29 as i64).wrapping_add(0_i64)), (((((l.v49 as i64) as u64) >> 16) as u8) as i64));
            l.v815 = (_mm_div_ps(&[_mm_unpacklo_ps(&[(l.v29 as i64), (l.v50 as i64)]), 0_i64]) as i128);
            l.v704 = (({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v49 as i64).wrapping_div(_d) } }) as f32);
            l.v51 = (1_i64 as i32);
            return Some(145);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v8 = (l.a2.wrapping_add(108_i64));
            return Some(if (l.v8 == ((0.0_f64).to_bits() as i64)) { 132 } else { 137 });
        }
        132 => {
            l.v713 = 1_i64;
            l.v697 = 0_i64;
            return Some(if ((l.a2.wrapping_add(232_i64)) != 1_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(144);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(129);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v47 = (l.a2.wrapping_add(107_i64));
            l.v48 = malloc(&[(l.a2.wrapping_add(108_i64))]);
            return Some(if (l.v48 == 0_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(448);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v713 = l.v48;
            l.v697 = l.v8;
            let _ = memcpy(&[l.v48, l.v47, l.v8]);
            return Some(if ((l.a2.wrapping_add(232_i64)) == 1_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(129);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v51 = (0_i64 as i32);
            return Some(145);
        }
        145 => {
            l.v52 = ((l.a2.wrapping_add(1178_i64)) as i8);
            l.v53 = ((l.a2.wrapping_add(139_i64)) as f64);
            l.v54 = (l.a2.wrapping_add(54_i64));
            l.v55 = ((l.a2.wrapping_add(55_i64)) as f64);
            l.v56 = (l.a2.wrapping_add(56_i64));
            l.v57 = ((l.a2.wrapping_add(57_i64)) as i128);
            l.v58 = (l.a2.wrapping_add(58_i64));
            l.v59 = ((l.a2.wrapping_add(59_i64)) as f64);
            l.v60 = (l.a2.wrapping_add(60_i64));
            l.v61 = ((l.a2.wrapping_add(61_i64)) as f64);
            l.v62 = ((l.a2.wrapping_add(140_i64)) as f64);
            l.v63 = ((l.a2.wrapping_add(141_i64)) as f64);
            l.v64 = ((l.a2.wrapping_add(142_i64)) as f64);
            l.v572 = ((l.a2.wrapping_add(1179_i64)) as i8);
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v578 = ((l.a2.wrapping_add(128_i64)) as i32);
            l.v65 = ((l.a2.wrapping_add(65_i64)) as f64);
            l.v66 = (l.a2.wrapping_add(66_i64));
            l.v67 = ((l.a2.wrapping_add(67_i64)) as f64);
            let _ = qmemcpy(&[l.v814, (0_i64.wrapping_add(1_i64)), 31_i64]);
            l.v239 = ((if ((l.a2.wrapping_add(79_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v592 = ((l.v52 as i64) as i8);
            l.v718 = ((l.v64 as i64) as f64);
            l.v731 = ((l.v63 as i64) as f64);
            l.v730 = ((l.v62 as i64) as f64);
            l.v729 = l.v54;
            l.v708 = ((l.v51 as i64) as i32);
            l.v728 = ((l.v53 as i64) as f64);
            l.v727 = l.v58;
            l.v726 = ((l.v59 as i64) as f64);
            l.v725 = l.v60;
            l.v724 = ((l.v61 as i64) as f64);
            l.v723 = l.v66;
            l.v722 = l.v56;
            l.v696 = ((l.v55 as i64) as f64);
            l.v819 = ((l.v57 as i64) as i128);
            l.v695 = ((l.v67 as i64) as f64);
            l.v557 = ((l.v40 as i64) as u8);
            return Some(if ((l.v239 as i64) != 0_i64) { 146 } else { 445 });
        }
        146 => {
            return Some(if ((l.a2.wrapping_add(97_i64)) == -1_i64) { 147 } else { 149 });
        }
        147 => {
            let _ = (l.v679, 0_i64);
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), 0_i64);
            l.v614 = 0_i64;
            let _ = ((l.v5 as i64), 0_i64);
            l.size = (-1_i64 as u64);
            l.v694 = -1_i64;
            l.v586 = ((((((l.v586 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            l.v650 = (0_i64 as i8);
            l.v8 = l.v539;
            l.v89 = ((l.v623 as i64) as u8);
            return Some(507);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v678 = ((l.v65 as i64) as f64);
            l.v90 = (l.a2.wrapping_add(98_i64));
            l.v8 = (l.a2.wrapping_add(99_i64));
            return Some(if (l.v8 == ((0.0_f64).to_bits() as i64)) { 150 } else { 151 });
        }
        150 => {
            let _ = (l.v679, 0_i64);
            l.v687 = 1_i64;
            return Some(155);
        }
        151 => {
            l.v91 = malloc(&[(l.a2.wrapping_add(99_i64))]);
            return Some(if (l.v91 == 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(448);
        }
        153 => {
            return Some(154);
        }
        154 => {
            let _ = (l.v679, 0_i64);
            l.v687 = l.v91;
            let _ = memcpy(&[l.v91, l.v90, l.v8]);
            return Some(155);
        }
        155 => {
            // field: MeshIn::cov (f32 @ +100)
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a2.wrapping_add(100_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a2.wrapping_add(103_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.v821, 0_i64, 0_i64]);
            l.v694 = l.v821;
            l.v715 = (l.v822.wrapping_add(0_i64));
            l.v714 = (l.v822.wrapping_add(1_i64));
            l.v92 = (_mm_loadu_si128(&[(l.a2.wrapping_add(101_i64))]) as i128);
            // field: PVOut::mode (f32 @ +52)
            l.v93 = (_mm_loadu_si128(&[(l.a2.wrapping_add(52_i64))]) as i128);
            l.v720 = l.v90;
            l.v721 = l.v8;
            l.v779 = ((l.v92 as i64) as i128);
            l.v780 = ((l.v93 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v720);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v779 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v793.wrapping_add(0_i64)), (l.v780 as i64));
            let _ = ((l.v793.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v781 as i64), 0_i64, 0_i64]);
            l.v95 = ((l.v780 as i64) as i128);
            l.v587 = ((l.v779 as i64).wrapping_add(1_i64));
            l.v96 = ((l.v779 as i64).wrapping_add(0_i64));
            l.srca = l.v720;
            l.v97 = l.v721;
            l.v98 = (__readfsqword(&[0_i64]).wrapping_sub(2064_i64));
            l.v675 = l.v98;
            return Some(if (__readfsbyte(&[4294965288_i64]) != 1_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(252);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(if true { 160 } else { 256 });
        }
        _ => None,
    }
}

// split-helper 5/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part4(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13065e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.sizea = l.v96;
            l.n = (l.v8 as u64);
            l.v99 = l.v98;
            return Some(if (l.v98 >= 0_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = sub_172700(&[0_i64]);
            return Some(162);
        }
        162 => {
            let _ = (l.v98, (l.v99.wrapping_add(1_i64)));
            return Some(if ((l.v98.wrapping_add(4_i64)) != 0_i64) { 163 } else { 191 });
        }
        163 => {
            l.s1a = ((l.v781 as i64).wrapping_add(1_i64));
            l.v633 = (l.v782 as u64);
            l.v100 = (sub_a15f70(&[(l.v98.wrapping_add(5_i64)), (l.v98.wrapping_add(6_i64)), ((l.v781 as i64).wrapping_add(1_i64)), l.v782]) as u64);
            l.v101 = (l.v98.wrapping_add(1_i64));
            l.v102 = (l.v98.wrapping_add(2_i64));
            l.v103 = (_mm_cvtsi32_si128(&[((l.v100 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v104 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v103 as i64), (l.v103 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v105 = (0_i64 as u64);
            l.v106 = (-1_i64 as i128);
            l.v107 = 0_i64;
            return Some(164);
        }
        164 => {
            return Some(if true { 165 } else { 173 });
        }
        165 => {
            l.v108 = ((l.v102 & (l.v100 as i64)) as u64);
            l.v109 = (_mm_loadu_si128(&[(l.v101.wrapping_add((l.v108 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v109 as i64), (l.v104 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(173);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v109 as i64), (l.v106 as i64)])]) != 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(192);
        }
        171 => {
            return Some(172);
        }
        172 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v100 = (((l.v105 as i64).wrapping_add(((l.v108 as i64).wrapping_add(16_i64)))) as u64);
            l.v105 = ((l.v105 as i64).wrapping_add(16_i64) as u64);
            return Some(164);
        }
        173 => {
            l.v652 = l.v97;
            l.v615 = l.v101;
            l.v651 = l.v102;
            l.v686 = ((l.v104 as i64) as i128);
            l.v646 = ((l.v105 as i64) as u64);
            l.v669 = l.v99;
            l.v709 = ((l.v109 as i64) as i128);
            return Some(174);
        }
        174 => {
            return Some(if true { 175 } else { 184 });
        }
        175 => {
            l.v630 = (0_i64 as i32);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v111 = (l.v101.wrapping_add((-32_i64.wrapping_mul((l.v102 & ((l.v108 as i64).wrapping_add(0_i64)))))));
            return Some(if ((l.v633 as i64) == (l.v111.wrapping_sub(2_i64))) { 176 } else { 180 });
        }
        176 => {
            l.v112 = l.v107;
            l.v113 = (({ let _ = (0_i64, [l.s1a, (l.v111.wrapping_sub(3_i64)), (l.v633 as i64)]); 0_i64 }) as i32);
            l.v107 = l.v112;
            return Some(if ((l.v113 as i64) == 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(184);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            let _ = (0_i64, ((l.v630 as i64).wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), ((l.v630 as i64) & ((l.v630 as i64).wrapping_sub(1_i64))));
            l.v97 = l.v652;
            l.v101 = l.v615;
            l.v102 = l.v651;
            l.v104 = (_mm_load_si128(&[(l.v686 as i64)]) as i128);
            l.v105 = ((l.v646 as i64) as u64);
            l.v106 = (-1_i64 as i128);
            l.v99 = l.v669;
            l.v109 = (_mm_load_si128(&[(l.v709 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(169);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(174);
        }
        184 => {
            return Some(if (_InterlockedIncrement64(&[(l.v111.wrapping_sub(1_i64))]) <= 0_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(322);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v614 = (l.v111.wrapping_sub(1_i64));
            let _ = ((l.v98.wrapping_neg()).wrapping_neg());
            l.v5 = ((l.n as i64) as u64);
            l.v8 = l.v539;
            l.v89 = ((l.v623 as i64) as u8);
            return Some(if (((l.v781 as i64).wrapping_add(0_i64)) != 0_i64) { 188 } else { 189 });
        }
        188 => {
            let _ = free(&[l.s1a]);
            return Some(189);
        }
        189 => {
            return Some(443);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = (l.v98, l.v99);
            l.v114 = calloc(&[2097152_i64, 1_i64]);
            return Some(if (l.v114 == 0_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(533);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v115 = l.v114;
            l.v785 = 2199023256576_i64;
            let _ = ((l.v783 as i64), 2097152_i64);
            let _ = (((l.v783 as i64).wrapping_add(1_i64)), l.v114);
            l.v116 = ((l.v95 as i64).wrapping_add(0_i64));
            return Some(if (((l.v95 as i64).wrapping_add(1_i64)) == 0_i64) { 196 } else { 197 });
        }
        196 => {
            l.v116 = 0_i64;
            return Some(197);
        }
        197 => {
            l.v784 = 2097152_i64;
            l.v117 = 7_i64;
            return Some(if (((l.v95 as i64).wrapping_add(1_i64)) != 0_i64) { 198 } else { 199 });
        }
        198 => {
            l.v117 = ((l.v95 as i64).wrapping_add(1_i64));
            return Some(199);
        }
        199 => {
            let _ = sub_13065e0(&[0_i64, l.v116, l.v117]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 200 } else { 203 });
        }
        _ => None,
    }
}

// split-helper 6/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part5(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_128e730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12f89c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13065e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15ef448 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v96 = 4278190080_i64;
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 201 } else { 202 });
        }
        201 => {
            let _ = free(&[(l.v793.wrapping_add(0_i64))]);
            return Some(202);
        }
        202 => {
            return Some(204);
        }
        203 => {
            l.v118 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_min_ps(&[0_i64, _mm_max_ps(&[0_i64, (0_i64.wrapping_add(4_i64))])]), 0_i64]), 0_i64]) as i128);
            l.v96 = (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v118 as i64).wrapping_add(0_i64))])]) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v118 as i64), (l.v118 as i64), 85_i64]).wrapping_add(0_i64))])]).wrapping_shl((8_i64 as u32))) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), _mm_unpackhi_pd(&[(l.v118 as i64), (l.v118 as i64)])])]).wrapping_shl((16_i64 as u32))) | (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v118 as i64), (l.v118 as i64), 255_i64]).wrapping_add(0_i64))])]).wrapping_shl((24_i64 as u32))))));
            return Some(204);
        }
        204 => {
            l.v119 = (_mm_shuffle_epi32(&[_mm_cvtsi32_si128(&[l.v96]), 0_i64]) as i128);
            l.j = 0_i64;
            return Some(205);
        }
        205 => {
            return Some(if (l.j != 524288_i64) { 206 } else { 208 });
        }
        206 => {
            let _ = ((l.v115.wrapping_add((4_i64.wrapping_mul(l.j)))), (l.v119 as i64));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v115.wrapping_add(((4_i64.wrapping_mul(l.j)).wrapping_add(16_i64)))), (l.v119 as i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = ((l.v115.wrapping_add(((4_i64.wrapping_mul(l.j)).wrapping_add(32_i64)))), (l.v119 as i64));
            // field: SceneSlot::generations (Vec<u32> @ +48)
            let _ = ((l.v115.wrapping_add(((4_i64.wrapping_mul(l.j)).wrapping_add(48_i64)))), (l.v119 as i64));
            // field: Material::specular ([f32; 4] @ +64)
            let _ = ((l.v115.wrapping_add(((4_i64.wrapping_mul(l.j)).wrapping_add(64_i64)))), (l.v119 as i64));
            // field: Material::pbr ([f32; 4] @ +80)
            let _ = ((l.v115.wrapping_add(((4_i64.wrapping_mul(l.j)).wrapping_add(80_i64)))), (l.v119 as i64));
            // field: Material::extra ([f32; 4] @ +96)
            let _ = ((l.v115.wrapping_add(((4_i64.wrapping_mul(l.j)).wrapping_add(96_i64)))), (l.v119 as i64));
            // field: Material::wave ([f32; 4] @ +112)
            let _ = ((l.v115.wrapping_add(((4_i64.wrapping_mul(l.j)).wrapping_add(112_i64)))), (l.v119 as i64));
            return Some(205);
        }
        207 => {
            l.j = (l.j as i64).wrapping_add(32_i64);
            return Some(205);
        }
        208 => {
            l.v121 = l.sizea;
            return Some(if (l.v587 == 0_i64) { 209 } else { 210 });
        }
        209 => {
            l.v121 = 0_i64;
            return Some(210);
        }
        210 => {
            l.v122 = 7_i64;
            return Some(if (l.v587 != 0_i64) { 211 } else { 212 });
        }
        211 => {
            l.v122 = l.v587;
            return Some(212);
        }
        212 => {
            let _ = sub_13065e0(&[0_i64, l.v121, l.v122]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 213 } else { 216 });
        }
        213 => {
            l.s1 = (((((l.s1 as i64) >> 32) << 32) | ((-16777216_i64 as u32) as i64)));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 214 } else { 215 });
        }
        214 => {
            let _ = free(&[(l.v793.wrapping_add(0_i64))]);
            return Some(215);
        }
        215 => {
            return Some(217);
        }
        216 => {
            l.v123 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_min_ps(&[0_i64, _mm_max_ps(&[0_i64, (0_i64.wrapping_add(4_i64))])]), 0_i64]), 0_i64]) as i128);
            l.s1 = (((((l.s1 as i64) >> 32) << 32) | (((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), ((l.v123 as i64).wrapping_add(0_i64))])]) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v123 as i64), (l.v123 as i64), 85_i64]).wrapping_add(0_i64))])]).wrapping_shl((8_i64 as u32))) | ((fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), _mm_unpackhi_pd(&[(l.v123 as i64), (l.v123 as i64)])])]).wrapping_shl((16_i64 as u32))) | (fminf(&[((255.0_f64).to_bits() as i64), fmaxf(&[((0.0_f64).to_bits() as i64), (_mm_shuffle_ps(&[(l.v123 as i64), (l.v123 as i64), 255_i64]).wrapping_add(0_i64))])]).wrapping_shl((24_i64 as u32)))))) as u32) as i64)));
            return Some(217);
        }
        217 => {
            l.v124 = ((__readfsqword(&[0_i64]).wrapping_sub(4480_i64)) as u64);
            l.v125 = (__readfsbyte(&[4294963904_i64]) as u8);
            return Some(if ((l.v125 as i64) != 0_i64) { 218 } else { 225 });
        }
        218 => {
            return Some(if ((l.v125 as i64) == 2_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(431);
        }
        220 => {
            return Some(221);
        }
        221 => {
            let _ = sub_182f040(&[(l.v124 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294963904_i64, 0_i64]);
            return Some(if (__readfsqword(&[4294962816_i64]) != 0_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(223);
        }
        223 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(224);
        }
        224 => {
            return Some(229);
        }
        225 => {
            return Some(if (__readfsqword(&[4294962816_i64]) != 0_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(223);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            let _ = __writefsqword(&[4294962816_i64, -1_i64]);
            l.v5 = (((l.v124 as i64).wrapping_add(8_i64)) as u64);
            return Some(if (__readfsqword(&[4294962824_i64]) == -1_i64) { 230 } else { 245 });
        }
        230 => {
            l.v96 = (l.v5 as i64);
            l.v126 = l.v97;
            let _ = sub_12f89c0(&[l.v821]);
            return Some(if (0_i64 == 0_i64) { 231 } else { 242 });
        }
        231 => {
            l.v42 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 232 } else { 236 });
        }
        232 => {
            l.v8 = 0_i64;
            l.v127 = malloc(&[0_i64]);
            return Some(if (l.v127 == 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(466);
        }
        234 => {
            return Some(235);
        }
        235 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v42 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v127);
            let _ = memcpy(&[l.v127, l.v8, (l.v42 as i64)]);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v42 as i64));
            return Some(237);
        }
        236 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            return Some(237);
        }
        237 => {
            l.v128 = sub_128e730(&[l.v821, 0_i64, 0_i64, 1_i64]);
            return Some(if (l.v128 != 0_i64) { 238 } else { 241 });
        }
        238 => {
            return Some(if (_InterlockedDecrement64(&[(l.v833.wrapping_add(0_i64))]) == 0_i64) { 239 } else { 240 });
        }
        239 => {
            l.v130 = l.v128;
            l.v131 = l.v129;
            let _ = sub_15ef448(&[l.v833]);
            l.v129 = l.v131;
            l.v128 = l.v130;
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part6(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b9a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_391930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd2e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd3ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd3cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd56a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = ((l.v833.wrapping_add(0_i64)), l.v128);
            let _ = ((l.v833.wrapping_add(1_i64)), l.v129);
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            let _ = memcpy(&[0_i64, l.v821, 1080_i64]);
            let _ = sub_bd2e00(&[l.v96]);
            let _ = memcpy(&[l.v96, 0_i64, 1080_i64]);
            l.v97 = l.v126;
            l.v5 = (l.v96 as u64);
            return Some(if (__readfsqword(&[4294962824_i64]) == -1_i64) { 243 } else { 244 });
        }
        243 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v97);
            let _ = ((0_i64.wrapping_add(2_i64)), l.srca);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v97);
            let _ = ((l.v793.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v793.wrapping_add(1_i64)), l.v97);
            l.v794 = 137438953504_i64;
            l.v795 = (((((l.v795 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v796 = ((((((l.v796 as i64) >> 16) << 16) | ((1_i64 as u16) as i64))) as u64);
            let _ = sub_bd56a0(&[l.v786, 0_i64]);
            return Some(if (l.v788 == 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(534);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v691 = 0_i64;
            l.v692 = 8_i64;
            l.v693 = 0_i64;
            l.v132 = l.v787;
            l.v8 = (l.v787.wrapping_add(1_i64));
            return Some(if (l.v8 >= 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(256);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v94 = (sub_16c973(&[0_i64, l.v787]) as f64);
            return Some(252);
        }
        252 => {
            l.v98 = sub_1b9a60(&[(__readfsqword(&[0_i64]).wrapping_sub(2064_i64)), (l.v94 as i64)]);
            return Some(if (l.v98 == 0_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(431);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(159);
        }
        256 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.srcb = (l.v787.wrapping_add((16_i64.wrapping_mul(l.v788))));
            l.v133 = (7_i64 as i32);
            l.v613 = 0_i64;
            l.v134 = (0_i64 as u64);
            l.v135 = 0_i64;
            l.v528 = ((l.v5 as i64) as f64);
            l.v634 = l.v787;
            return Some(257);
        }
        257 => {
            return Some(if true { 258 } else { 344 });
        }
        258 => {
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), l.v135);
            l.v649 = ((l.v134 as i64) as u64);
            l.v586 = ((l.v133 as i64) as i32);
            l.v631 = (((l.v133 as i64).wrapping_mul(((1.4_f64).to_bits() as i64))) as f32);
            l.v642 = ((l.v133 as i64) as f32);
            return Some(if (l.v8 == ((0.0_f64).to_bits() as i64)) { 259 } else { 260 });
        }
        259 => {
            let _ = ((l.v676.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v676.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v676.wrapping_add(2_i64)), 0_i64);
            l.v652 = 1_i64;
            return Some(264);
        }
        260 => {
            l.v136 = l.v132;
            l.v137 = malloc(&[l.v8]);
            return Some(if (l.v137 == 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(448);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v138 = l.v137;
            let _ = memcpy(&[l.v137, l.v136, l.v8]);
            let _ = ((l.v676.wrapping_add(0_i64)), l.v8);
            let _ = ((l.v676.wrapping_add(1_i64)), l.v138);
            let _ = ((l.v676.wrapping_add(2_i64)), l.v8);
            l.v652 = l.v138;
            return Some(264);
        }
        264 => {
            let _ = sub_bd3ac0(&[0_i64]);
            l.v809 = (l.v793 as i128);
            l.dest = (l.v801 as i64);
            let _ = ((l.v811.wrapping_add(8_i64)), _mm_shuffle_ps(&[l.v806, 0_i64, 76_i64]));
            l.v810 = (l.v806.wrapping_add(4_i64));
            let _ = ((l.v811.wrapping_add(0_i64)), 0_i64);
            l.sizeb = (0_i64 as i128);
            return Some(265);
        }
        265 => {
            return Some(if true { 266 } else { 271 });
        }
        266 => {
            let _ = sub_391930(&[l.v821, l.dest]);
            return Some(if (l.v828 == 2_i64) { 268 } else { 270 });
        }
        267 => {
            l.sizeb = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v139 as i64), (l.v140 as i64)]), _mm_and_ps(&[(l.v139 as i64), (l.sizeb as i64)])]) as i128);
            return Some(265);
        }
        268 => {
            return Some(271);
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v139 = (_mm_cmpunord_ss(&[(((l.v827 as u64) >> 32) as i64), (((l.v827 as u64) >> 32) as i64)]) as i128);
            l.v140 = ((l.sizeb as i64) as i128);
            let _ = (((l.v140 as i64).wrapping_add(0_i64)), fmaxf(&[((l.sizeb as i64).wrapping_add(0_i64)), (l.v827.wrapping_add(1_i64))]));
            return Some(265);
        }
        271 => {
            let _ = sub_bd3cc0(&[0_i64]);
            return Some(if (((l.sizeb as i64).wrapping_add(0_i64)) > ((984.0_f64).to_bits() as i64)) { 272 } else { 274 });
        }
        272 => {
            return Some(344);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v646 = ((l.a1 as i64) as u64);
            l.v663 = ((fmaxf(&[(l.v642 as i64), ((0.5_f64).to_bits() as i64)]).wrapping_mul(((1.2_f64).to_bits() as i64))) as f32);
            l.v710 = 8_i64;
            l.v711 = 1_i64;
            l.v677 = 0_i64;
            l.v662 = ((l.v631 as i64) as f32);
            return Some(if (((l.srcb.wrapping_sub(l.v634)).wrapping_shr((4_i64 as u32))) > 1_i64) { 275 } else { 323 });
        }
        275 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v141 = (l.v634.wrapping_add(16_i64));
            return Some(276);
        }
        276 => {
            return Some(if true { 277 } else { 321 });
        }
        277 => {
            l.v142 = l.v141;
            l.v719 = l.v141;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v676);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v719);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.v821, 0_i64, 0_i64]);
            l.v143 = (__readfsqword(&[4294963344_i64]) as u64);
            return Some(if (((l.v143 as i64).wrapping_add(16_i64)) != 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(279);
        }
        279 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part7(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15ef448 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_391930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_391c20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_393440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_393610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6123e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd3cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = (((l.v709 as i64).wrapping_add(0_i64)), l.v821);
            l.v144 = (l.v822.wrapping_add(0_i64));
            l.v669 = (l.v822.wrapping_add(1_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = (((l.v143 as i64).wrapping_add(16_i64)), -1_i64);
            let _ = sub_393440(&[l.v821]);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v143 as i64).wrapping_add(16_i64))]); 0_i64 });
            return Some(if ((l.v829 as i64) != 0_i64) { 281 } else { 282 });
        }
        281 => {
            l.v829 = (0_i64 as i32);
            l.v832 = (((l.v832 as i64) | 1_i64) as i8);
            l.v831 = (1_i64 as i8);
            return Some(282);
        }
        282 => {
            return Some(if ((l.v830 as i64) != 0_i64) { 283 } else { 284 });
        }
        283 => {
            l.v830 = (0_i64 as i32);
            l.v832 = (((l.v832 as i64) | 1_i64) as i8);
            l.v831 = (1_i64 as i8);
            return Some(284);
        }
        284 => {
            return Some(if (_InterlockedIncrement64(&[__readfsqword(&[4294963384_i64])]) <= 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(321);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v145 = __readfsqword(&[4294963384_i64]);
            l.v790 = l.v145;
            l.v791 = (__readfsqword(&[4294963392_i64]) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v145.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v791 as i64));
            let _ = ((l.v793.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v793.wrapping_add(1_i64)), 0_i64);
            l.v794 = (((((l.v794 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v795 = (((((l.v795 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = (((((l.v798 as u64) >> 32) as u8) as i64), 2_i64);
            l.v799 = (0_i64 as u64);
            l.v800 = ((((((l.v800 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as f64);
            l.v801 = ((((l.v801 as u32) as i64) | (0_i64.wrapping_shl(32))) as u64);
            l.v803 = (0_i64 as i32);
            let _ = (l.v806, 0_i64);
            let _ = ((l.v806.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v806.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v806.wrapping_add(12_i64)), 144116906062774272_i64);
            l.v807 = (4_i64 as i8);
            l.v146 = l.v144;
            let _ = sub_393610(&[l.v821, l.v144, l.v669, 0_i64, 255_i64]);
            l.v147 = (__readfsqword(&[4294963344_i64]) as u64);
            return Some(if (((l.v147 as i64).wrapping_add(16_i64)) != 0_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(279);
        }
        289 => {
            return Some(290);
        }
        290 => {
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = (((l.v147 as i64).wrapping_add(16_i64)), -1_i64);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            let _ = sub_391c20(&[l.v821, ((l.v147 as i64).wrapping_add(24_i64))]);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v147 as i64).wrapping_add(16_i64))]); 0_i64 });
            let _ = memcpy(&[l.dest, l.v821, 152_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v145]) == 0_i64) { 291 } else { 292 });
        }
        291 => {
            let _ = sub_15ef448(&[l.v790]);
            return Some(292);
        }
        292 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v141 = (l.v142.wrapping_add(16_i64));
            let _ = (l.v822, (l.v811.wrapping_add(0_i64)));
            l.v821 = l.v812;
            l.v825 = (_mm_shuffle_ps(&[(l.v813 as i64), 0_i64, 76_i64]) as i128);
            let _ = (0_i64, ((l.v813 as i64).wrapping_add(4_i64)));
            l.v824 = 0_i64;
            l.sizec = (0_i64 as i128);
            return Some(293);
        }
        293 => {
            return Some(if true { 294 } else { 299 });
        }
        294 => {
            let _ = sub_391930(&[0_i64, l.v821]);
            return Some(if ((l.v797 as i64) == 2_i64) { 296 } else { 298 });
        }
        295 => {
            l.sizec = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v148 as i64), (l.v149 as i64)]), _mm_and_ps(&[(l.v148 as i64), (l.sizec as i64)])]) as i128);
            return Some(293);
        }
        296 => {
            return Some(299);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v148 = (_mm_cmpunord_ss(&[((((l.v796 as i64) as u64) >> 32) as i64), ((((l.v796 as i64) as u64) >> 32) as i64)]) as i128);
            l.v149 = ((l.sizec as i64) as i128);
            let _ = (((l.v149 as i64).wrapping_add(0_i64)), fmaxf(&[((l.sizec as i64).wrapping_add(0_i64)), ((l.v796 as i64).wrapping_add(1_i64))]));
            return Some(293);
        }
        299 => {
            let _ = sub_bd3cc0(&[l.dest]);
            return Some(if (((l.sizec as i64).wrapping_add(0_i64)) >= ((984.0_f64).to_bits() as i64)) { 300 } else { 314 });
        }
        300 => {
            l.v150 = (l.v719.wrapping_add(1_i64));
            return Some(if (l.v150 < 0_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(35);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(if (l.v150 != 0_i64) { 304 } else { 308 });
        }
        304 => {
            l.v151 = l.v719;
            l.v152 = sub_308640(&[(l.v719.wrapping_add(1_i64)), 1_i64]);
            return Some(if (l.v152 == 0_i64) { 305 } else { 307 });
        }
        305 => {
            let _ = sub_16c973(&[1_i64, l.v150]);
            l._ret = sub_6123e0(&[l.v526, l.v527]);
            return None;
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v153 = l.v152;
            let _ = memcpy(&[l.v152, l.v151, l.v150]);
            return Some(309);
        }
        308 => {
            l.v153 = (0_i64.wrapping_add(1_i64));
            return Some(309);
        }
        309 => {
            let _ = qmemcpy(&[0_i64, l.v676, 24_i64]);
            let _ = ((l.v676.wrapping_add(0_i64)), l.v150);
            let _ = ((l.v676.wrapping_add(1_i64)), l.v153);
            let _ = ((l.v676.wrapping_add(2_i64)), l.v150);
            return Some(if (l.v677 == l.v691) { 310 } else { 311 });
        }
        310 => {
            let _ = sub_224400(&[l.v691]);
            l.v710 = l.v692;
            return Some(311);
        }
        311 => {
            l.v154 = l.v677;
            l.v155 = (3_i64.wrapping_mul(l.v677));
            l.v156 = l.v710;
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v710.wrapping_add(((8_i64.wrapping_mul(l.v155)).wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v156.wrapping_add((8_i64.wrapping_mul(l.v155)))), 0_i64);
            l.v677 = (l.v154.wrapping_add(1_i64));
            l.v693 = (l.v154.wrapping_add(1_i64));
            return Some(if (((l.v709 as i64).wrapping_add(0_i64)) != 0_i64) { 312 } else { 313 });
        }
        312 => {
            let _ = free(&[l.v146]);
            return Some(313);
        }
        313 => {
            l.v662 = (((l.v662 as i64).wrapping_add((l.v631 as i64))) as f32);
            l.v711 = (l.v711 as i64).wrapping_add(1_i64) as i64;
            return Some(317);
        }
        314 => {
            return Some(if ((l.v676.wrapping_add(0_i64)) != 0_i64) { 315 } else { 316 });
        }
        315 => {
            let _ = free(&[(l.v676.wrapping_add(1_i64))]);
            return Some(316);
        }
        316 => {
            let _ = ((l.v676.wrapping_add(0_i64)), ((l.v709 as i64).wrapping_add(0_i64)));
            let _ = ((l.v676.wrapping_add(1_i64)), l.v146);
            let _ = ((l.v676.wrapping_add(2_i64)), l.v669);
            return Some(317);
        }
        317 => {
            return Some(if (l.v141 == l.srcb) { 318 } else { 320 });
        }
        318 => {
            return Some(324);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part8(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(276);
        }
        321 => {
            return Some(322);
        }
        322 => {
            let _ = BUG(&[]);
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            let _ = qmemcpy(&[0_i64, l.v676, 24_i64]);
            return Some(if (l.v677 == l.v691) { 325 } else { 326 });
        }
        325 => {
            let _ = sub_224400(&[l.v691]);
            return Some(326);
        }
        326 => {
            l.v157 = (l.v692 as u64);
            l.v158 = l.v677;
            l.v159 = (3_i64.wrapping_mul(l.v677));
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v692.wrapping_add(((8_i64.wrapping_mul(l.v159)).wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            l.v5 = ((l.v157 as i64) as u64);
            let _ = (((l.v157 as i64).wrapping_add((8_i64.wrapping_mul(l.v159)))), 0_i64);
            l.a1 = ((l.v158.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v662 as i64) > ((472.0_f64).to_bits() as i64)) { 327 } else { 329 });
        }
        327 => {
            return Some(485);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v160 = l.v691;
            l.v161 = ((l.v649 as i64) as u64);
            return Some(if ((l.v649 as i64) != 0_i64) { 330 } else { 335 });
        }
        330 => {
            l.v162 = (l.v613.wrapping_add(1_i64));
            return Some(331);
        }
        331 => {
            return Some(if ((l.v162.wrapping_sub(1_i64)) != 0_i64) { 332 } else { 333 });
        }
        332 => {
            l.v163 = ((l.v161 as i64) as u64);
            l.v161 = ((l.v163 as i64) as u64);
            return Some(333);
        }
        333 => {
            l.v162 = (l.v162 as i64).wrapping_add(3_i64);
            l.v161 = (l.v161 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v161 as i64) != 0_i64) { 331 } else { 334 });
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(if (((l.v686 as i64).wrapping_add(0_i64)) != 0_i64) { 336 } else { 337 });
        }
        336 => {
            let _ = free(&[l.v613]);
            return Some(337);
        }
        337 => {
            return Some(if ((l.v586 as i64) == 1000_i64) { 338 } else { 340 });
        }
        338 => {
            l.v649 = ((l.a1 as i64) as u64);
            l.v613 = (l.v5 as i64);
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), l.v160);
            l.v167 = (((1000.0_f64).to_bits() as i64) as f32);
            l.a1 = ((l.v646 as i64) as u64);
            return Some(353);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v133 = (((l.v586 as i64).wrapping_add(1_i64)) as i32);
            l.v691 = 0_i64;
            l.v692 = 8_i64;
            l.v693 = 0_i64;
            l.v132 = l.v634;
            l.v8 = (l.v634.wrapping_add(1_i64));
            l.v134 = ((l.a1 as i64) as u64);
            l.v613 = (l.v5 as i64);
            l.v135 = l.v160;
            let _ = ((l.v5 as i64), (l.v528 as i64));
            l.a1 = ((l.v646 as i64) as u64);
            return Some(if (l.v8 < 0_i64) { 341 } else { 343 });
        }
        341 => {
            let _ = sub_16c973(&[0_i64, l.v652]);
            return Some(342);
        }
        342 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(343);
        }
        343 => {
            return Some(257);
        }
        344 => {
            return Some(if ((l.v676.wrapping_add(0_i64)) != 0_i64) { 345 } else { 346 });
        }
        345 => {
            let _ = free(&[(l.v676.wrapping_add(1_i64))]);
            return Some(346);
        }
        346 => {
            l.v164 = ((l.v586 as i64) as i32);
            l.v165 = 0_i64;
            return Some(if (l.v691 != 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(348);
        }
        348 => {
            let _ = free(&[l.v165]);
            l.v164 = ((l.v586 as i64) as i32);
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v166 = (1000_i64 as i32);
            return Some(if ((l.v164 as i64) < 1000_i64) { 351 } else { 352 });
        }
        351 => {
            l.v166 = ((l.v164 as i64) as i32);
            return Some(352);
        }
        352 => {
            l.v167 = ((l.v166 as i64) as f32);
            return Some(353);
        }
        353 => {
            l.v5 = ((l.n as i64) as u64);
            return Some(if ((l.v649 as i64) <= 1_i64) { 354 } else { 358 });
        }
        354 => {
            return Some(if ((l.v649 as i64) == 0_i64) { 355 } else { 357 });
        }
        355 => {
            return Some(420);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v647 = ((l.a1 as i64) as u64);
            l.v168 = (((256.0_f64).to_bits() as i64) as f32);
            return Some(359);
        }
        358 => {
            l.v647 = ((l.a1 as i64) as u64);
            // field: Frame::cam_pos ([f32; 4] @ +256)
            l.v168 = ((((((l.v649 as i64).wrapping_sub(1_i64)).wrapping_mul((((1.4_f64).to_bits() as i64).wrapping_mul((l.v167 as i64))))).wrapping_mul(((-0.5_f64).to_bits() as i64))).wrapping_add(((256.0_f64).to_bits() as i64))) as f32);
            return Some(359);
        }
        359 => {
            l.v169 = l.v613;
            l.v652 = (l.v613.wrapping_add((3_i64.wrapping_mul((l.v649 as i64)))));
            l.sized = ((({ let _d = ((if ((l.v649 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v649 as i64))); if _d == 0 { 0_i64 } else { ((40.0_f64).to_bits() as i64).wrapping_div(_d) } }).wrapping_add((l.v168 as i64))) as f32);
            l.v635 = ((((1.4_f64).to_bits() as i64).wrapping_mul((l.v167 as i64))) as f32);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part9(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd3ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v170 = (sub_a05910(&[(l.v169.wrapping_add(1_i64)), (l.v169.wrapping_add(2_i64))]) as i32);
            l.v172 = ((l.v171 as i64) as i32);
            let _ = sub_bd3ac0(&[0_i64]);
            l.v173 = (l.v806.wrapping_add(4_i64));
            l.v174 = (0_i64 as u64);
            l.v175 = (((0.0_f64).to_bits() as i64) as f32);
            l.v176 = (0_i64 as i128);
            return Some(if ((l.v806.wrapping_add(4_i64)) < (l.v793.wrapping_add(1_i64))) { 361 } else { 411 });
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(if ((l.v801 as i64) != 0_i64) { 363 } else { 388 });
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(if (((l.v793.wrapping_add(0_i64)).wrapping_add(((90_i64.wrapping_mul(l.v173)).wrapping_add(4_i64)))) != 2_i64) { 365 } else { 367 });
        }
        365 => {
            return Some(387);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v184 = ((l.v793.wrapping_add(0_i64)).wrapping_add((360_i64.wrapping_mul(l.v173))));
            return Some(if ((l.v184.wrapping_add(30_i64)) != 2_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(387);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v185 = ((l.v184.wrapping_add(18_i64)) as u64);
            return Some(if ((l.v174 as i64) < (l.v185 as i64)) { 371 } else { 386 });
        }
        371 => {
            l.v186 = ((l.v185 as i64).wrapping_neg());
            l.v187 = (9_i64.wrapping_mul(0_i64));
            l.v188 = ((l.v184.wrapping_add(17_i64)).wrapping_add((8_i64.wrapping_mul(l.v187))));
            return Some(372);
        }
        372 => {
            l.v189 = (l.v806 as f32);
            return Some(if ((l.v188.wrapping_add(48_i64)) == 1_i64) { 373 } else { 374 });
        }
        373 => {
            // field: PVOut::mode (f32 @ +52)
            l.v189 = ((l.v188.wrapping_add(52_i64)) as f32);
            return Some(374);
        }
        374 => {
            l.v190 = ((l.v188.wrapping_add(60_i64)) as f32);
            // field: Material::specular ([f32; 4] @ +64)
            l.v191 = ((l.v188.wrapping_add(64_i64)) as f32);
            l.v192 = ((((((l.v189 as i64).wrapping_sub(((l.v190 as i64).wrapping_add((l.v191 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((l.v175 as i64).wrapping_sub((l.v806.wrapping_add(12_i64)))))).wrapping_add((l.v190 as i64))) as f32);
            return Some(if (((l.v192 as i64).wrapping_sub((l.v190 as i64))) > ((l.v801 as i64).wrapping_add(1_i64))) { 375 } else { 377 });
        }
        375 => {
            return Some(412);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v175 = (((l.v175 as i64).wrapping_add((l.v189 as i64))) as f32);
            return Some(if (((l.v191 as i64).wrapping_add((l.v192 as i64))) >= ((0.0_f64).to_bits() as i64)) { 378 } else { 384 });
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v194 = ((l.v188.wrapping_add(56_i64)) as i128);
            l.v195 = (_mm_cmpunord_ss(&[(l.v194 as i64), (l.v194 as i64)]) as i128);
            l.v196 = (_mm_and_ps(&[(l.v195 as i64), (l.v176 as i64)]) as i128);
            let _ = (((l.v176 as i64).wrapping_add(0_i64)), fmaxf(&[((l.v176 as i64).wrapping_add(0_i64)), ((l.v194 as i64).wrapping_add(0_i64))]));
            l.v176 = (_mm_or_ps(&[_mm_andnot_ps(&[(l.v195 as i64), (l.v176 as i64)]), (l.v196 as i64)]) as i128);
            return Some(if (l.v173 < (l.v793.wrapping_add(1_i64))) { 380 } else { 382 });
        }
        380 => {
            return Some(362);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(412);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v193 = (l.v186.wrapping_add((0_i64.wrapping_add(1_i64))));
            l.v188 = (l.v188 as i64).wrapping_add(72_i64);
            return Some(if (l.v193 != 1_i64) { 372 } else { 385 });
        }
        385 => {
            return Some(386);
        }
        386 => {
            l.v173 = (l.v173.wrapping_add(1_i64));
            l.v174 = (0_i64 as u64);
            return Some(if (l.v173 != (l.v793.wrapping_add(1_i64))) { 364 } else { 387 });
        }
        387 => {
            return Some(410);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(if (2_i64 != 0_i64) { 390 } else { 409 });
        }
        390 => {
            return Some(if (((l.v793.wrapping_add(0_i64)).wrapping_add(((90_i64.wrapping_mul(l.v173)).wrapping_add(4_i64)))) == 2_i64) { 391 } else { 407 });
        }
        391 => {
            l.v177 = ((l.v793.wrapping_add(0_i64)).wrapping_add((360_i64.wrapping_mul(l.v173))));
            return Some(if ((l.v177.wrapping_add(30_i64)) == 2_i64) { 392 } else { 406 });
        }
        392 => {
            l.v178 = ((l.v177.wrapping_add(18_i64)) as u64);
            return Some(if ((l.v174 as i64) > (l.v178 as i64)) { 393 } else { 394 });
        }
        393 => {
            l.v178 = ((l.v174 as i64) as u64);
            return Some(394);
        }
        394 => {
            l.v179 = ((72_i64.wrapping_mul((l.v174 as i64))).wrapping_sub(72_i64));
            return Some(395);
        }
        395 => {
            return Some(if ((l.v178 as i64) != (l.v174 as i64)) { 396 } else { 402 });
        }
        396 => {
            l.v182 = (l.v177.wrapping_add(17_i64));
            l.v183 = (l.v806 as f32);
            return Some(if ((l.v182.wrapping_add((l.v179.wrapping_add(120_i64)))) == 1_i64) { 397 } else { 398 });
        }
        397 => {
            l.v183 = ((l.v182.wrapping_add((l.v179.wrapping_add(124_i64)))) as f32);
            return Some(398);
        }
        398 => {
            l.v180 = ((l.v182.wrapping_add((l.v179.wrapping_add(136_i64)))) as f32);
            // field: CVert::ii (u32 @ +132)
            l.v181 = ((((((l.v183 as i64).wrapping_sub(((l.v182.wrapping_add((l.v179.wrapping_add(132_i64)))).wrapping_add((l.v180 as i64))))).wrapping_mul(((0.5_f64).to_bits() as i64))).wrapping_add(((l.v175 as i64).wrapping_sub((l.v806.wrapping_add(12_i64)))))).wrapping_add((l.v182.wrapping_add((l.v179.wrapping_add(132_i64)))))) as f32);
            l.v175 = (((l.v175 as i64).wrapping_add((l.v183 as i64))) as f32);
            l.v179 = (l.v179 as i64).wrapping_add(72_i64);
            l.v174 = (l.v174 as i64).wrapping_add(1_i64) as u64;
            return Some(if (((l.v181 as i64).wrapping_add((l.v180 as i64))) >= ((0.0_f64).to_bits() as i64)) { 399 } else { 401 });
        }
        399 => {
            l.v188 = (l.v179.wrapping_add(l.v182));
            return Some(379);
        }
        _ => None,
    }
}

// split-helper 11/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part10(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __incfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b9a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd3cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd4850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd5130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(395);
        }
        402 => {
            l.v173 = (l.v173.wrapping_add(1_i64));
            l.v174 = (0_i64 as u64);
            return Some(if (l.v173 != (l.v793.wrapping_add(1_i64))) { 403 } else { 405 });
        }
        403 => {
            return Some(389);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(409);
        }
        408 => {
            return Some(389);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v169 = (l.v169 as i64).wrapping_add(3_i64);
            let _ = sub_bd3cc0(&[0_i64]);
            let _ = ((0_i64.wrapping_add(2_i64)), 1065353216_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775807_i64);
            let _ = sub_bd4850(&[(((l.v528 as i64) as u32) as i64), (l.v783 as i64), (l.v170 as i64), (l.v172 as i64), 0_i64, l.s1, 0_i64]);
            l.sized = (((l.sized as i64).wrapping_add((l.v635 as i64))) as f32);
            return Some(if (l.v169 != l.v652) { 360 } else { 413 });
        }
        413 => {
            l.v197 = (l.v613.wrapping_add(1_i64));
            l.v5 = ((l.n as i64) as u64);
            l.a1 = ((l.v647 as i64) as u64);
            l.k = ((l.v649 as i64) as u64);
            return Some(414);
        }
        414 => {
            return Some(if ((l.k as i64) != 0_i64) { 415 } else { 419 });
        }
        415 => {
            return Some(if ((l.v197.wrapping_sub(1_i64)) != 0_i64) { 417 } else { 418 });
        }
        416 => {
            l.k = (l.k as i64).wrapping_sub(1_i64) as u64;
            return Some(414);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v197 = (l.v197 as i64).wrapping_add(3_i64);
            return Some(414);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(if (((l.v686 as i64).wrapping_add(0_i64)) != 0_i64) { 421 } else { 422 });
        }
        421 => {
            let _ = free(&[l.v613]);
            return Some(422);
        }
        422 => {
            l.v8 = l.v539;
            return Some(if (l.v786 != 0_i64) { 423 } else { 424 });
        }
        423 => {
            let _ = free(&[l.v787]);
            return Some(424);
        }
        424 => {
            let _ = __incfsqword(&[4294962816_i64]);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v784);
            let _ = (0_i64, (l.v783 as i64));
            l.v199 = malloc(&[56_i64]);
            return Some(if (l.v199 == 0_i64) { 425 } else { 426 });
        }
        425 => {
            let _ = sub_16c986(&[8_i64, 56_i64]);
            return Some(426);
        }
        426 => {
            let _ = (l.v199, 1_i64);
            let _ = ((l.v199.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v199.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v199.wrapping_add(4_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v199.wrapping_add(5_i64)), 2199023256576_i64);
            // field: SceneSlot::generations (Vec<u32> @ +48)
            let _ = ((l.v199.wrapping_add(48_i64)), 0_i64);
            l.v821 = l.v199;
            let _ = ((0_i64.wrapping_add(2_i64)), l.v782);
            l.v200 = (_mm_loadu_si128(&[(l.v781 as i64)]) as i128);
            let _ = (0_i64, (l.v200 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v821);
            return Some(if (__readfsbyte(&[4294965288_i64]) != 1_i64) { 427 } else { 433 });
        }
        427 => {
            l.v675 = sub_1b9a60(&[(__readfsqword(&[0_i64]).wrapping_sub(2064_i64)), (l.v200 as i64)]);
            return Some(if (l.v675 == 0_i64) { 428 } else { 432 });
        }
        428 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 429 } else { 430 });
        }
        429 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            let _ = sub_225610(&[0_i64]);
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            let _ = sub_225610(&[0_i64]);
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(if (l.v675 != 0_i64) { 434 } else { 435 });
        }
        434 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(435);
        }
        435 => {
            let _ = (l.v675, -1_i64);
            l.v201 = (__OFSUB__(&[(l.v675.wrapping_add(4_i64)), 64_i64]) != 0_i64);
            return Some(if ((l.v675.wrapping_add(4_i64)) > 64_i64) { 436 } else { 437 });
        }
        436 => {
            let _ = sub_bd5130(&[(l.v675.wrapping_add(1_i64))]);
            return Some(437);
        }
        437 => {
            l.v202 = _InterlockedIncrement64(&[l.v821]);
            return Some(if ((((if (l.v202 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v201 as i64)) | (if (l.v202 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 438 } else { 440 });
        }
        438 => {
            return Some(322);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part11(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_903f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c6d7b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v203 = sub_c6d7b0(&[(l.v675.wrapping_add(1_i64)), 0_i64, l.v821]);
            return Some(if ((l.v203 != 0_i64) && (_InterlockedDecrement64(&[l.v203]) == 0_i64)) { 441 } else { 442 });
        }
        441 => {
            let _ = sub_903f50(&[l.v203]);
            return Some(442);
        }
        442 => {
            // ++*v675;
            l.v614 = l.v821;
            l.v89 = ((l.v623 as i64) as u8);
            return Some(443);
        }
        443 => {
            l.v650 = (1_i64 as i8);
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), 0_i64);
            l.size = (-1_i64 as u64);
            l.v586 = ((((((l.v586 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            return Some(506);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v678 = ((l.v65 as i64) as f64);
            l.v641 = ((l.a2.wrapping_add(91_i64)) as i128);
            l.v8 = (l.a2.wrapping_add(81_i64));
            l.v68 = (0_i64.wrapping_add(1_i64));
            l.v5 = (1_i64 as u64);
            return Some(if (l.v8 != ((0.0_f64).to_bits() as i64)) { 446 } else { 451 });
        }
        446 => {
            l.v69 = (l.a2.wrapping_add(80_i64));
            l.v70 = (malloc(&[(l.a2.wrapping_add(81_i64))]) as f64);
            return Some(if ((l.v70 as i64) == ((0.0_f64).to_bits() as i64)) { 447 } else { 450 });
        }
        447 => {
            return Some(448);
        }
        448 => {
            let _ = sub_16c973(&[1_i64, l.v8]);
            return Some(484);
        }
        449 => {
            return Some(450);
        }
        450 => {
            let _ = ((l.v5 as i64), (l.v70 as i64));
            let _ = memcpy(&[(l.v70 as i64), l.v69, l.v8]);
            l.v68 = (0_i64.wrapping_add(1_i64));
            return Some(451);
        }
        451 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v8);
            l.s1 = (l.v5 as i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v5 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v8);
            l.v528 = ((l.a2.wrapping_add(93_i64)) as f64);
            l.v5 = ((l.a2.wrapping_add(84_i64)) as u64);
            return Some(if ((l.v5 as i64) != ((0.0_f64).to_bits() as i64)) { 452 } else { 456 });
        }
        452 => {
            l.v71 = (l.a2.wrapping_add(83_i64));
            l.v72 = malloc(&[(l.a2.wrapping_add(84_i64))]);
            return Some(if (l.v72 == 0_i64) { 453 } else { 455 });
        }
        453 => {
            return Some(484);
        }
        454 => {
            return Some(455);
        }
        455 => {
            l.v73 = l.v71;
            l.v74 = l.v72;
            let _ = memcpy(&[l.v72, l.v73, (l.v5 as i64)]);
            l.v68 = l.v74;
            return Some(456);
        }
        456 => {
            l.n = (l.v8 as u64);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v5 as i64));
            l.src = l.v68;
            let _ = ((l.v793.wrapping_add(0_i64)), l.v68);
            l.size = ((l.v5 as i64) as u64);
            let _ = ((l.v793.wrapping_add(1_i64)), (l.v5 as i64));
            l.v5 = ((l.a2.wrapping_add(87_i64)) as u64);
            l.v8 = 1_i64;
            l.v75 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v5 as i64) != ((0.0_f64).to_bits() as i64)) { 457 } else { 461 });
        }
        457 => {
            l.v76 = (l.a2.wrapping_add(86_i64));
            l.v77 = malloc(&[(l.a2.wrapping_add(87_i64))]);
            return Some(if (l.v77 == 0_i64) { 458 } else { 460 });
        }
        458 => {
            return Some(484);
        }
        459 => {
            return Some(460);
        }
        460 => {
            l.v75 = l.v77;
            let _ = memcpy(&[l.v77, l.v76, (l.v5 as i64)]);
            return Some(461);
        }
        461 => {
            l.v794 = (l.v5 as i64);
            l.v795 = l.v75;
            l.v796 = ((l.v5 as i64) as u64);
            l.v586 = ((l.a2.wrapping_add(768_i64)) as i32);
            l.v78 = (fmin(&[fmax(&[(l.a2.wrapping_add(94_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v42 = ((l.a2.wrapping_add(90_i64)) as u64);
            l.v679 = (l.v5 as i64);
            l.v652 = (((((l.v652 as i64) >> 32) << 32) | (((l.v78 as i64) as u32) as i64)));
            return Some(if ((l.v42 as i64) != 0_i64) { 462 } else { 468 });
        }
        462 => {
            l.v79 = (l.a2.wrapping_add(89_i64));
            l.v80 = malloc(&[(l.v42 as i64)]);
            return Some(if (l.v80 != 0_i64) { 463 } else { 465 });
        }
        463 => {
            l.v8 = l.v80;
            let _ = memcpy(&[l.v80, l.v79, (l.v42 as i64)]);
            l.v5 = (l.v679 as u64);
            l.v78 = (l.v652 as i32);
            return Some(469);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(466);
        }
        466 => {
            let _ = sub_16c973(&[1_i64, (l.v42 as i64)]);
            return Some(97);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(469);
        }
        469 => {
            let _ = ((l.v81 as i64), (l.v528 as i64));
            l.v797 = ((l.v42 as i64) as u64);
            l.v798 = l.v8;
            l.v82 = ((l.a2.wrapping_add(95_i64)) as f32);
            l.v799 = ((l.v42 as i64) as u64);
            l.v83 = ((l.a2.wrapping_add(769_i64)) as i8);
            l.v800 = (((l.v641 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v669 = (((((l.v669 as i64) >> 32) << 32) | (((l.v81 as i64) as u32) as i64)));
            l.v801 = (__PAIR64__(&[(l.v78 as i64), (l.v81 as i64)]) as u64);
            l.v804 = ((l.v586 as i64) as i8);
            l.v802 = ((l.v82 as i64) as f32);
            l.v805 = ((l.v83 as i64) as i8);
            l.v803 = (0_i64 as i32);
            l.v84 = 1_i64;
            l.v675 = (0_i64.wrapping_add(1_i64));
            l.v42 = ((l.size as i64) as u64);
            l.v8 = l.v539;
            return Some(if ((l.size as i64) != 0_i64) { 470 } else { 474 });
        }
        470 => {
            l.v85 = malloc(&[(l.size as i64)]);
            return Some(if (l.v85 == 0_i64) { 471 } else { 473 });
        }
        471 => {
            return Some(466);
        }
        472 => {
            return Some(473);
        }
        473 => {
            l.v675 = l.v85;
            let _ = memcpy(&[l.v85, l.src, (l.size as i64)]);
            l.v84 = 1_i64;
            return Some(474);
        }
        474 => {
            return Some(if ((l.v5 as i64) != ((0.0_f64).to_bits() as i64)) { 475 } else { 479 });
        }
        475 => {
            l.v86 = malloc(&[(l.v5 as i64)]);
            return Some(if (l.v86 == 0_i64) { 476 } else { 478 });
        }
        476 => {
            return Some(484);
        }
        477 => {
            return Some(478);
        }
        478 => {
            l.v87 = l.v86;
            let _ = memcpy(&[l.v86, l.v75, (l.v5 as i64)]);
            l.v84 = l.v87;
            return Some(479);
        }
        479 => {
            let _ = (((l.v709 as i64).wrapping_add(0_i64)), l.v84);
            l.v5 = ((l.n as i64) as u64);
            return Some(if ((l.n as i64) == ((0.0_f64).to_bits() as i64)) { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part12(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bd1400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v687 = 1_i64;
            l.v89 = ((l.v623 as i64) as u8);
            return Some(497);
        }
        481 => {
            return Some(482);
        }
        482 => {
            l.v88 = malloc(&[(l.n as i64)]);
            l.v89 = ((l.v623 as i64) as u8);
            return Some(if (l.v88 == 0_i64) { 483 } else { 496 });
        }
        483 => {
            return Some(484);
        }
        484 => {
            let _ = sub_16c973(&[1_i64, (l.v5 as i64)]);
            return Some(485);
        }
        485 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 486 } else { 491 });
        }
        486 => {
            l.v525 = ((l.v5 as i64).wrapping_add(8_i64));
            return Some(487);
        }
        487 => {
            return Some(if ((l.v525.wrapping_sub(1_i64)) != 0_i64) { 488 } else { 489 });
        }
        488 => {
            return Some(489);
        }
        489 => {
            l.v525 = (l.v525 as i64).wrapping_add(3_i64);
            l.v711 = (l.v711 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v711 != 0_i64) { 487 } else { 490 });
        }
        490 => {
            return Some(491);
        }
        491 => {
            l.v165 = (l.v5 as i64);
            l.a1 = ((l.v646 as i64) as u64);
            l.v164 = ((l.v586 as i64) as i32);
            return Some(if (l.v691 == 0_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(350);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(348);
        }
        495 => {
            return Some(496);
        }
        496 => {
            l.v687 = l.v88;
            let _ = memcpy(&[l.v88, l.s1, (l.n as i64)]);
            return Some(497);
        }
        497 => {
            l.v821 = (l.v800 as i64);
            let _ = ((l.v822.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v822.wrapping_add(1_i64)), ((l.v800 as i64).wrapping_add(4_i64)));
            let _ = (0_i64, 0_i64);
            l.v824 = (l.v797 as i64);
            let _ = (((l.v825 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v825 as i64).wrapping_add(1_i64)), (l.v802 as i64));
            let _ = (0_i64, 0_i64);
            l.v827 = (l.v805 as i64);
            l.v828 = 0_i64;
            let _ = sub_30d440(&[l.dest, 0_i64, l.v821]);
            l.v694 = l.dest;
            l.v714 = ((l.v809 as i64).wrapping_add(1_i64));
            l.v715 = (l.v809 as i64);
            l.v614 = sub_bd1400(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 498 } else { 499 });
        }
        498 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(499);
        }
        499 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 500 } else { 501 });
        }
        500 => {
            let _ = free(&[(l.v793.wrapping_add(0_i64))]);
            return Some(501);
        }
        501 => {
            return Some(if (l.v794 != 0_i64) { 502 } else { 503 });
        }
        502 => {
            let _ = free(&[l.v795]);
            return Some(503);
        }
        503 => {
            return Some(if ((l.v797 as i64) != 0_i64) { 504 } else { 505 });
        }
        504 => {
            let _ = free(&[l.v798]);
            return Some(505);
        }
        505 => {
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), 1_i64);
            l.v650 = (0_i64 as i8);
            return Some(506);
        }
        506 => {
            l.v65 = ((l.v678 as i64) as f64);
            return Some(507);
        }
        507 => {
            l.na = ((l.v5 as i64) as u64);
            l.srcc = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v690 as i64)])]) as i32);
            l.v204 = ((l.v689 as i64) as f32);
            let _ = ((l.v636 as i64), (l.v204 as i64));
            l.v205 = ((l.v688 as i64) as f32);
            let _ = (l.v632, (l.v205 as i64));
            l.v206 = ((l.v673 as i64) as f32);
            let _ = ((l.v688 as i64), (l.v206 as i64));
            l.v207 = ((l.v670 as i64) as f32);
            let _ = ((l.v689 as i64), (l.v207 as i64));
            l.v208 = ((l.v65 as i64) as f32);
            let _ = ((l.v690 as i64), (l.v208 as i64));
            l.v209 = ((l.v616 as i64) as f32);
            l.s1b = ((l.v209 as i64) as f32);
            l.v643 = ((l.v89 as i64) as i32);
            l.v210 = (l.a2.wrapping_add(109_i64));
            return Some(if (((l.a2.wrapping_add(1180_i64)) | (if (l.v210 != -1_i64) { 1_i64 } else { 0_i64 })) != 1_i64) { 508 } else { 510 });
        }
        508 => {
            l.v617 = (0_i64 as i32);
            l.v624 = (0_i64 as i8);
            l.v674 = l.v8;
            l.v530 = (0_i64 as u8);
            l.v227 = ((l.v589 as i64) as i8);
            return Some(1176);
        }
        509 => {
            return Some(510);
        }
        510 => {
            l.v211 = (l.a2.wrapping_add(110_i64));
            l.v212 = ((l.a2.wrapping_add(111_i64)) as u64);
            l.v213 = ((if ((l.v210 != -1_i64) && ((l.v212 as i64) != 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 != 0_i64) { 511 } else { 515 });
        }
        511 => {
            l.v821 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v821);
            l.v480 = l.v211;
            l.v481 = ((l.v212 as i64) as u64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            l.v212 = ((l.v481 as i64) as u64);
            l.v211 = l.v480;
            return Some(if (!((l.v213 as i64) != 0_i64)) { 512 } else { 514 });
        }
        512 => {
            return Some(526);
        }
        513 => {
            return Some(514);
        }
        514 => {
            return Some(519);
        }
        515 => {
            return Some(if (!((l.v213 as i64) != 0_i64)) { 516 } else { 518 });
        }
        516 => {
            return Some(526);
        }
        517 => {
            return Some(518);
        }
        518 => {
            return Some(519);
        }
        519 => {
            l.v214 = sub_a343d0(&[l.v211, (l.v212 as i64)]);
            return Some(if (l.v214 == 0_i64) { 520 } else { 522 });
        }
        _ => None,
    }
}

// split-helper 14/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part13(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(526);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(if (((l.v214.wrapping_add(16_i64)) != 1_i64) || ((l.v214.wrapping_add(24_i64)) != ((4.0_f64).to_bits() as i64))) { 523 } else { 536 });
        }
        523 => {
            return Some(if (_InterlockedDecrement64(&[l.v214]) == 0_i64) { 524 } else { 525 });
        }
        524 => {
            let _ = sub_a37490(&[l.v214]);
            return Some(525);
        }
        525 => {
            return Some(526);
        }
        526 => {
            l.v214 = sub_a343d0(&[0_i64, 4_i64]);
            return Some(if (l.v214 == 0_i64) { 527 } else { 535 });
        }
        527 => {
            l.v230 = 16_i64;
            l.v231 = malloc(&[16_i64]);
            return Some(if (l.v231 != 0_i64) { 528 } else { 532 });
        }
        528 => {
            l.v232 = l.v231;
            let _ = (l.v231, 0_i64);
            return Some(if ((l.v8.wrapping_sub(1_i64)) <= -3_i64) { 529 } else { 530 });
        }
        529 => {
            l.v233 = l.v231;
            let _ = free(&[l.v658]);
            l.v232 = l.v233;
            return Some(530);
        }
        530 => {
            l.v617 = (0_i64 as i32);
            l.v624 = (0_i64 as i8);
            l.v674 = 0_i64;
            l.v234 = (0_i64 as u8);
            l.v227 = ((l.v589 as i64) as i8);
            return Some(1175);
        }
        531 => {
            return Some(532);
        }
        532 => {
            let _ = sub_16c973(&[1_i64, 16_i64]);
            return Some(533);
        }
        533 => {
            let _ = sub_16c973(&[1_i64, 2097152_i64]);
            return Some(534);
        }
        534 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(535);
        }
        535 => {
            return Some(536);
        }
        536 => {
            l.v556 = l.v214;
            // field: CFrag::base ([f32; 3] @ +208)
            let _ = sub_a06f70(&[0_i64, (l.v214.wrapping_add(208_i64))]);
            l.dest = 0_i64;
            let _ = ((l.v809 as i64), 0_i64);
            let _ = sub_30d440(&[l.v821, 0_i64, l.dest]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 537 } else { 538 });
        }
        537 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(538);
        }
        538 => {
            return Some(if ((l.v8.wrapping_sub(1_i64)) <= -3_i64) { 539 } else { 540 });
        }
        539 => {
            let _ = free(&[l.v658]);
            return Some(540);
        }
        540 => {
            l.v671 = (l.v822.wrapping_add(0_i64));
            l.v215 = (l.v556.wrapping_add(33_i64));
            l.v216 = (-1_i64 as i32);
            l.v674 = l.v821;
            l.v659 = (l.v822.wrapping_add(1_i64));
            return Some(if (l.v215 == 0_i64) { 541 } else { 543 });
        }
        541 => {
            l.v580 = (0_i64 as i32);
            l.v643 = (0_i64 as i32);
            l.v591 = (0_i64 as i32);
            l.v579 = (0_i64 as i32);
            l.v588 = (0_i64 as i32);
            l.v573 = (0_i64 as i32);
            l.v578 = (0_i64 as i32);
            l.v617 = (0_i64 as i32);
            l.v624 = (0_i64 as i8);
            l.v235 = (0_i64 as u8);
            l.v572 = (0_i64 as i8);
            l.v584 = (0_i64 as i8);
            l.v236 = l.v556;
            return Some(1172);
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v558 = (l.v556.wrapping_add(34_i64));
            l.v540 = l.v558;
            l.v529 = (l.v556.wrapping_add(33_i64));
            return Some(544);
        }
        544 => {
            return Some(if (2_i64 != 0_i64) { 545 } else { 583 });
        }
        545 => {
            l.v217 = (l.v215.wrapping_add(360_i64));
            l.v644 = l.v215;
            l.s1c = (l.v215.wrapping_add(626_i64));
            l.v218 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.s1c))));
            l.v219 = -1_i64;
            return Some(546);
        }
        546 => {
            return Some(if (l.v218 == 0_i64) { 547 } else { 549 });
        }
        547 => {
            l.v219 = l.s1c;
            return Some(578);
        }
        548 => {
            return Some(549);
        }
        549 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v220 = (l.v217.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v221 = ((l.v217.wrapping_add(16_i64)) as u64);
            l.v222 = (((l.v221 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v221 as i64) >= 5_i64) { 550 } else { 551 });
        }
        550 => {
            l.v221 = (5_i64 as u64);
            return Some(551);
        }
        551 => {
            l.v223 = ((l.v222 as i64).wrapping_neg());
            l.v224 = (memcmp(&[0_i64, (l.v217.wrapping_add(8_i64)), (l.v221 as i64)]) as i32);
            return Some(if ((l.v224 as i64) != 0_i64) { 552 } else { 553 });
        }
        552 => {
            l.v223 = (l.v224 as i64);
            return Some(553);
        }
        553 => {
            l.v225 = (((if (l.v223 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v223 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v219 = (l.v219 as i64).wrapping_add(1_i64) as i64;
            l.v218 = (l.v218 as i64).wrapping_sub(24_i64);
            l.v217 = l.v220;
            return Some(if ((l.v225 as i64) == 1_i64) { 546 } else { 554 });
        }
        554 => {
            return Some(if ((l.v225 as i64) == 0_i64) { 555 } else { 577 });
        }
        555 => {
            l.v228 = (32_i64.wrapping_mul(l.v219));
            l.v229 = (l.v228.wrapping_add(l.v644));
            return Some(match (l.v644.wrapping_add(l.v228)) {
                0_i64 => 557, /* unrecovered variant at 0x60cae0 */
                1_i64 => 559, /* unrecovered variant at 0x60cae0 */
                2_i64 => 561, /* unrecovered variant at 0x60cae0 */
                3_i64 => 569, /* unrecovered variant at 0x60cae0 */
                _ => 572, /* unrecovered default arm at 0x60cae0 */
            });
        }
        556 => {
            return Some(557);
        }
        557 => {
            l.v624 = (0_i64 as i8);
            return Some(575);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v240 = ((l.v229.wrapping_add(1_i64)) as i8);
            return Some(574);
        }
        _ => None,
    }
}

// split-helper 15/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part14(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v237 = (l.v229.wrapping_add(8_i64));
            return Some(if (l.v237 != 0_i64) { 562 } else { 566 });
        }
        562 => {
            return Some(if (l.v237 == 1_i64) { 563 } else { 564 });
        }
        563 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v238 = ((l.v229.wrapping_add(16_i64)) as f64);
            return Some(565);
        }
        564 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v238 = ((l.v229.wrapping_add(16_i64)) as f64);
            return Some(565);
        }
        565 => {
            return Some(567);
        }
        566 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v241 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v229.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v238 = (((_mm_unpackhi_pd(&[(l.v241 as i64), (l.v241 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v241 as i64).wrapping_add(0_i64)))) as f64);
            return Some(567);
        }
        567 => {
            l.v239 = ((if ((l.v238 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(570);
        }
        568 => {
            return Some(569);
        }
        569 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v239 = ((if ((l.v229.wrapping_add(24_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(570);
        }
        570 => {
            l.v240 = ((if (l.v239 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(574);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v240 = (1_i64 as i8);
            return Some(574);
        }
        573 => {
            return Some(574);
        }
        574 => {
            l.v624 = ((l.v240 as i64) as i8);
            return Some(575);
        }
        575 => {
            l.v226 = l.v529;
            return Some(584);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(578);
        }
        578 => {
            l.v226 = l.v529;
            return Some(if (l.v540 != 0_i64) { 579 } else { 581 });
        }
        579 => {
            l.v540 = (l.v540 as i64).wrapping_sub(1_i64) as i64;
            l.v215 = (l.v644.wrapping_add(((8_i64.wrapping_mul(l.v219)).wrapping_add(632_i64))));
            return Some(544);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(583);
        }
        582 => {
            return Some(544);
        }
        583 => {
            l.v624 = (0_i64 as i8);
            return Some(584);
        }
        584 => {
            l.v242 = l.v226;
            return Some(585);
        }
        585 => {
            return Some(if (2_i64 != 0_i64) { 586 } else { 604 });
        }
        586 => {
            l.v243 = (l.v242.wrapping_add(360_i64));
            l.v645 = l.v242;
            l.v541 = (l.v242.wrapping_add(626_i64));
            l.v244 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v541))));
            l.v245 = -1_i64;
            return Some(587);
        }
        587 => {
            return Some(if (l.v244 == 0_i64) { 588 } else { 590 });
        }
        588 => {
            l.v245 = l.v541;
            return Some(597);
        }
        589 => {
            return Some(590);
        }
        590 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v246 = (l.v243.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v247 = ((l.v243.wrapping_add(16_i64)) as u64);
            l.v248 = (((l.v247 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v247 as i64) >= 7_i64) { 591 } else { 592 });
        }
        591 => {
            l.v247 = (7_i64 as u64);
            return Some(592);
        }
        592 => {
            l.v249 = ((l.v248 as i64).wrapping_neg());
            l.v250 = (memcmp(&[0_i64, (l.v243.wrapping_add(8_i64)), (l.v247 as i64)]) as i32);
            return Some(if ((l.v250 as i64) != 0_i64) { 593 } else { 594 });
        }
        593 => {
            l.v249 = (l.v250 as i64);
            return Some(594);
        }
        594 => {
            l.v251 = (((if (l.v249 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v249 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v245 = (l.v245 as i64).wrapping_add(1_i64) as i64;
            l.v244 = (l.v244 as i64).wrapping_sub(24_i64);
            l.v243 = l.v246;
            return Some(if ((l.v251 as i64) == 1_i64) { 587 } else { 595 });
        }
        595 => {
            return Some(if ((l.v251 as i64) != 0_i64) { 596 } else { 602 });
        }
        596 => {
            return Some(597);
        }
        597 => {
            l.v216 = (-1_i64 as i32);
            l.v252 = l.v529;
            l.v253 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v253 as i64) != 0_i64)) { 598 } else { 600 });
        }
        598 => {
            l.v242 = (l.v645.wrapping_add(((8_i64.wrapping_mul(l.v245)).wrapping_add(632_i64))));
            return Some(585);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part15(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v236 = l.v556;
            return Some(606);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(604);
        }
        603 => {
            return Some(585);
        }
        604 => {
            l.v254 = (32_i64.wrapping_mul(l.v245));
            l.v255 = ((l.v645.wrapping_add(l.v254)) as i8);
            return Some(if ((l.v255 as i64) == 0_i64) { 605 } else { 608 });
        }
        605 => {
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            l.v252 = l.v529;
            return Some(606);
        }
        606 => {
            l.v257 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(650);
        }
        607 => {
            return Some(608);
        }
        608 => {
            l.v256 = (l.v254.wrapping_add(l.v645));
            l.v257 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v255 as i64) == 4_i64) { 609 } else { 623 });
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(if true { 611 } else { 618 });
        }
        611 => {
            l.v258 = (l.v256.wrapping_add(3_i64));
            return Some(if (l.v258 != 1_i64) { 612 } else { 614 });
        }
        612 => {
            return Some(618);
        }
        613 => {
            return Some(614);
        }
        614 => {
            l.v256 = (l.v256.wrapping_add(2_i64));
            l.v255 = (l.v256 as i8);
            return Some(if (l.v256 != 4_i64) { 615 } else { 617 });
        }
        615 => {
            return Some(624);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(610);
        }
        618 => {
            return Some(if (l.v258 != 0_i64) { 619 } else { 621 });
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v257 = (0_i64 as f64);
            return Some(621);
        }
        621 => {
            return Some(622);
        }
        622 => {
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(645);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(match (l.v255 as i64) {
                0_i64 => 626, /* unrecovered variant at 0x60cae0 */
                1_i64 => 628, /* unrecovered variant at 0x60cae0 */
                2_i64 => 630, /* unrecovered variant at 0x60cae0 */
                3_i64 => 638, /* unrecovered variant at 0x60cae0 */
                4_i64 => 640, /* unrecovered variant at 0x60cae0 */
                5_i64 => 642, /* unrecovered variant at 0x60cae0 */
                _ => 644, /* unrecovered default arm at 0x60cae0 */
            });
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(622);
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v257 = ((l.v256.wrapping_add(1_i64)) as f64);
            return Some(622);
        }
        629 => {
            return Some(630);
        }
        630 => {
            l.v275 = (l.v256.wrapping_add(1_i64));
            return Some(if (l.v275 == 0_i64) { 631 } else { 633 });
        }
        631 => {
            l.v277 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v256.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v257 = (((_mm_unpackhi_pd(&[(l.v277 as i64), (l.v277 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v277 as i64).wrapping_add(0_i64)))) as f64);
            return Some(622);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v236 = l.v556;
            return Some(if (l.v275 == 1_i64) { 634 } else { 635 });
        }
        634 => {
            l.v257 = ((l.v256.wrapping_add(2_i64)) as f64);
            return Some(636);
        }
        635 => {
            l.v257 = ((l.v256.wrapping_add(2_i64)) as f64);
            return Some(636);
        }
        636 => {
            l.v216 = (-1_i64 as i32);
            return Some(644);
        }
        637 => {
            return Some(638);
        }
        638 => {
            l.v257 = (sub_a05bb0(&[(l.v256.wrapping_add(2_i64)), (l.v256.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v236 = l.v556;
            l.v252 = (l.v556.wrapping_add(33_i64));
            l.v216 = (-1_i64 as i32);
            return Some(646);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part16(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(322);
        }
        641 => {
            return Some(642);
        }
        642 => {
            return Some(620);
        }
        643 => {
            return Some(644);
        }
        644 => {
            return Some(645);
        }
        645 => {
            l.v252 = l.v529;
            return Some(646);
        }
        646 => {
            return Some(if ((l.v257 as i64) == ((0.0_f64).to_bits() as i64)) { 647 } else { 649 });
        }
        647 => {
            return Some(606);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(650);
        }
        650 => {
            l.v259 = (((l.v616 as i64).wrapping_mul((l.v257 as i64))) as f64);
            l.v260 = ((((l.v260 as u32) as i64) | (0_i64.wrapping_shl(32))) as f64);
            let _ = ((l.v260 as i64), (l.v259 as i64));
            l.s1b = ((l.v260 as i64) as f32);
            return Some(if (l.v252 == 0_i64) { 651 } else { 655 });
        }
        651 => {
            l.v580 = (0_i64 as i32);
            l.v643 = (0_i64 as i32);
            return Some(652);
        }
        652 => {
            l.v591 = (0_i64 as i32);
            return Some(653);
        }
        653 => {
            l.v579 = (0_i64 as i32);
            l.v588 = (0_i64 as i32);
            return Some(832);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.srcd = (l.v236.wrapping_add(34_i64));
            l.v643 = (0_i64 as i32);
            l.v531 = l.v252;
            l.v261 = l.v252;
            return Some(656);
        }
        656 => {
            return Some(if (2_i64 != 0_i64) { 657 } else { 716 });
        }
        657 => {
            l.v262 = (l.v261.wrapping_add(360_i64));
            l.v542 = l.v261;
            l.v559 = (l.v261.wrapping_add(626_i64));
            l.v263 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v559))));
            l.v264 = -1_i64;
            return Some(658);
        }
        658 => {
            return Some(if (l.v263 == 0_i64) { 659 } else { 661 });
        }
        659 => {
            l.v264 = l.v559;
            return Some(711);
        }
        660 => {
            return Some(661);
        }
        661 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v265 = (l.v262.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v266 = ((l.v262.wrapping_add(16_i64)) as u64);
            l.v267 = (((l.v266 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v266 as i64) >= 6_i64) { 662 } else { 663 });
        }
        662 => {
            l.v266 = (6_i64 as u64);
            return Some(663);
        }
        663 => {
            l.v268 = ((l.v267 as i64).wrapping_neg());
            l.v269 = (memcmp(&[0_i64, (l.v262.wrapping_add(8_i64)), (l.v266 as i64)]) as i32);
            return Some(if ((l.v269 as i64) != 0_i64) { 664 } else { 665 });
        }
        664 => {
            l.v268 = (l.v269 as i64);
            return Some(665);
        }
        665 => {
            l.v270 = (((if (l.v268 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v268 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v264 = (l.v264 as i64).wrapping_add(1_i64) as i64;
            l.v263 = (l.v263 as i64).wrapping_sub(24_i64);
            l.v262 = l.v265;
            return Some(if ((l.v270 as i64) == 1_i64) { 658 } else { 666 });
        }
        666 => {
            return Some(if ((l.v270 as i64) == 0_i64) { 667 } else { 710 });
        }
        667 => {
            l.v271 = (32_i64.wrapping_mul(l.v264));
            l.v272 = ((l.v542.wrapping_add(l.v271)) as i8);
            return Some(if ((l.v272 as i64) != 0_i64) { 668 } else { 707 });
        }
        668 => {
            l.v273 = (l.v271.wrapping_add(l.v542));
            l.v260 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v272 as i64) == 4_i64) { 669 } else { 683 });
        }
        669 => {
            return Some(670);
        }
        670 => {
            return Some(if true { 671 } else { 678 });
        }
        671 => {
            l.v274 = (l.v273.wrapping_add(3_i64));
            return Some(if (l.v274 != 1_i64) { 672 } else { 674 });
        }
        672 => {
            return Some(678);
        }
        673 => {
            return Some(674);
        }
        674 => {
            l.v273 = (l.v273.wrapping_add(2_i64));
            l.v272 = (l.v273 as i8);
            return Some(if (l.v273 != 4_i64) { 675 } else { 677 });
        }
        675 => {
            return Some(684);
        }
        676 => {
            return Some(677);
        }
        677 => {
            return Some(670);
        }
        678 => {
            return Some(if (l.v274 != 0_i64) { 679 } else { 681 });
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part17(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v260 = (0_i64 as f64);
            return Some(681);
        }
        681 => {
            return Some(682);
        }
        682 => {
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(706);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(match (l.v272 as i64) {
                0_i64 => 686, /* unrecovered variant at 0x60cae0 */
                1_i64 => 688, /* unrecovered variant at 0x60cae0 */
                2_i64 => 690, /* unrecovered variant at 0x60cae0 */
                3_i64 => 699, /* unrecovered variant at 0x60cae0 */
                4_i64 => 701, /* unrecovered variant at 0x60cae0 */
                5_i64 => 703, /* unrecovered variant at 0x60cae0 */
                _ => 705, /* unrecovered default arm at 0x60cae0 */
            });
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(682);
        }
        687 => {
            return Some(688);
        }
        688 => {
            l.v260 = ((l.v273.wrapping_add(1_i64)) as f64);
            return Some(682);
        }
        689 => {
            return Some(690);
        }
        690 => {
            l.v276 = (l.v273.wrapping_add(1_i64));
            return Some(if (l.v276 == 0_i64) { 691 } else { 693 });
        }
        691 => {
            l.v278 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v273.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v260 = (((_mm_unpackhi_pd(&[(l.v278 as i64), (l.v278 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v278 as i64).wrapping_add(0_i64)))) as f64);
            return Some(682);
        }
        692 => {
            return Some(693);
        }
        693 => {
            l.v236 = l.v556;
            return Some(if (l.v276 == 1_i64) { 694 } else { 695 });
        }
        694 => {
            l.v260 = ((l.v273.wrapping_add(2_i64)) as f64);
            return Some(696);
        }
        695 => {
            l.v260 = ((l.v273.wrapping_add(2_i64)) as f64);
            return Some(696);
        }
        696 => {
            return Some(697);
        }
        697 => {
            l.v216 = (-1_i64 as i32);
            return Some(705);
        }
        698 => {
            return Some(699);
        }
        699 => {
            l.v260 = (sub_a05bb0(&[(l.v273.wrapping_add(2_i64)), (l.v273.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v236 = l.v556;
            l.v531 = (l.v556.wrapping_add(33_i64));
            return Some(697);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(322);
        }
        702 => {
            return Some(703);
        }
        703 => {
            return Some(680);
        }
        704 => {
            return Some(705);
        }
        705 => {
            return Some(706);
        }
        706 => {
            l.v643 = ((if ((l.v260 as i64) > ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i32);
            return Some(708);
        }
        707 => {
            l.v643 = (0_i64 as i32);
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(708);
        }
        708 => {
            return Some(717);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(711);
        }
        711 => {
            l.v236 = l.v556;
            return Some(if (l.srcd != 0_i64) { 712 } else { 714 });
        }
        712 => {
            l.srcd = (l.srcd as i64).wrapping_sub(1_i64) as i64;
            l.v261 = (l.v542.wrapping_add(((8_i64.wrapping_mul(l.v264)).wrapping_add(632_i64))));
            return Some(656);
        }
        713 => {
            return Some(714);
        }
        714 => {
            return Some(716);
        }
        715 => {
            return Some(656);
        }
        716 => {
            l.v216 = (-1_i64 as i32);
            return Some(717);
        }
        717 => {
            l.srcc = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v260 as i64)])]) as i32);
            return Some(if (l.v531 == 0_i64) { 718 } else { 720 });
        }
        718 => {
            l.v580 = (0_i64 as i32);
            return Some(652);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part18(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v636 = ((l.v236.wrapping_add(34_i64)) as u64);
            l.v279 = l.v531;
            return Some(721);
        }
        721 => {
            l.v280 = (l.v279.wrapping_add(360_i64));
            l.v543 = l.v279;
            l.v560 = (l.v279.wrapping_add(626_i64));
            l.v281 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v560))));
            l.v282 = -1_i64;
            return Some(722);
        }
        722 => {
            return Some(if (l.v281 == 0_i64) { 723 } else { 729 });
        }
        723 => {
            l.v282 = l.v560;
            return Some(724);
        }
        724 => {
            l.v289 = l.v531;
            l.v236 = l.v556;
            return Some(if ((l.v636 as i64) == 0_i64) { 725 } else { 727 });
        }
        725 => {
            l.v591 = (0_i64 as i32);
            return Some(782);
        }
        726 => {
            return Some(727);
        }
        727 => {
            l.v636 = (l.v636 as i64).wrapping_sub(1_i64) as u64;
            l.v279 = (l.v543.wrapping_add(((8_i64.wrapping_mul(l.v282)).wrapping_add(632_i64))));
            return Some(721);
        }
        728 => {
            return Some(729);
        }
        729 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v283 = (l.v280.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v284 = ((l.v280.wrapping_add(16_i64)) as u64);
            l.v285 = (((l.v284 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v284 as i64) >= 6_i64) { 730 } else { 731 });
        }
        730 => {
            l.v284 = (6_i64 as u64);
            return Some(731);
        }
        731 => {
            l.v286 = ((l.v285 as i64).wrapping_neg());
            l.v287 = (memcmp(&[0_i64, (l.v280.wrapping_add(8_i64)), (l.v284 as i64)]) as i32);
            return Some(if ((l.v287 as i64) != 0_i64) { 732 } else { 733 });
        }
        732 => {
            l.v286 = (l.v287 as i64);
            return Some(733);
        }
        733 => {
            l.v288 = (((if (l.v286 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v286 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v282 = (l.v282 as i64).wrapping_add(1_i64) as i64;
            l.v281 = (l.v281 as i64).wrapping_sub(24_i64);
            l.v280 = l.v283;
            return Some(if ((l.v288 as i64) == 1_i64) { 722 } else { 734 });
        }
        734 => {
            return Some(if ((l.v288 as i64) != 0_i64) { 735 } else { 737 });
        }
        735 => {
            return Some(724);
        }
        736 => {
            return Some(737);
        }
        737 => {
            l.v290 = (32_i64.wrapping_mul(l.v282));
            l.v291 = ((l.v543.wrapping_add(l.v290)) as i8);
            return Some(if ((l.v291 as i64) == 0_i64) { 738 } else { 740 });
        }
        738 => {
            l.v591 = (0_i64 as i32);
            l.v236 = l.v556;
            l.v289 = l.v531;
            return Some(782);
        }
        739 => {
            return Some(740);
        }
        740 => {
            l.v292 = (l.v290.wrapping_add(l.v543));
            l.v293 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v291 as i64) == 4_i64) { 741 } else { 755 });
        }
        741 => {
            return Some(742);
        }
        742 => {
            return Some(if true { 743 } else { 750 });
        }
        743 => {
            l.v294 = (l.v292.wrapping_add(3_i64));
            return Some(if (l.v294 != 1_i64) { 744 } else { 746 });
        }
        744 => {
            return Some(750);
        }
        745 => {
            return Some(746);
        }
        746 => {
            l.v292 = (l.v292.wrapping_add(2_i64));
            l.v291 = (l.v292 as i8);
            return Some(if (l.v292 != 4_i64) { 747 } else { 749 });
        }
        747 => {
            return Some(756);
        }
        748 => {
            return Some(749);
        }
        749 => {
            return Some(742);
        }
        750 => {
            return Some(if (l.v294 != 0_i64) { 751 } else { 753 });
        }
        751 => {
            return Some(752);
        }
        752 => {
            l.v293 = (0_i64 as f64);
            return Some(753);
        }
        753 => {
            return Some(754);
        }
        754 => {
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(777);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(match (l.v291 as i64) {
                0_i64 => 758, /* unrecovered variant at 0x60cae0 */
                1_i64 => 760, /* unrecovered variant at 0x60cae0 */
                2_i64 => 762, /* unrecovered variant at 0x60cae0 */
                3_i64 => 770, /* unrecovered variant at 0x60cae0 */
                4_i64 => 772, /* unrecovered variant at 0x60cae0 */
                5_i64 => 774, /* unrecovered variant at 0x60cae0 */
                _ => 776, /* unrecovered default arm at 0x60cae0 */
            });
        }
        757 => {
            return Some(758);
        }
        758 => {
            return Some(754);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part19(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v293 = ((l.v292.wrapping_add(1_i64)) as f64);
            return Some(754);
        }
        761 => {
            return Some(762);
        }
        762 => {
            l.v397 = (l.v292.wrapping_add(1_i64));
            return Some(if (l.v397 == 0_i64) { 763 } else { 765 });
        }
        763 => {
            l.v402 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v292.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v293 = (((_mm_unpackhi_pd(&[(l.v402 as i64), (l.v402 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v402 as i64).wrapping_add(0_i64)))) as f64);
            return Some(754);
        }
        764 => {
            return Some(765);
        }
        765 => {
            l.v236 = l.v556;
            return Some(if (l.v397 == 1_i64) { 766 } else { 767 });
        }
        766 => {
            l.v293 = ((l.v292.wrapping_add(2_i64)) as f64);
            return Some(768);
        }
        767 => {
            l.v293 = ((l.v292.wrapping_add(2_i64)) as f64);
            return Some(768);
        }
        768 => {
            l.v216 = (-1_i64 as i32);
            return Some(776);
        }
        769 => {
            return Some(770);
        }
        770 => {
            l.v293 = (sub_a05bb0(&[(l.v292.wrapping_add(2_i64)), (l.v292.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v236 = l.v556;
            l.v289 = (l.v556.wrapping_add(33_i64));
            l.v216 = (-1_i64 as i32);
            return Some(778);
        }
        771 => {
            return Some(772);
        }
        772 => {
            return Some(322);
        }
        773 => {
            return Some(774);
        }
        774 => {
            return Some(752);
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(777);
        }
        777 => {
            l.v289 = l.v531;
            return Some(778);
        }
        778 => {
            l.v358 = ((l.v293 as i64) as f32);
            let _ = ((l.v636 as i64), (l.v358 as i64));
            l.v591 = (1_i64 as i32);
            return Some(if (l.v289 == 0_i64) { 779 } else { 781 });
        }
        779 => {
            l.v580 = (0_i64 as i32);
            return Some(653);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(782);
        }
        782 => {
            l.v632 = (l.v236.wrapping_add(34_i64));
            l.v532 = l.v289;
            l.v359 = l.v289;
            return Some(783);
        }
        783 => {
            return Some(if (2_i64 != 0_i64) { 784 } else { 807 });
        }
        784 => {
            l.v360 = (l.v359.wrapping_add(360_i64));
            l.v544 = l.v359;
            l.v561 = (l.v359.wrapping_add(626_i64));
            l.v361 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v561))));
            l.v362 = -1_i64;
            return Some(785);
        }
        785 => {
            return Some(if (2_i64 != 0_i64) { 786 } else { 798 });
        }
        786 => {
            return Some(if (l.v361 == 0_i64) { 787 } else { 789 });
        }
        787 => {
            l.v362 = l.v561;
            return Some(800);
        }
        788 => {
            return Some(789);
        }
        789 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v363 = (l.v360.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v364 = ((l.v360.wrapping_add(16_i64)) as u64);
            l.v365 = (((l.v364 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v364 as i64) >= 4_i64) { 790 } else { 791 });
        }
        790 => {
            l.v364 = (4_i64 as u64);
            return Some(791);
        }
        791 => {
            l.v366 = ((l.v365 as i64).wrapping_neg());
            l.v367 = (memcmp(&[0_i64, (l.v360.wrapping_add(8_i64)), (l.v364 as i64)]) as i32);
            return Some(if ((l.v367 as i64) != 0_i64) { 792 } else { 793 });
        }
        792 => {
            l.v366 = (l.v367 as i64);
            return Some(793);
        }
        793 => {
            l.v368 = (((if (l.v366 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v366 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v362 = (l.v362 as i64).wrapping_add(1_i64) as i64;
            l.v361 = (l.v361 as i64).wrapping_sub(24_i64);
            l.v360 = l.v363;
            return Some(if ((l.v368 as i64) == 1_i64) { 794 } else { 796 });
        }
        794 => {
            return Some(785);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(798);
        }
        797 => {
            return Some(785);
        }
        798 => {
            return Some(if ((l.v368 as i64) != 0_i64) { 799 } else { 805 });
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part20(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v369 = l.v532;
            l.v236 = l.v556;
            return Some(if (l.v632 != 0_i64) { 801 } else { 803 });
        }
        801 => {
            l.v632 = (l.v632 as i64).wrapping_sub(1_i64) as i64;
            l.v359 = (l.v544.wrapping_add(((8_i64.wrapping_mul(l.v362)).wrapping_add(632_i64))));
            return Some(783);
        }
        802 => {
            return Some(803);
        }
        803 => {
            l.v588 = (0_i64 as i32);
            return Some(809);
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(807);
        }
        806 => {
            return Some(783);
        }
        807 => {
            l.v370 = (32_i64.wrapping_mul(l.v362));
            l.v369 = l.v532;
            return Some(if ((l.v544.wrapping_add(l.v370)) != 0_i64) { 808 } else { 811 });
        }
        808 => {
            l.v371 = (sub_a32770(&[(l.v370.wrapping_add(l.v544))]) as f32);
            let _ = (l.v632, (l.v371 as i64));
            l.v236 = l.v556;
            l.v369 = (l.v556.wrapping_add(33_i64));
            l.v588 = (1_i64 as i32);
            return Some(809);
        }
        809 => {
            l.v216 = (-1_i64 as i32);
            return Some(812);
        }
        810 => {
            return Some(811);
        }
        811 => {
            l.v588 = (0_i64 as i32);
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(812);
        }
        812 => {
            return Some(if (l.v369 == 0_i64) { 813 } else { 815 });
        }
        813 => {
            l.v580 = (0_i64 as i32);
            l.v579 = (0_i64 as i32);
            return Some(832);
        }
        814 => {
            return Some(815);
        }
        815 => {
            l.v562 = (l.v236.wrapping_add(34_i64));
            l.v533 = l.v369;
            l.v372 = l.v369;
            return Some(816);
        }
        816 => {
            return Some(if (2_i64 != 0_i64) { 817 } else { 843 });
        }
        817 => {
            l.v373 = (l.v372.wrapping_add(360_i64));
            l.v545 = l.v372;
            l.v574 = (l.v372.wrapping_add(626_i64));
            l.v374 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v574))));
            l.v375 = -1_i64;
            return Some(818);
        }
        818 => {
            return Some(if (l.v374 == 0_i64) { 819 } else { 821 });
        }
        819 => {
            l.v375 = l.v574;
            return Some(838);
        }
        820 => {
            return Some(821);
        }
        821 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v376 = (l.v373.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v377 = ((l.v373.wrapping_add(16_i64)) as u64);
            l.v378 = (((l.v377 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v377 as i64) >= 4_i64) { 822 } else { 823 });
        }
        822 => {
            l.v377 = (4_i64 as u64);
            return Some(823);
        }
        823 => {
            l.v379 = ((l.v378 as i64).wrapping_neg());
            l.v380 = (memcmp(&[0_i64, (l.v373.wrapping_add(8_i64)), (l.v377 as i64)]) as i32);
            return Some(if ((l.v380 as i64) != 0_i64) { 824 } else { 825 });
        }
        824 => {
            l.v379 = (l.v380 as i64);
            return Some(825);
        }
        825 => {
            l.v381 = (((if (l.v379 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v379 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v375 = (l.v375 as i64).wrapping_add(1_i64) as i64;
            l.v374 = (l.v374 as i64).wrapping_sub(24_i64);
            l.v373 = l.v376;
            return Some(if ((l.v381 as i64) == 1_i64) { 818 } else { 826 });
        }
        826 => {
            return Some(if ((l.v381 as i64) == 0_i64) { 827 } else { 837 });
        }
        827 => {
            l.v382 = (32_i64.wrapping_mul(l.v375));
            return Some(if ((l.v545.wrapping_add(l.v382)) != 0_i64) { 828 } else { 835 });
        }
        828 => {
            l.v682 = (fmin(&[fmax(&[sub_a32770(&[(l.v382.wrapping_add(l.v545))]), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v236 = l.v556;
            l.v383 = (l.v556.wrapping_add(33_i64));
            l.v579 = (1_i64 as i32);
            l.v216 = (-1_i64 as i32);
            return Some(if (l.v383 != 0_i64) { 829 } else { 831 });
        }
        829 => {
            return Some(844);
        }
        830 => {
            return Some(831);
        }
        831 => {
            l.v580 = (0_i64 as i32);
            return Some(832);
        }
        832 => {
            l.v573 = (0_i64 as i32);
            l.v578 = (0_i64 as i32);
            l.v617 = (0_i64 as i32);
            l.v235 = (0_i64 as u8);
            l.v572 = (0_i64 as i8);
            return Some(833);
        }
        833 => {
            l.v584 = (0_i64 as i8);
            return Some(1172);
        }
        834 => {
            return Some(835);
        }
        835 => {
            l.v579 = (0_i64 as i32);
            l.v236 = l.v556;
            l.v383 = l.v533;
            return Some(844);
        }
        836 => {
            return Some(837);
        }
        837 => {
            return Some(838);
        }
        838 => {
            l.v236 = l.v556;
            return Some(if (l.v562 != 0_i64) { 839 } else { 841 });
        }
        839 => {
            l.v562 = (l.v562 as i64).wrapping_sub(1_i64) as i64;
            l.v372 = (l.v545.wrapping_add(((8_i64.wrapping_mul(l.v375)).wrapping_add(632_i64))));
            return Some(816);
        }
        _ => None,
    }
}

// split-helper 22/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part21(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            return Some(843);
        }
        842 => {
            return Some(816);
        }
        843 => {
            l.v579 = (0_i64 as i32);
            l.v383 = l.v533;
            return Some(844);
        }
        844 => {
            l.v626 = (l.v236.wrapping_add(34_i64));
            l.v563 = l.v626;
            l.v534 = l.v383;
            l.v384 = l.v383;
            return Some(845);
        }
        845 => {
            return Some(if (2_i64 != 0_i64) { 846 } else { 884 });
        }
        846 => {
            l.v385 = (l.v384.wrapping_add(360_i64));
            l.v546 = l.v384;
            l.v575 = (l.v384.wrapping_add(626_i64));
            l.v386 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v575))));
            l.v387 = -1_i64;
            return Some(847);
        }
        847 => {
            return Some(if (l.v386 == 0_i64) { 848 } else { 850 });
        }
        848 => {
            l.v387 = l.v575;
            return Some(879);
        }
        849 => {
            return Some(850);
        }
        850 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v388 = (l.v385.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v389 = ((l.v385.wrapping_add(16_i64)) as u64);
            l.v390 = (((l.v389 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v389 as i64) >= 3_i64) { 851 } else { 852 });
        }
        851 => {
            l.v389 = (3_i64 as u64);
            return Some(852);
        }
        852 => {
            l.v391 = ((l.v390 as i64).wrapping_neg());
            l.v392 = (memcmp(&[0_i64, (l.v385.wrapping_add(8_i64)), (l.v389 as i64)]) as i32);
            return Some(if ((l.v392 as i64) != 0_i64) { 853 } else { 854 });
        }
        853 => {
            l.v391 = (l.v392 as i64);
            return Some(854);
        }
        854 => {
            l.v393 = (((if (l.v391 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v391 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v387 = (l.v387 as i64).wrapping_add(1_i64) as i64;
            l.v386 = (l.v386 as i64).wrapping_sub(24_i64);
            l.v385 = l.v388;
            return Some(if ((l.v393 as i64) == 1_i64) { 847 } else { 855 });
        }
        855 => {
            return Some(if ((l.v393 as i64) == 0_i64) { 856 } else { 878 });
        }
        856 => {
            l.v395 = (32_i64.wrapping_mul(l.v387));
            l.v396 = (l.v395.wrapping_add(l.v546));
            return Some(match (l.v546.wrapping_add(l.v395)) {
                0_i64 => 858, /* unrecovered variant at 0x60cae0 */
                1_i64 => 860, /* unrecovered variant at 0x60cae0 */
                2_i64 => 862, /* unrecovered variant at 0x60cae0 */
                3_i64 => 870, /* unrecovered variant at 0x60cae0 */
                _ => 873, /* unrecovered default arm at 0x60cae0 */
            });
        }
        857 => {
            return Some(858);
        }
        858 => {
            l.v572 = (0_i64 as i8);
            return Some(876);
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v401 = ((l.v396.wrapping_add(1_i64)) as i8);
            return Some(875);
        }
        861 => {
            return Some(862);
        }
        862 => {
            l.v398 = (l.v396.wrapping_add(8_i64));
            return Some(if (l.v398 != 0_i64) { 863 } else { 867 });
        }
        863 => {
            return Some(if (l.v398 == 1_i64) { 864 } else { 865 });
        }
        864 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v399 = ((l.v396.wrapping_add(16_i64)) as f64);
            return Some(866);
        }
        865 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v399 = ((l.v396.wrapping_add(16_i64)) as f64);
            return Some(866);
        }
        866 => {
            return Some(868);
        }
        867 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v403 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v396.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v399 = (((_mm_unpackhi_pd(&[(l.v403 as i64), (l.v403 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v403 as i64).wrapping_add(0_i64)))) as f64);
            return Some(868);
        }
        868 => {
            l.v400 = ((if ((l.v399 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(871);
        }
        869 => {
            return Some(870);
        }
        870 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v400 = ((if ((l.v396.wrapping_add(24_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(871);
        }
        871 => {
            l.v401 = ((if (l.v400 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(875);
        }
        872 => {
            return Some(873);
        }
        873 => {
            l.v401 = (1_i64 as i8);
            return Some(875);
        }
        874 => {
            return Some(875);
        }
        875 => {
            l.v572 = ((l.v401 as i64) as i8);
            return Some(876);
        }
        876 => {
            l.v394 = l.v534;
            return Some(885);
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(879);
        }
        879 => {
            l.v394 = l.v534;
            return Some(if (l.v563 != 0_i64) { 880 } else { 882 });
        }
        _ => None,
    }
}

// split-helper 23/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part22(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.v563 = (l.v563 as i64).wrapping_sub(1_i64) as i64;
            l.v384 = (l.v546.wrapping_add(((8_i64.wrapping_mul(l.v387)).wrapping_add(632_i64))));
            return Some(845);
        }
        881 => {
            return Some(882);
        }
        882 => {
            return Some(884);
        }
        883 => {
            return Some(845);
        }
        884 => {
            l.v572 = (0_i64 as i8);
            return Some(885);
        }
        885 => {
            l.v404 = l.v394;
            return Some(886);
        }
        886 => {
            return Some(if (2_i64 != 0_i64) { 887 } else { 910 });
        }
        887 => {
            l.v405 = (l.v404.wrapping_add(360_i64));
            l.v547 = l.v404;
            l.v564 = (l.v404.wrapping_add(626_i64));
            l.v406 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v564))));
            l.v407 = -1_i64;
            return Some(888);
        }
        888 => {
            return Some(if (2_i64 != 0_i64) { 889 } else { 901 });
        }
        889 => {
            return Some(if (l.v406 == 0_i64) { 890 } else { 892 });
        }
        890 => {
            l.v407 = l.v564;
            return Some(903);
        }
        891 => {
            return Some(892);
        }
        892 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v408 = (l.v405.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v409 = ((l.v405.wrapping_add(16_i64)) as u64);
            l.v410 = (((l.v409 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v409 as i64) >= 4_i64) { 893 } else { 894 });
        }
        893 => {
            l.v409 = (4_i64 as u64);
            return Some(894);
        }
        894 => {
            l.v411 = ((l.v410 as i64).wrapping_neg());
            l.v412 = (memcmp(&[0_i64, (l.v405.wrapping_add(8_i64)), (l.v409 as i64)]) as i32);
            return Some(if ((l.v412 as i64) != 0_i64) { 895 } else { 896 });
        }
        895 => {
            l.v411 = (l.v412 as i64);
            return Some(896);
        }
        896 => {
            l.v413 = (((if (l.v411 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v411 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v407 = (l.v407 as i64).wrapping_add(1_i64) as i64;
            l.v406 = (l.v406 as i64).wrapping_sub(24_i64);
            l.v405 = l.v408;
            return Some(if ((l.v413 as i64) == 1_i64) { 897 } else { 899 });
        }
        897 => {
            return Some(888);
        }
        898 => {
            return Some(899);
        }
        899 => {
            return Some(901);
        }
        900 => {
            return Some(888);
        }
        901 => {
            return Some(if ((l.v413 as i64) != 0_i64) { 902 } else { 908 });
        }
        902 => {
            return Some(903);
        }
        903 => {
            l.v414 = l.v534;
            l.v253 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v253 as i64) != 0_i64)) { 904 } else { 906 });
        }
        904 => {
            l.v404 = (l.v547.wrapping_add(((8_i64.wrapping_mul(l.v407)).wrapping_add(632_i64))));
            return Some(886);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(914);
        }
        907 => {
            return Some(908);
        }
        908 => {
            return Some(910);
        }
        909 => {
            return Some(886);
        }
        910 => {
            l.v415 = (32_i64.wrapping_mul(l.v407));
            l.v414 = l.v534;
            return Some(if ((l.v547.wrapping_add(l.v415)) != 0_i64) { 911 } else { 913 });
        }
        911 => {
            l.v416 = (sub_a32770(&[(l.v415.wrapping_add(l.v547))]) as f32);
            let _ = ((l.v690 as i64), (l.v416 as i64));
            l.v236 = l.v556;
            l.v414 = (l.v556.wrapping_add(33_i64));
            l.v578 = (1_i64 as i32);
            return Some(915);
        }
        912 => {
            return Some(913);
        }
        913 => {
            return Some(914);
        }
        914 => {
            l.v578 = (0_i64 as i32);
            l.v236 = l.v556;
            return Some(915);
        }
        915 => {
            l.v216 = (-1_i64 as i32);
            return Some(if (l.v414 == 0_i64) { 916 } else { 919 });
        }
        916 => {
            l.v580 = (0_i64 as i32);
            l.v573 = (0_i64 as i32);
            l.v617 = (0_i64 as i32);
            return Some(917);
        }
        917 => {
            l.v235 = (0_i64 as u8);
            return Some(833);
        }
        918 => {
            return Some(919);
        }
        919 => {
            l.v565 = (l.v236.wrapping_add(34_i64));
            l.v535 = l.v414;
            l.v417 = l.v414;
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part23(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(if (2_i64 != 0_i64) { 921 } else { 942 });
        }
        921 => {
            l.v418 = (l.v417.wrapping_add(360_i64));
            l.v548 = l.v417;
            l.v576 = (l.v417.wrapping_add(626_i64));
            l.v419 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v576))));
            l.v420 = -1_i64;
            return Some(922);
        }
        922 => {
            return Some(if (l.v419 == 0_i64) { 923 } else { 925 });
        }
        923 => {
            l.v420 = l.v576;
            return Some(937);
        }
        924 => {
            return Some(925);
        }
        925 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v421 = (l.v418.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v422 = ((l.v418.wrapping_add(16_i64)) as u64);
            l.v423 = (((l.v422 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v422 as i64) >= 4_i64) { 926 } else { 927 });
        }
        926 => {
            l.v422 = (4_i64 as u64);
            return Some(927);
        }
        927 => {
            l.v424 = ((l.v423 as i64).wrapping_neg());
            l.v425 = (memcmp(&[0_i64, (l.v418.wrapping_add(8_i64)), (l.v422 as i64)]) as i32);
            return Some(if ((l.v425 as i64) != 0_i64) { 928 } else { 929 });
        }
        928 => {
            l.v424 = (l.v425 as i64);
            return Some(929);
        }
        929 => {
            l.v427 = (((if (l.v424 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v424 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v420 = (l.v420 as i64).wrapping_add(1_i64) as i64;
            l.v419 = (l.v419 as i64).wrapping_sub(24_i64);
            l.v418 = l.v421;
            return Some(if ((l.v427 as i64) == 1_i64) { 922 } else { 930 });
        }
        930 => {
            return Some(if ((l.v427 as i64) == 0_i64) { 931 } else { 936 });
        }
        931 => {
            l.v429 = (32_i64.wrapping_mul(l.v420));
            l.v428 = l.v535;
            return Some(if ((l.v548.wrapping_add(l.v429)) != 0_i64) { 932 } else { 933 });
        }
        932 => {
            l.v426 = (fmin(&[fmax(&[sub_a32770(&[(l.v429.wrapping_add(l.v548))]), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v236 = l.v556;
            l.v428 = (l.v556.wrapping_add(33_i64));
            l.v430 = (1_i64 as i32);
            l.v216 = (-1_i64 as i32);
            return Some(934);
        }
        933 => {
            l.v430 = (0_i64 as i32);
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(934);
        }
        934 => {
            return Some(943);
        }
        935 => {
            return Some(936);
        }
        936 => {
            return Some(937);
        }
        937 => {
            l.v428 = l.v535;
            l.v426 = ((l.v565.wrapping_sub(1_i64)) as i32);
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(if (l.v565 != 0_i64) { 938 } else { 940 });
        }
        938 => {
            l.v565 = (l.v565 as i64).wrapping_sub(1_i64) as i64;
            l.v417 = (l.v548.wrapping_add(((8_i64.wrapping_mul(l.v420)).wrapping_add(632_i64))));
            return Some(920);
        }
        939 => {
            return Some(940);
        }
        940 => {
            return Some(942);
        }
        941 => {
            return Some(920);
        }
        942 => {
            l.v430 = (0_i64 as i32);
            return Some(943);
        }
        943 => {
            l.v573 = (0_i64 as i32);
            l.v617 = ((l.v430 as i64) as i32);
            l.v663 = ((l.v426 as i64) as f32);
            return Some(if (l.v428 == 0_i64) { 944 } else { 946 });
        }
        944 => {
            l.v580 = (0_i64 as i32);
            return Some(917);
        }
        945 => {
            return Some(946);
        }
        946 => {
            l.v627 = (l.v236.wrapping_add(34_i64));
            l.v566 = l.v627;
            l.v536 = l.v428;
            l.v431 = l.v428;
            return Some(947);
        }
        947 => {
            return Some(if (2_i64 != 0_i64) { 948 } else { 986 });
        }
        948 => {
            l.v432 = (l.v431.wrapping_add(360_i64));
            l.v549 = l.v431;
            l.v585 = (l.v431.wrapping_add(626_i64));
            l.v433 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v585))));
            l.v434 = -1_i64;
            return Some(949);
        }
        949 => {
            return Some(if (l.v433 == 0_i64) { 950 } else { 952 });
        }
        950 => {
            l.v434 = l.v585;
            return Some(981);
        }
        951 => {
            return Some(952);
        }
        952 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v435 = (l.v432.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v436 = ((l.v432.wrapping_add(16_i64)) as u64);
            l.v437 = (((l.v436 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v436 as i64) >= 8_i64) { 953 } else { 954 });
        }
        953 => {
            l.v436 = (8_i64 as u64);
            return Some(954);
        }
        954 => {
            l.v438 = ((l.v437 as i64).wrapping_neg());
            l.v439 = (memcmp(&[0_i64, (l.v432.wrapping_add(8_i64)), (l.v436 as i64)]) as i32);
            return Some(if ((l.v439 as i64) != 0_i64) { 955 } else { 956 });
        }
        955 => {
            l.v438 = (l.v439 as i64);
            return Some(956);
        }
        956 => {
            l.v440 = (((if (l.v438 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v438 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v434 = (l.v434 as i64).wrapping_add(1_i64) as i64;
            l.v433 = (l.v433 as i64).wrapping_sub(24_i64);
            l.v432 = l.v435;
            return Some(if ((l.v440 as i64) == 1_i64) { 949 } else { 957 });
        }
        957 => {
            return Some(if ((l.v440 as i64) == 0_i64) { 958 } else { 980 });
        }
        958 => {
            l.v442 = (32_i64.wrapping_mul(l.v434));
            l.v443 = (l.v442.wrapping_add(l.v549));
            return Some(match (l.v549.wrapping_add(l.v442)) {
                0_i64 => 960, /* unrecovered variant at 0x60cae0 */
                1_i64 => 962, /* unrecovered variant at 0x60cae0 */
                2_i64 => 964, /* unrecovered variant at 0x60cae0 */
                3_i64 => 972, /* unrecovered variant at 0x60cae0 */
                _ => 975, /* unrecovered default arm at 0x60cae0 */
            });
        }
        959 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part24(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            l.v584 = (0_i64 as i8);
            return Some(978);
        }
        961 => {
            return Some(962);
        }
        962 => {
            l.v447 = ((l.v443.wrapping_add(1_i64)) as i8);
            return Some(977);
        }
        963 => {
            return Some(964);
        }
        964 => {
            l.v444 = (l.v443.wrapping_add(8_i64));
            return Some(if (l.v444 != 0_i64) { 965 } else { 969 });
        }
        965 => {
            return Some(if (l.v444 == 1_i64) { 966 } else { 967 });
        }
        966 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v445 = ((l.v443.wrapping_add(16_i64)) as f64);
            return Some(968);
        }
        967 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v445 = ((l.v443.wrapping_add(16_i64)) as f64);
            return Some(968);
        }
        968 => {
            return Some(970);
        }
        969 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v448 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v443.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v445 = (((_mm_unpackhi_pd(&[(l.v448 as i64), (l.v448 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v448 as i64).wrapping_add(0_i64)))) as f64);
            return Some(970);
        }
        970 => {
            l.v446 = ((if ((l.v445 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(973);
        }
        971 => {
            return Some(972);
        }
        972 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v446 = ((if ((l.v443.wrapping_add(24_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(973);
        }
        973 => {
            l.v447 = ((if (l.v446 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(977);
        }
        974 => {
            return Some(975);
        }
        975 => {
            l.v447 = (1_i64 as i8);
            return Some(977);
        }
        976 => {
            return Some(977);
        }
        977 => {
            l.v584 = ((l.v447 as i64) as i8);
            return Some(978);
        }
        978 => {
            l.v441 = l.v536;
            return Some(987);
        }
        979 => {
            return Some(980);
        }
        980 => {
            return Some(981);
        }
        981 => {
            l.v441 = l.v536;
            return Some(if (l.v566 != 0_i64) { 982 } else { 984 });
        }
        982 => {
            l.v566 = (l.v566 as i64).wrapping_sub(1_i64) as i64;
            l.v431 = (l.v549.wrapping_add(((8_i64.wrapping_mul(l.v434)).wrapping_add(632_i64))));
            return Some(947);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(986);
        }
        985 => {
            return Some(947);
        }
        986 => {
            l.v584 = (0_i64 as i8);
            return Some(987);
        }
        987 => {
            l.v567 = l.v627;
            l.v449 = l.v441;
            return Some(988);
        }
        988 => {
            return Some(if (2_i64 != 0_i64) { 989 } else { 1034 });
        }
        989 => {
            l.v450 = (l.v449.wrapping_add(360_i64));
            l.v550 = l.v449;
            l.v581 = (l.v449.wrapping_add(626_i64));
            l.v451 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v581))));
            l.v452 = -1_i64;
            return Some(990);
        }
        990 => {
            return Some(if (l.v451 == 0_i64) { 991 } else { 993 });
        }
        991 => {
            l.v452 = l.v581;
            return Some(1029);
        }
        992 => {
            return Some(993);
        }
        993 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v453 = (l.v450.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v454 = ((l.v450.wrapping_add(16_i64)) as u64);
            l.v455 = (((l.v454 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v454 as i64) >= 4_i64) { 994 } else { 995 });
        }
        994 => {
            l.v454 = (4_i64 as u64);
            return Some(995);
        }
        995 => {
            l.v456 = ((l.v455 as i64).wrapping_neg());
            l.v457 = (memcmp(&[0_i64, (l.v450.wrapping_add(8_i64)), (l.v454 as i64)]) as i32);
            return Some(if ((l.v457 as i64) != 0_i64) { 996 } else { 997 });
        }
        996 => {
            l.v456 = (l.v457 as i64);
            return Some(997);
        }
        997 => {
            l.v458 = (((if (l.v456 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v456 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v452 = (l.v452 as i64).wrapping_add(1_i64) as i64;
            l.v451 = (l.v451 as i64).wrapping_sub(24_i64);
            l.v450 = l.v453;
            return Some(if ((l.v458 as i64) == 1_i64) { 990 } else { 998 });
        }
        998 => {
            return Some(if ((l.v458 as i64) == 0_i64) { 999 } else { 1028 });
        }
        999 => {
            l.v459 = (32_i64.wrapping_mul(l.v452));
            l.v460 = (1_i64 as i8);
            l.v461 = (l.v459.wrapping_add(l.v550));
            return Some(match (l.v550.wrapping_add(l.v459)) {
                0_i64 => 1001, /* unrecovered variant at 0x60cae0 */
                1_i64 => 1003, /* unrecovered variant at 0x60cae0 */
                2_i64 => 1008, /* unrecovered variant at 0x60cae0 */
                3_i64 => 1019, /* unrecovered variant at 0x60cae0 */
                _ => 1024, /* unrecovered default arm at 0x60cae0 */
            });
        }
        _ => None,
    }
}

// split-helper 26/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part25(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            return Some(1035);
        }
        1002 => {
            return Some(1003);
        }
        1003 => {
            return Some(if ((l.v461.wrapping_add(1_i64)) == 0_i64) { 1004 } else { 1006 });
        }
        1004 => {
            return Some(1035);
        }
        1005 => {
            return Some(1006);
        }
        1006 => {
            return Some(1026);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            l.v462 = (l.v461.wrapping_add(8_i64));
            return Some(if (l.v462 != 0_i64) { 1009 } else { 1013 });
        }
        1009 => {
            return Some(if (l.v462 == 1_i64) { 1010 } else { 1011 });
        }
        1010 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v463 = ((l.v461.wrapping_add(16_i64)) as f64);
            return Some(1012);
        }
        1011 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v463 = ((l.v461.wrapping_add(16_i64)) as f64);
            return Some(1012);
        }
        1012 => {
            return Some(1014);
        }
        1013 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v464 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v461.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v463 = (((_mm_unpackhi_pd(&[(l.v464 as i64), (l.v464 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v464 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1014);
        }
        1014 => {
            return Some(if ((l.v463 as i64) == ((0.0_f64).to_bits() as i64)) { 1015 } else { 1017 });
        }
        1015 => {
            return Some(1035);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1026);
        }
        1018 => {
            return Some(1019);
        }
        1019 => {
            return Some(if ((l.v461.wrapping_add(24_i64)) == 0_i64) { 1020 } else { 1022 });
        }
        1020 => {
            return Some(1035);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            return Some(1026);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            return Some(1076);
        }
        1025 => {
            return Some(1026);
        }
        1026 => {
            return Some(1076);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return Some(if (l.v567 != 0_i64) { 1030 } else { 1032 });
        }
        1030 => {
            l.v567 = (l.v567 as i64).wrapping_sub(1_i64) as i64;
            l.v449 = (l.v550.wrapping_add(((8_i64.wrapping_mul(l.v452)).wrapping_add(632_i64))));
            return Some(988);
        }
        1031 => {
            return Some(1032);
        }
        1032 => {
            return Some(1034);
        }
        1033 => {
            return Some(988);
        }
        1034 => {
            return Some(1035);
        }
        1035 => {
            l.v568 = l.v627;
            l.v465 = l.v536;
            return Some(1036);
        }
        1036 => {
            return Some(if (2_i64 != 0_i64) { 1037 } else { 1074 });
        }
        1037 => {
            l.v466 = (l.v465.wrapping_add(360_i64));
            l.v551 = l.v465;
            l.v582 = (l.v465.wrapping_add(626_i64));
            l.v467 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v582))));
            l.v468 = -1_i64;
            return Some(1038);
        }
        1038 => {
            return Some(if (l.v467 == 0_i64) { 1039 } else { 1041 });
        }
        1039 => {
            l.v468 = l.v582;
            return Some(1069);
        }
        _ => None,
    }
}

// split-helper 27/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part26(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            return Some(1041);
        }
        1041 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v469 = (l.v466.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v470 = ((l.v466.wrapping_add(16_i64)) as u64);
            l.v471 = (((l.v470 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v470 as i64) >= 8_i64) { 1042 } else { 1043 });
        }
        1042 => {
            l.v470 = (8_i64 as u64);
            return Some(1043);
        }
        1043 => {
            l.v472 = ((l.v471 as i64).wrapping_neg());
            l.v473 = (memcmp(&[0_i64, (l.v466.wrapping_add(8_i64)), (l.v470 as i64)]) as i32);
            return Some(if ((l.v473 as i64) != 0_i64) { 1044 } else { 1045 });
        }
        1044 => {
            l.v472 = (l.v473 as i64);
            return Some(1045);
        }
        1045 => {
            l.v474 = (((if (l.v472 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v472 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v468 = (l.v468 as i64).wrapping_add(1_i64) as i64;
            l.v467 = (l.v467 as i64).wrapping_sub(24_i64);
            l.v466 = l.v469;
            return Some(if ((l.v474 as i64) == 1_i64) { 1038 } else { 1046 });
        }
        1046 => {
            return Some(if ((l.v474 as i64) == 0_i64) { 1047 } else { 1068 });
        }
        1047 => {
            l.v475 = (32_i64.wrapping_mul(l.v468));
            l.v476 = (l.v475.wrapping_add(l.v551));
            return Some(match (l.v551.wrapping_add(l.v475)) {
                0_i64 => 1049, /* unrecovered variant at 0x60cae0 */
                1_i64 => 1051, /* unrecovered variant at 0x60cae0 */
                2_i64 => 1053, /* unrecovered variant at 0x60cae0 */
                3_i64 => 1061, /* unrecovered variant at 0x60cae0 */
                _ => 1064, /* unrecovered default arm at 0x60cae0 */
            });
        }
        1048 => {
            return Some(1049);
        }
        1049 => {
            return Some(1075);
        }
        1050 => {
            return Some(1051);
        }
        1051 => {
            l.v460 = ((l.v476.wrapping_add(1_i64)) as i8);
            return Some(1076);
        }
        1052 => {
            return Some(1053);
        }
        1053 => {
            l.v477 = (l.v476.wrapping_add(8_i64));
            return Some(if (l.v477 != 0_i64) { 1054 } else { 1058 });
        }
        1054 => {
            return Some(if (l.v477 == 1_i64) { 1055 } else { 1056 });
        }
        1055 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v478 = ((l.v476.wrapping_add(16_i64)) as f64);
            return Some(1057);
        }
        1056 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v478 = ((l.v476.wrapping_add(16_i64)) as f64);
            return Some(1057);
        }
        1057 => {
            return Some(1059);
        }
        1058 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v482 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v476.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v478 = (((_mm_unpackhi_pd(&[(l.v482 as i64), (l.v482 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v482 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1059);
        }
        1059 => {
            l.v479 = ((if ((l.v478 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1062);
        }
        1060 => {
            return Some(1061);
        }
        1061 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v479 = ((if ((l.v476.wrapping_add(24_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1062);
        }
        1062 => {
            l.v460 = ((if (l.v479 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(1066);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            l.v460 = (1_i64 as i8);
            return Some(1066);
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            return Some(1076);
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            return Some(if (l.v568 != 0_i64) { 1070 } else { 1072 });
        }
        1070 => {
            l.v568 = (l.v568 as i64).wrapping_sub(1_i64) as i64;
            l.v465 = (l.v551.wrapping_add(((8_i64.wrapping_mul(l.v468)).wrapping_add(632_i64))));
            return Some(1036);
        }
        1071 => {
            return Some(1072);
        }
        1072 => {
            return Some(1074);
        }
        1073 => {
            return Some(1036);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            l.v460 = (0_i64 as i8);
            return Some(1076);
        }
        1076 => {
            l.v569 = ((l.v460 as i64) as i8);
            l.v483 = l.v536;
            return Some(1077);
        }
        1077 => {
            return Some(if (2_i64 != 0_i64) { 1078 } else { 1102 });
        }
        1078 => {
            l.v484 = (l.v483.wrapping_add(360_i64));
            l.v552 = l.v483;
            l.v583 = (l.v483.wrapping_add(626_i64));
            l.v485 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v583))));
            l.v486 = -1_i64;
            return Some(1079);
        }
        1079 => {
            return Some(if (l.v485 == 0_i64) { 1080 } else { 1082 });
        }
        _ => None,
    }
}

// split-helper 28/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part27(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            l.v486 = l.v583;
            return Some(1097);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v487 = (l.v484.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v488 = ((l.v484.wrapping_add(16_i64)) as u64);
            l.v489 = (((l.v488 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v488 as i64) >= 5_i64) { 1083 } else { 1084 });
        }
        1083 => {
            l.v488 = (5_i64 as u64);
            return Some(1084);
        }
        1084 => {
            l.v490 = ((l.v489 as i64).wrapping_neg());
            l.v491 = (memcmp(&[0_i64, (l.v484.wrapping_add(8_i64)), (l.v488 as i64)]) as i32);
            return Some(if ((l.v491 as i64) != 0_i64) { 1085 } else { 1086 });
        }
        1085 => {
            l.v490 = (l.v491 as i64);
            return Some(1086);
        }
        1086 => {
            l.v492 = (((if (l.v490 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v490 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v486 = (l.v486 as i64).wrapping_add(1_i64) as i64;
            l.v485 = (l.v485 as i64).wrapping_sub(24_i64);
            l.v484 = l.v487;
            return Some(if ((l.v492 as i64) == 1_i64) { 1079 } else { 1087 });
        }
        1087 => {
            return Some(if ((l.v492 as i64) == 0_i64) { 1088 } else { 1096 });
        }
        1088 => {
            l.v494 = (32_i64.wrapping_mul(l.v486));
            l.v493 = l.v536;
            return Some(if ((l.v552.wrapping_add(l.v494)) != 0_i64) { 1089 } else { 1093 });
        }
        1089 => {
            l.v495 = (sub_a32770(&[(l.v494.wrapping_add(l.v552))]) as f32);
            let _ = ((l.v689 as i64), (l.v495 as i64));
            l.v236 = l.v556;
            l.v493 = (l.v556.wrapping_add(33_i64));
            l.v580 = (1_i64 as i32);
            return Some(if (l.v493 == 0_i64) { 1090 } else { 1092 });
        }
        1090 => {
            l.v216 = (-1_i64 as i32);
            l.v235 = ((l.v569 as i64) as u8);
            return Some(1172);
        }
        1091 => {
            return Some(1092);
        }
        1092 => {
            return Some(1094);
        }
        1093 => {
            l.v580 = (0_i64 as i32);
            l.v236 = l.v556;
            return Some(1094);
        }
        1094 => {
            return Some(1103);
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            return Some(1097);
        }
        1097 => {
            l.v493 = l.v536;
            l.v253 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v236 = l.v556;
            return Some(if (!((l.v253 as i64) != 0_i64)) { 1098 } else { 1100 });
        }
        1098 => {
            l.v483 = (l.v552.wrapping_add(((8_i64.wrapping_mul(l.v486)).wrapping_add(632_i64))));
            return Some(1077);
        }
        1099 => {
            return Some(1100);
        }
        1100 => {
            return Some(1102);
        }
        1101 => {
            return Some(1077);
        }
        1102 => {
            l.v580 = (0_i64 as i32);
            return Some(1103);
        }
        1103 => {
            l.v577 = (l.v236.wrapping_add(34_i64));
            l.v537 = l.v493;
            l.v496 = l.v493;
            return Some(1104);
        }
        1104 => {
            return Some(if (2_i64 != 0_i64) { 1105 } else { 1128 });
        }
        1105 => {
            l.v497 = (l.v496.wrapping_add(360_i64));
            l.v553 = l.v496;
            l.v628 = (l.v496.wrapping_add(626_i64));
            l.v498 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v628))));
            l.v499 = -1_i64;
            return Some(1106);
        }
        1106 => {
            return Some(if (2_i64 != 0_i64) { 1107 } else { 1119 });
        }
        1107 => {
            return Some(if (l.v498 == 0_i64) { 1108 } else { 1110 });
        }
        1108 => {
            l.v499 = l.v628;
            return Some(1121);
        }
        1109 => {
            return Some(1110);
        }
        1110 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v500 = (l.v497.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v501 = ((l.v497.wrapping_add(16_i64)) as u64);
            l.v502 = (((l.v501 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v501 as i64) >= 5_i64) { 1111 } else { 1112 });
        }
        1111 => {
            l.v501 = (5_i64 as u64);
            return Some(1112);
        }
        1112 => {
            l.v503 = ((l.v502 as i64).wrapping_neg());
            l.v504 = (memcmp(&[0_i64, (l.v497.wrapping_add(8_i64)), (l.v501 as i64)]) as i32);
            return Some(if ((l.v504 as i64) != 0_i64) { 1113 } else { 1114 });
        }
        1113 => {
            l.v503 = (l.v504 as i64);
            return Some(1114);
        }
        1114 => {
            l.v505 = (((if (l.v503 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v503 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v499 = (l.v499 as i64).wrapping_add(1_i64) as i64;
            l.v498 = (l.v498 as i64).wrapping_sub(24_i64);
            l.v497 = l.v500;
            return Some(if ((l.v505 as i64) == 1_i64) { 1115 } else { 1117 });
        }
        1115 => {
            return Some(1106);
        }
        1116 => {
            return Some(1117);
        }
        1117 => {
            return Some(1119);
        }
        1118 => {
            return Some(1106);
        }
        1119 => {
            return Some(if ((l.v505 as i64) != 0_i64) { 1120 } else { 1126 });
        }
        _ => None,
    }
}

// split-helper 29/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part28(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            l.v506 = l.v537;
            l.v236 = l.v556;
            return Some(if (l.v577 != 0_i64) { 1122 } else { 1124 });
        }
        1122 => {
            l.v577 = (l.v577 as i64).wrapping_sub(1_i64) as i64;
            l.v496 = (l.v553.wrapping_add(((8_i64.wrapping_mul(l.v499)).wrapping_add(632_i64))));
            return Some(1104);
        }
        1123 => {
            return Some(1124);
        }
        1124 => {
            l.v573 = (0_i64 as i32);
            return Some(1130);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            return Some(1128);
        }
        1127 => {
            return Some(1104);
        }
        1128 => {
            l.v507 = (32_i64.wrapping_mul(l.v499));
            l.v506 = l.v537;
            return Some(if ((l.v553.wrapping_add(l.v507)) != 0_i64) { 1129 } else { 1132 });
        }
        1129 => {
            l.v508 = (sub_a32770(&[(l.v507.wrapping_add(l.v553))]) as f32);
            let _ = ((l.v688 as i64), (l.v508 as i64));
            l.v236 = l.v556;
            l.v506 = (l.v556.wrapping_add(33_i64));
            l.v573 = (1_i64 as i32);
            return Some(1130);
        }
        1130 => {
            l.v216 = (-1_i64 as i32);
            return Some(1133);
        }
        1131 => {
            return Some(1132);
        }
        1132 => {
            l.v573 = (0_i64 as i32);
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(1133);
        }
        1133 => {
            return Some(if (l.v506 != 0_i64) { 1134 } else { 1169 });
        }
        1134 => {
            l.v554 = (l.v236.wrapping_add(34_i64));
            return Some(1135);
        }
        1135 => {
            l.v509 = l.v506;
            l.v510 = (l.v506.wrapping_add(360_i64));
            l.v538 = l.v509;
            l.v629 = (l.v509.wrapping_add(626_i64));
            l.v511 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v629))));
            l.v512 = -1_i64;
            return Some(1136);
        }
        1136 => {
            return Some(if (l.v511 == 0_i64) { 1137 } else { 1143 });
        }
        1137 => {
            l.v512 = l.v629;
            return Some(1138);
        }
        1138 => {
            l.v216 = (-1_i64 as i32);
            l.v236 = l.v556;
            return Some(if (l.v554 == 0_i64) { 1139 } else { 1141 });
        }
        1139 => {
            return Some(1170);
        }
        1140 => {
            return Some(1141);
        }
        1141 => {
            l.v554 = (l.v554 as i64).wrapping_sub(1_i64) as i64;
            l.v506 = (l.v538.wrapping_add(((8_i64.wrapping_mul(l.v512)).wrapping_add(632_i64))));
            return Some(1135);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v513 = (l.v510.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v514 = ((l.v510.wrapping_add(16_i64)) as u64);
            l.v515 = (((l.v514 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v514 as i64) >= 6_i64) { 1144 } else { 1145 });
        }
        1144 => {
            l.v514 = (6_i64 as u64);
            return Some(1145);
        }
        1145 => {
            l.v516 = ((l.v515 as i64).wrapping_neg());
            l.v517 = (memcmp(&[0_i64, (l.v510.wrapping_add(8_i64)), (l.v514 as i64)]) as i32);
            return Some(if ((l.v517 as i64) != 0_i64) { 1146 } else { 1147 });
        }
        1146 => {
            l.v516 = (l.v517 as i64);
            return Some(1147);
        }
        1147 => {
            l.v518 = (((if (l.v516 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v516 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v512 = (l.v512 as i64).wrapping_add(1_i64) as i64;
            l.v511 = (l.v511 as i64).wrapping_sub(24_i64);
            l.v510 = l.v513;
            return Some(if ((l.v518 as i64) == 1_i64) { 1136 } else { 1148 });
        }
        1148 => {
            return Some(if ((l.v518 as i64) != 0_i64) { 1149 } else { 1151 });
        }
        1149 => {
            return Some(1138);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            l.v519 = (32_i64.wrapping_mul(l.v512));
            l.v216 = (-1_i64 as i32);
            return Some(if ((l.v538.wrapping_add(l.v519)) != 0_i64) { 1152 } else { 1167 });
        }
        1152 => {
            let _ = sub_a06f70(&[0_i64, (l.v519.wrapping_add(l.v538))]);
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 1153 } else { 1163 });
        }
        1153 => {
            l.v216 = ((0_i64.wrapping_add(1_i64)) as i32);
            return Some(if (((l.v216 as i64) & 128_i64) != 0_i64) { 1154 } else { 1161 });
        }
        1154 => {
            l.v520 = (((l.v216 as i64) & 31_i64) as i32);
            l.v521 = ((((0_i64.wrapping_add(1_i64)).wrapping_add(1_i64)) & 63_i64) as i32);
            l.v235 = ((l.v569 as i64) as u8);
            return Some(if ((l.v216 as i64) <= 223_i64) { 1155 } else { 1156 });
        }
        1155 => {
            l.v216 = (((l.v521 as i64) | ((l.v520 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(1160);
        }
        1156 => {
            l.v522 = ((((l.v521 as i64).wrapping_shl((6_i64 as u32))) | (((0_i64.wrapping_add(1_i64)).wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v216 as i64) < 240_i64) { 1157 } else { 1158 });
        }
        1157 => {
            l.v216 = ((((l.v520 as i64).wrapping_shl((12_i64 as u32))) | (l.v522 as i64)) as i32);
            return Some(1159);
        }
        1158 => {
            l.v216 = (((((l.v216 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v522 as i64).wrapping_shl((6_i64 as u32))) | (((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)) & 63_i64))) as i32);
            return Some(1159);
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/30 | addr=0x60cae0 | source=crates/kr-render/src/canvas_text.rs:197 | blocks=1160..1197
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_60cae0_part29(l: &mut Locals60CAE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1162);
        }
        1161 => {
            l.v235 = ((l.v569 as i64) as u8);
            return Some(1162);
        }
        1162 => {
            return Some(1164);
        }
        1163 => {
            l.v216 = (-1_i64 as i32);
            l.v235 = ((l.v569 as i64) as u8);
            return Some(1164);
        }
        1164 => {
            l.v523 = l.v556;
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1165 } else { 1166 });
        }
        1165 => {
            l.v524 = ((l.v216 as i64) as i32);
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v523 = l.v556;
            l.v216 = ((l.v524 as i64) as i32);
            return Some(1166);
        }
        1166 => {
            l.v236 = l.v523;
            return Some(1168);
        }
        1167 => {
            l.v235 = ((l.v569 as i64) as u8);
            l.v236 = l.v556;
            return Some(1168);
        }
        1168 => {
            return Some(1171);
        }
        1169 => {
            return Some(1170);
        }
        1170 => {
            l.v235 = ((l.v569 as i64) as u8);
            return Some(1171);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            l.v295 = _InterlockedDecrement64(&[l.v236]);
            l.v680 = (((1.0_f64).to_bits() as i64) as f32);
            l.v555 = ((l.v216 as i64) as i32);
            l.v557 = ((l.v235 as i64) as u8);
            l.v789 = (0_i64 as i128);
            l.v625 = ((l.v235 as i64) as i32);
            return Some(if (l.v295 == 0_i64) { 1173 } else { 1174 });
        }
        1173 => {
            let _ = sub_a37490(&[l.v236]);
            return Some(1174);
        }
        1174 => {
            l.v234 = ((l.v235 as i64) as u8);
            l.v227 = ((l.v589 as i64) as i8);
            l.v230 = l.v659;
            l.v232 = l.v671;
            return Some(1175);
        }
        1175 => {
            l.v530 = ((l.v234 as i64) as u8);
            l.v539 = l.v230;
            l.v658 = l.v232;
            return Some(1176);
        }
        1176 => {
            l.v590 = ((65538_i64.wrapping_shr(((8_i64.wrapping_mul((l.v664 as i64))) as u32))) as u32);
            l.v672 = ((0_i64.wrapping_shr(((8_i64.wrapping_mul((l.v227 as i64))) as u32))) as u64);
            l.v698 = ((((((l.v698 as i64) >> 8) << 8) | (((if ((l.v698 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64))) as f64);
            l.v678 = ((((((l.v678 as i64) >> 32) << 32) | ((fmin(&[fmax(&[(l.v699 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as u32) as i64))) as f64);
            l.v648 = (fmin(&[fmax(&[(l.v695 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v699 = ((((((l.v699 as i64) >> 32) << 32) | (((if ((l.v718 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u32) as i64))) as f64);
            l.v296 = ((l.v731 as i64) as f64);
            l.v665 = ((if ((l.v731 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v297 = ((l.v730 as i64) as f64);
            l.v695 = ((((((l.v695 as i64) >> 32) << 32) | (((if ((l.v730 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u32) as i64))) as f64);
            l.v298 = 0_i64;
            return Some(if ((l.v819 as i64) >= ((0.0_f64).to_bits() as i64)) { 1177 } else { 1178 });
        }
        1177 => {
            l.v298 = (l.v819 as i64);
            return Some(1178);
        }
        1178 => {
            l.v299 = -1_i64;
            return Some(if ((l.v819 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 1179 } else { 1180 });
        }
        1179 => {
            l.v299 = l.v298;
            return Some(1180);
        }
        1180 => {
            let _ = ((l.v700 as i64), fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v700 as i64)])]));
            let _ = ((l.v701 as i64), fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v701 as i64)])]));
            l.v696 = ((((((l.v696 as i64) >> 32) << 32) | ((fmin(&[fmax(&[(l.v696 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as u32) as i64))) as f64);
            l.v300 = ((l.v728 as i64) as f64);
            l.v301 = ((if ((l.v728 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v302 = ((l.v738 as i64) as f64);
            l.v303 = ((if ((l.v738 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v304 = ((l.v736 as i64) as f64);
            l.v305 = ((if ((l.v736 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v306 = ((l.v733 as i64) as f64);
            l.v307 = ((if ((l.v733 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v308 = ((l.v753 as i64) as f64);
            l.v309 = ((if ((l.v753 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v571 = ((2_i64.wrapping_sub((l.v570 as i64))) as i8);
            l.v702 = (((((l.v702 as i64) >> 8) << 8) | (((l.v702 & (if ((l.v764 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            l.v310 = ((l.v767 as i64) as f64);
            l.v311 = ((if ((l.v767 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v312 = ((l.v769 as i64) as f64);
            l.v313 = ((if ((l.v769 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v314 = ((l.v768 as i64) as f64);
            l.v315 = ((if ((l.v768 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v316 = ((l.v777 as i64) as f64);
            l.v317 = ((if ((l.v777 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v318 = (1_i64 as i8);
            return Some(if ((l.v666 as i64) != 1_i64) { 1181 } else { 1182 });
        }
        1181 => {
            l.v318 = ((2_i64.wrapping_mul((if ((l.v666 as i64) == 2_i64) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(1182);
        }
        1182 => {
            l.v667 = ((l.v318 as i64) as i8);
            l.v319 = ((l.v770 as i64) as f64);
            l.v320 = ((if ((l.v770 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v321 = (fmin(&[fmax(&[(l.v765 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            let _ = ((l.a1 as i64), 0_i64);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = (((l.a1 as i64).wrapping_add(16_i64)), 0_i64);
            // field: Material::uv0 ([f32; 4] @ +32)
            let _ = (((l.a1 as i64).wrapping_add(32_i64)), l.v722);
            let _ = (((l.a1 as i64).wrapping_add(40_i64)), l.v299);
            // field: SceneSlot::generations (Vec<u32> @ +48)
            let _ = (((l.a1 as i64).wrapping_add(48_i64)), l.v674);
            let _ = (((l.a1 as i64).wrapping_add(56_i64)), l.v658);
            // field: Material::specular ([f32; 4] @ +64)
            let _ = (((l.a1 as i64).wrapping_add(64_i64)), l.v539);
            l.v322 = l.v703;
            let _ = (((l.a1 as i64).wrapping_add(72_i64)), l.v703);
            // field: Material::pbr ([f32; 4] @ +80)
            let _ = (((l.a1 as i64).wrapping_add(80_i64)), l.v716);
            let _ = (((l.a1 as i64).wrapping_add(88_i64)), l.v322);
            // field: Material::extra ([f32; 4] @ +96)
            let _ = (((l.a1 as i64).wrapping_add(96_i64)), -1_i64);
            let _ = (((l.a1 as i64).wrapping_add(120_i64)), -1_i64);
            // field: Material::grad1 ([f32; 4] @ +144)
            let _ = (((l.a1 as i64).wrapping_add(144_i64)), -1_i64);
            let _ = (((l.a1 as i64).wrapping_add(168_i64)), l.v694);
            // field: Material::flags ([u32; 4] @ +176)
            let _ = (((l.a1 as i64).wrapping_add(176_i64)), l.v715);
            let _ = (((l.a1 as i64).wrapping_add(184_i64)), l.v714);
            // field: Material::cp (Vec<vec4<f32> @ +192)
            let _ = (((l.a1 as i64).wrapping_add(192_i64)), (l.size as i64));
            let _ = (((l.a1 as i64).wrapping_add(200_i64)), l.v675);
            // field: CFrag::base ([f32; 3] @ +208)
            let _ = (((l.a1 as i64).wrapping_add(208_i64)), (l.size as i64));
            l.v323 = l.v679;
            let _ = (((l.a1 as i64).wrapping_add(216_i64)), l.v679);
            // field: CFrag::vcolor ([f32; 4] @ +224)
            let _ = (((l.a1 as i64).wrapping_add(224_i64)), ((l.v709 as i64).wrapping_add(0_i64)));
            let _ = (((l.a1 as i64).wrapping_add(232_i64)), l.v323);
            // field: CFrag::mpos ([f32; 3] @ +240)
            let _ = (((l.a1 as i64).wrapping_add(240_i64)), (l.na as i64));
            let _ = (((l.a1 as i64).wrapping_add(248_i64)), l.v687);
            // field: Frame::cam_pos ([f32; 4] @ +256)
            let _ = (((l.a1 as i64).wrapping_add(256_i64)), (l.na as i64));
            l.v324 = l.v778;
            let _ = (((l.a1 as i64).wrapping_add(264_i64)), l.v778);
            // field: Frame::fog_color ([f32; 4] @ +272)
            let _ = (((l.a1 as i64).wrapping_add(272_i64)), l.v712);
            let _ = (((l.a1 as i64).wrapping_add(280_i64)), l.v324);
            l.v325 = l.v697;
            // field: Frame::fog ([f32; 4] @ +288)
            let _ = (((l.a1 as i64).wrapping_add(288_i64)), l.v697);
            let _ = (((l.a1 as i64).wrapping_add(296_i64)), l.v713);
            // field: Frame::ambient ([f32; 4] @ +304)
            let _ = (((l.a1 as i64).wrapping_add(304_i64)), l.v325);
            let _ = (((l.a1 as i64).wrapping_add(312_i64)), -1_i64);
            // field: Frame::sun_color ([f32; 4] @ +336)
            let _ = (((l.a1 as i64).wrapping_add(336_i64)), l.v766);
            let _ = (((l.a1 as i64).wrapping_add(340_i64)), (l.v321 as i64));
            let _ = (((l.a1 as i64).wrapping_add(344_i64)), 0_i64);
            // field: Frame::shadow ([f32; 4] @ +352)
            let _ = (((l.a1 as i64).wrapping_add(352_i64)), 1_i64);
            let _ = (((l.a1 as i64).wrapping_add(356_i64)), (l.s1b as i64));
            let _ = (((l.a1 as i64).wrapping_add(360_i64)), (l.v683 as i64));
            let _ = _mm_storel_ps(&[((l.a1 as i64).wrapping_add(364_i64)), (l.v817 as i64)]);
            // field: SceneNode::first_child (i32 @ +372)
            let _ = (((l.a1 as i64).wrapping_add(372_i64)), (l.v706 as i64));
            let _ = (((l.a1 as i64).wrapping_add(376_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(392_i64)), (l.v625 as i64));
            let _ = _mm_storel_ps(&[((l.a1 as i64).wrapping_add(396_i64)), (l.v789 as i64)]);
            let _ = (((l.a1 as i64).wrapping_add(404_i64)), (l.v680 as i64));
            let _ = (((l.a1 as i64).wrapping_add(408_i64)), (l.v588 as i64));
            let _ = (((l.a1 as i64).wrapping_add(412_i64)), l.v632);
            // field: SceneNode::has_children (bool @ +416)
            let _ = (((l.a1 as i64).wrapping_add(416_i64)), (l.v579 as i64));
            let _ = (((l.a1 as i64).wrapping_add(420_i64)), (l.v682 as i64));
            let _ = (((l.a1 as i64).wrapping_add(424_i64)), 0_i64);
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            let _ = (((l.a1 as i64).wrapping_add(432_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(440_i64)), (l.v580 as i64));
            let _ = (((l.a1 as i64).wrapping_add(444_i64)), (((l.v689 as i64) as u32) as i64));
            // field: Frame::viewport ([f32; 4] @ +448)
            let _ = (((l.a1 as i64).wrapping_add(448_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(456_i64)), (l.v643 as i64));
            let _ = (((l.a1 as i64).wrapping_add(460_i64)), (l.srcc as i64));
            // field: Frame::casc (Vec<vec4<f32> @ +464)
            let _ = (((l.a1 as i64).wrapping_add(464_i64)), (l.v591 as i64));
            let _ = (((l.a1 as i64).wrapping_add(468_i64)), (l.v636 as i64));
            let _ = (((l.a1 as i64).wrapping_add(472_i64)), (l.v573 as i64));
            let _ = (((l.a1 as i64).wrapping_add(476_i64)), (((l.v688 as i64) as u32) as i64));
            l.v326 = ((l.v310 as i64) as f32);
            // field: Frame::lights (array<Light @ +480)
            let _ = (((l.a1 as i64).wrapping_add(480_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(488_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(496_i64)), (l.v311 as i64));
            let _ = (((l.a1 as i64).wrapping_add(500_i64)), (l.v326 as i64));
            let _ = (((l.a1 as i64).wrapping_add(504_i64)), 1_i64);
            let _ = (((l.a1 as i64).wrapping_add(508_i64)), (((l.v678 as i64) as u32) as i64));
            l.v327 = (((l.v686 as i64).wrapping_add(0_i64)) as i32);
            let _ = (((l.a1 as i64).wrapping_add(512_i64)), ((l.v686 as i64).wrapping_add(0_i64)));
            let _ = (((l.a1 as i64).wrapping_add(516_i64)), l.v669);
            let _ = (((l.a1 as i64).wrapping_add(520_i64)), (l.v327 as i64));
            let _ = (((l.a1 as i64).wrapping_add(524_i64)), l.v652);
            let _ = (((l.a1 as i64).wrapping_add(528_i64)), (l.v578 as i64));
            let _ = (((l.a1 as i64).wrapping_add(532_i64)), (((l.v690 as i64) as u32) as i64));
            let _ = (((l.a1 as i64).wrapping_add(536_i64)), (l.v617 as i64));
            let _ = (((l.a1 as i64).wrapping_add(540_i64)), (l.v663 as i64));
            let _ = (((l.a1 as i64).wrapping_add(544_i64)), (l.v315 as i64));
            l.v328 = ((l.v314 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(548_i64)), (l.v328 as i64));
            let _ = (((l.a1 as i64).wrapping_add(552_i64)), (l.v313 as i64));
            l.v329 = ((l.v312 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(556_i64)), (l.v329 as i64));
            let _ = (((l.a1 as i64).wrapping_add(560_i64)), l.v723);
            let _ = (((l.a1 as i64).wrapping_add(564_i64)), (l.v648 as i64));
            l.v330 = ((l.v732 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(568_i64)), l.v735);
            let _ = (((l.a1 as i64).wrapping_add(572_i64)), (l.v330 as i64));
            l.v331 = ((l.v734 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(576_i64)), l.v737);
            let _ = (((l.a1 as i64).wrapping_add(580_i64)), (l.v331 as i64));
            l.v332 = ((l.v306 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(584_i64)), (l.v307 as i64));
            let _ = (((l.a1 as i64).wrapping_add(588_i64)), (l.v332 as i64));
            l.v333 = ((l.v304 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(592_i64)), (l.v305 as i64));
            let _ = (((l.a1 as i64).wrapping_add(596_i64)), (l.v333 as i64));
            let _ = (((l.a1 as i64).wrapping_add(600_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(608_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(616_i64)), (l.v320 as i64));
            l.v334 = ((l.v319 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(620_i64)), (l.v334 as i64));
            let _ = (((l.a1 as i64).wrapping_add(624_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(632_i64)), l.v742);
            l.v335 = ((l.v741 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(636_i64)), (l.v335 as i64));
            let _ = (((l.a1 as i64).wrapping_add(640_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(648_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(656_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(664_i64)), l.v740);
            l.v336 = ((l.v739 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(668_i64)), (l.v336 as i64));
            let _ = (((l.a1 as i64).wrapping_add(672_i64)), l.v744);
            l.v337 = ((l.v743 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(676_i64)), (l.v337 as i64));
            let _ = (((l.a1 as i64).wrapping_add(680_i64)), (l.v708 as i64));
            let _ = _mm_storel_ps(&[((l.a1 as i64).wrapping_add(684_i64)), (l.v815 as i64)]);
            let _ = (((l.a1 as i64).wrapping_add(692_i64)), (l.v704 as i64));
            let _ = (((l.a1 as i64).wrapping_add(696_i64)), l.v725);
            l.v338 = ((l.v724 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(700_i64)), (l.v338 as i64));
            let _ = (((l.a1 as i64).wrapping_add(704_i64)), l.v746);
            l.v339 = ((l.v745 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(708_i64)), (l.v339 as i64));
            let _ = (((l.a1 as i64).wrapping_add(712_i64)), (l.v301 as i64));
            l.v340 = ((l.v300 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(716_i64)), (l.v340 as i64));
            let _ = (((l.a1 as i64).wrapping_add(720_i64)), l.v727);
            l.v341 = ((l.v726 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(724_i64)), (l.v341 as i64));
            let _ = (((l.a1 as i64).wrapping_add(728_i64)), (l.v303 as i64));
            l.v342 = ((l.v302 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(732_i64)), (l.v342 as i64));
            let _ = (((l.a1 as i64).wrapping_add(736_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(744_i64)), l.v729);
            let _ = (((l.a1 as i64).wrapping_add(748_i64)), (((l.v696 as i64) as u32) as i64));
            let _ = (((l.a1 as i64).wrapping_add(752_i64)), (l.v681 as i64));
            let _ = _mm_storel_ps(&[((l.a1 as i64).wrapping_add(756_i64)), (l.v818 as i64)]);
            let _ = (((l.a1 as i64).wrapping_add(764_i64)), (l.v707 as i64));
            let _ = (((l.a1 as i64).wrapping_add(768_i64)), l.v776);
            l.v343 = ((l.v775 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(772_i64)), (l.v343 as i64));
            let _ = (((l.a1 as i64).wrapping_add(776_i64)), (l.v317 as i64));
            l.v344 = ((l.v316 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(780_i64)), (l.v344 as i64));
            let _ = (((l.a1 as i64).wrapping_add(784_i64)), l.v771);
            let _ = (((l.a1 as i64).wrapping_add(788_i64)), (((l.v701 as i64) as u32) as i64));
            let _ = (((l.a1 as i64).wrapping_add(792_i64)), l.v772);
            let _ = (((l.a1 as i64).wrapping_add(796_i64)), (((l.v700 as i64) as u32) as i64));
            let _ = (((l.a1 as i64).wrapping_add(800_i64)), (l.v309 as i64));
            l.v345 = ((l.v308 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(804_i64)), (l.v345 as i64));
            let _ = (((l.a1 as i64).wrapping_add(808_i64)), l.v757);
            l.v346 = ((l.v756 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(812_i64)), (l.v346 as i64));
            let _ = (((l.a1 as i64).wrapping_add(816_i64)), l.v774);
            l.v347 = ((l.v773 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(820_i64)), (l.v347 as i64));
            let _ = (((l.a1 as i64).wrapping_add(824_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(832_i64)), l.v751);
            let _ = (((l.a1 as i64).wrapping_add(836_i64)), fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v752 as i64)])]));
            let _ = (((l.a1 as i64).wrapping_add(840_i64)), l.v747);
            l.v348 = ((l.v749 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(844_i64)), (l.v348 as i64));
            let _ = (((l.a1 as i64).wrapping_add(848_i64)), l.v748);
            l.v349 = ((l.v750 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(852_i64)), (l.v349 as i64));
            let _ = (((l.a1 as i64).wrapping_add(856_i64)), l.v755);
            l.v350 = ((l.v754 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(860_i64)), (l.v350 as i64));
            let _ = (((l.a1 as i64).wrapping_add(864_i64)), l.v759);
            l.v351 = ((l.v758 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(868_i64)), (l.v351 as i64));
            let _ = (((l.a1 as i64).wrapping_add(872_i64)), l.v761);
            l.v352 = ((l.v760 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(876_i64)), (l.v352 as i64));
            let _ = (((l.a1 as i64).wrapping_add(880_i64)), l.v717);
            let _ = _mm_storel_ps(&[((l.a1 as i64).wrapping_add(884_i64)), (l.v816 as i64)]);
            let _ = (((l.a1 as i64).wrapping_add(892_i64)), (l.v705 as i64));
            let _ = (((l.a1 as i64).wrapping_add(896_i64)), (((l.v695 as i64) as u32) as i64));
            l.v353 = ((l.v297 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(900_i64)), (l.v353 as i64));
            let _ = (((l.a1 as i64).wrapping_add(904_i64)), (l.v665 as i64));
            l.v354 = ((l.v296 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(908_i64)), (l.v354 as i64));
            let _ = (((l.a1 as i64).wrapping_add(912_i64)), (((l.v699 as i64) as u32) as i64));
            l.v355 = ((l.v718 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(916_i64)), (l.v355 as i64));
            let _ = (((l.a1 as i64).wrapping_add(920_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(928_i64)), (l.v685 as i64));
            let _ = qmemcpy(&[((l.a1 as i64).wrapping_add(929_i64)), l.v814, 31_i64]);
            let _ = (((l.a1 as i64).wrapping_add(960_i64)), -1_i64);
            let _ = (((l.a1 as i64).wrapping_add(992_i64)), -1_i64);
            let _ = (((l.a1 as i64).wrapping_add(1024_i64)), -1_i64);
            let _ = (((l.a1 as i64).wrapping_add(1056_i64)), -1_i64);
            let _ = (((l.a1 as i64).wrapping_add(1088_i64)), l.v614);
            let _ = (((l.a1 as i64).wrapping_add(1096_i64)), l.v763);
            let _ = (((l.a1 as i64).wrapping_add(1104_i64)), (l.v555 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1108_i64)), (l.v820 as i64));
            l.v356 = ((l.v762 as i64) as f32);
            let _ = (((l.a1 as i64).wrapping_add(1116_i64)), (l.v356 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1120_i64)), (l.v611 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1121_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1123_i64)), (l.v624 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1124_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1126_i64)), (l.v557 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1127_i64)), (l.v530 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1128_i64)), (l.v595 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1129_i64)), (l.v593 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1130_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1132_i64)), (l.v586 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1133_i64)), (l.v650 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1134_i64)), (l.v572 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1135_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1137_i64)), (((l.v698 as i64) as u8) as i64));
            let _ = (((l.a1 as i64).wrapping_add(1138_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1140_i64)), (l.v612 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1141_i64)), (l.v584 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1142_i64)), (l.v603 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1143_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1145_i64)), (l.v601 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1146_i64)), (l.v607 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1147_i64)), (l.v606 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1148_i64)), (l.v605 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1149_i64)), (l.v604 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1150_i64)), (l.v594 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1151_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1155_i64)), (l.v592 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1156_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1158_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1159_i64)), (l.v602 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1160_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1162_i64)), l.v702);
            let _ = (((l.a1 as i64).wrapping_add(1163_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1164_i64)), (l.v598 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1165_i64)), (l.v599 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1166_i64)), (l.v597 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1167_i64)), (l.v596 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1172_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1168_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(1173_i64)), (l.v571 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1174_i64)), 2_i64);
            let _ = (((l.a1 as i64).wrapping_add(1175_i64)), (l.v609 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1176_i64)), 514_i64);
            let _ = (((l.a1 as i64).wrapping_add(1178_i64)), (l.v608 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1179_i64)), (l.v610 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1180_i64)), (l.v590 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1181_i64)), 2_i64);
            let _ = (((l.a1 as i64).wrapping_add(1182_i64)), (l.v667 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1183_i64)), (l.v684 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1184_i64)), (l.v672 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1185_i64)), -1_i64);
            let _ = (((l.a1 as i64).wrapping_add(1186_i64)), (l.v668 as i64));
            let _ = (((l.a1 as i64).wrapping_add(1187_i64)), (((l.v600 as i64).wrapping_sub(1_i64)) | 3_i64));
            l._ret = (l.v668 as i64);
            return None;
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), (l.a2.wrapping_add(119_i64)), (l.a2.wrapping_add(120_i64))]);
            return Some(124);
        }
        1185 => {
            return Some(1186);
        }
        1186 => {
            return Some(if ((l.a2.wrapping_add(120_i64)) != 0_i64) { 1187 } else { 1191 });
        }
        1187 => {
            l.v45 = (l.a2.wrapping_add(118_i64));
            return Some(if (l.v45 == 0_i64) { 1188 } else { 1190 });
        }
        1188 => {
            return Some(342);
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            let _ = sub_613350(&[l.v821, l.v45, (l.a2.wrapping_add(119_i64))]);
            return Some(1192);
        }
        1191 => {
            l.v821 = 0_i64;
            let _ = ((l.v822.wrapping_add(1_i64)), 0_i64);
            return Some(1192);
        }
        1192 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v821);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v822);
            return Some(124);
        }
        1193 => {
            return Some(1194);
        }
        1194 => {
            return Some(124);
        }
        1195 => {
            return Some(1196);
        }
        1196 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x60cae0 | size=22777B | source=crates/kr-render/src/canvas_text.rs:197
// attributed_module=kr_render::canvas_text | attr_crate=kr-render | attr_source=crates/kr-render/src/canvas_text.rs:295 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_60cae0(mut a1: u64, mut a2: i64, mut a3: i64, mut a4: i128, mut a5: i128) -> i64 {
    let mut l = Locals60CAE0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        dest: 0_i64,
        i: 0_u64,
        j: 0_i64,
        k: 0_u64,
        n: 0_u64,
        na: 0_u64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0.0_f32,
        s1c: 0_i64,
        size: 0_u64,
        sizea: 0_i64,
        sizeb: 0_i128,
        sizec: 0_i128,
        sized: 0.0_f32,
        src: 0_i64,
        srca: 0_i64,
        srcb: 0_i64,
        srcc: 0_i32,
        srcd: 0_i64,
        v10: 0_i64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_u64,
        v106: 0_i128,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_i128,
        v11: 0_u64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i32,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_u64,
        v125: 0_u8,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i32,
        v134: 0_u64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_u64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_u64,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i32,
        v165: 0_i64,
        v166: 0_i32,
        v167: 0.0_f32,
        v168: 0.0_f32,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i32,
        v171: 0_i32,
        v172: 0_i32,
        v173: 0_i64,
        v174: 0_u64,
        v175: 0.0_f32,
        v176: 0_i128,
        v177: 0_i64,
        v178: 0_u64,
        v179: 0_i64,
        v18: 0_i128,
        v180: 0.0_f32,
        v181: 0.0_f32,
        v182: 0_i64,
        v183: 0.0_f32,
        v184: 0_i64,
        v185: 0_u64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0.0_f32,
        v19: 0_i128,
        v190: 0.0_f32,
        v191: 0.0_f32,
        v192: 0.0_f32,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i128,
        v197: 0_i64,
        v199: 0_i64,
        v20: 0_i32,
        v200: 0_i128,
        v201: false,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0.0_f32,
        v205: 0.0_f32,
        v206: 0.0_f32,
        v207: 0.0_f32,
        v208: 0.0_f32,
        v209: 0.0_f32,
        v21: 0_i128,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_u64,
        v213: false,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i32,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i128,
        v220: 0_i64,
        v221: 0_u64,
        v222: 0_u64,
        v223: 0_i64,
        v224: 0_i32,
        v225: 0_i8,
        v226: 0_i64,
        v227: 0_i8,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i32,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_u8,
        v235: 0_u8,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0.0_f64,
        v239: false,
        v24: 0_i32,
        v240: 0_i8,
        v241: 0_i128,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_u64,
        v248: 0_u64,
        v249: 0_i64,
        v25: 0.0_f64,
        v250: 0_i32,
        v251: 0_i8,
        v252: 0_i64,
        v253: false,
        v254: 0_i64,
        v255: 0_i8,
        v256: 0_i64,
        v257: 0.0_f64,
        v258: 0_i64,
        v259: 0.0_f64,
        v26: 0_u32,
        v260: 0.0_f64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_u64,
        v267: 0_u64,
        v268: 0_i64,
        v269: 0_i32,
        v27: 0_i32,
        v270: 0_i8,
        v271: 0_i64,
        v272: 0_i8,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i128,
        v278: 0_i128,
        v279: 0_i64,
        v28: 0.0_f64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_u64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i32,
        v288: 0_i8,
        v289: 0_i64,
        v29: 0_i128,
        v290: 0_i64,
        v291: 0_i8,
        v292: 0_i64,
        v293: 0.0_f64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0.0_f64,
        v297: 0.0_f64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0.0_f64,
        v301: false,
        v302: 0.0_f64,
        v303: false,
        v304: 0.0_f64,
        v305: false,
        v306: 0.0_f64,
        v307: false,
        v308: 0.0_f64,
        v309: false,
        v31: 0_i64,
        v310: 0.0_f64,
        v311: false,
        v312: 0.0_f64,
        v313: false,
        v314: 0.0_f64,
        v315: false,
        v316: 0.0_f64,
        v317: false,
        v318: 0_i8,
        v319: 0.0_f64,
        v32: 0_i64,
        v320: false,
        v321: 0_i32,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0.0_f32,
        v327: 0_i32,
        v328: 0.0_f32,
        v329: 0.0_f32,
        v33: 0_i64,
        v330: 0.0_f32,
        v331: 0.0_f32,
        v332: 0.0_f32,
        v333: 0.0_f32,
        v334: 0.0_f32,
        v335: 0.0_f32,
        v336: 0.0_f32,
        v337: 0.0_f32,
        v338: 0.0_f32,
        v339: 0.0_f32,
        v34: 0_i64,
        v340: 0.0_f32,
        v341: 0.0_f32,
        v342: 0.0_f32,
        v343: 0.0_f32,
        v344: 0.0_f32,
        v345: 0.0_f32,
        v346: 0.0_f32,
        v347: 0.0_f32,
        v348: 0.0_f32,
        v349: 0.0_f32,
        v350: 0.0_f32,
        v351: 0.0_f32,
        v352: 0.0_f32,
        v353: 0.0_f32,
        v354: 0.0_f32,
        v355: 0.0_f32,
        v356: 0.0_f32,
        v358: 0.0_f32,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_u64,
        v365: 0_u64,
        v366: 0_i64,
        v367: 0_i32,
        v368: 0_i8,
        v369: 0_i64,
        v37: 0_i32,
        v370: 0_i64,
        v371: 0.0_f32,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_u64,
        v378: 0_u64,
        v379: 0_i64,
        v38: 0_i128,
        v380: 0_i32,
        v381: 0_i8,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_u64,
        v39: 0_i128,
        v390: 0_u64,
        v391: 0_i64,
        v392: 0_i32,
        v393: 0_i8,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0.0_f64,
        v40: 0_u8,
        v400: false,
        v401: 0_i8,
        v402: 0_i128,
        v403: 0_i128,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_u64,
        v41: 0_i64,
        v410: 0_u64,
        v411: 0_i64,
        v412: 0_i32,
        v413: 0_i8,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0.0_f32,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_u64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_u64,
        v423: 0_u64,
        v424: 0_i64,
        v425: 0_i32,
        v426: 0_i32,
        v427: 0_i8,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i32,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_u64,
        v437: 0_u64,
        v438: 0_i64,
        v439: 0_i32,
        v44: 0_i64,
        v440: 0_i8,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0.0_f64,
        v446: false,
        v447: 0_i8,
        v448: 0_i128,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_u64,
        v455: 0_u64,
        v456: 0_i64,
        v457: 0_i32,
        v458: 0_i8,
        v459: 0_i64,
        v46: 0_i8,
        v460: 0_i8,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0.0_f64,
        v464: 0_i128,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_u64,
        v471: 0_u64,
        v472: 0_i64,
        v473: 0_i32,
        v474: 0_i8,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0.0_f64,
        v479: false,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_u64,
        v482: 0_i128,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_u64,
        v489: 0_u64,
        v49: 0_i32,
        v490: 0_i64,
        v491: 0_i32,
        v492: 0_i8,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0.0_f32,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_u64,
        v50: 0_i128,
        v500: 0_i64,
        v501: 0_u64,
        v502: 0_u64,
        v503: 0_i64,
        v504: 0_i32,
        v505: 0_i8,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0.0_f32,
        v509: 0_i64,
        v51: 0_i32,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_u64,
        v515: 0_u64,
        v516: 0_i64,
        v517: 0_i32,
        v518: 0_i8,
        v519: 0_i64,
        v52: 0_i8,
        v520: 0_i32,
        v521: 0_i32,
        v522: 0_i32,
        v523: 0_i64,
        v524: 0_i32,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0.0_f64,
        v529: 0_i64,
        v53: 0.0_f64,
        v530: 0_u8,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0.0_f64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i32,
        v556: 0_i64,
        v557: 0_u8,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i8,
        v57: 0_i128,
        v570: 0_i8,
        v571: 0_i8,
        v572: 0_i8,
        v573: 0_i32,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i32,
        v579: 0_i32,
        v58: 0_i64,
        v580: 0_i32,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i8,
        v585: 0_i64,
        v586: 0_i32,
        v587: 0_i64,
        v588: 0_i32,
        v589: 0_i8,
        v59: 0.0_f64,
        v590: 0_u32,
        v591: 0_i32,
        v592: 0_i8,
        v593: 0_i8,
        v594: 0_i8,
        v595: 0_i8,
        v596: 0_i8,
        v597: 0_i8,
        v598: 0_i8,
        v599: 0_i8,
        v60: 0_i64,
        v600: 0_i8,
        v601: 0_i8,
        v602: 0_i8,
        v603: 0_i8,
        v604: 0_i8,
        v605: 0_i8,
        v606: 0_i8,
        v607: 0_i8,
        v608: 0_i8,
        v609: 0_i8,
        v61: 0.0_f64,
        v610: 0_i8,
        v611: 0_i8,
        v612: 0_i8,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0.0_f64,
        v617: 0_i32,
        v62: 0.0_f64,
        v623: 0_u8,
        v624: 0_i8,
        v625: 0_i32,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0.0_f64,
        v630: 0_i32,
        v631: 0.0_f32,
        v632: 0_i64,
        v633: 0_u64,
        v634: 0_i64,
        v635: 0.0_f32,
        v636: 0_u64,
        v64: 0.0_f64,
        v641: 0_i128,
        v642: 0.0_f32,
        v643: 0_i32,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_u64,
        v647: 0_u64,
        v648: 0_i32,
        v649: 0_u64,
        v65: 0.0_f64,
        v650: 0_i8,
        v651: 0_i64,
        v652: 0_i64,
        v658: 0_i64,
        v659: 0_i64,
        v66: 0_i64,
        v662: 0.0_f32,
        v663: 0.0_f32,
        v664: 0_i8,
        v665: false,
        v666: 0_i8,
        v667: 0_i8,
        v668: 0_u32,
        v669: 0_i64,
        v67: 0.0_f64,
        v670: 0.0_f64,
        v671: 0_i64,
        v672: 0_u64,
        v673: 0.0_f64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0.0_f64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0.0_f32,
        v681: 0_i32,
        v682: 0_i32,
        v683: 0_i32,
        v684: 0_i32,
        v685: 0_i32,
        v686: 0_i128,
        v687: 0_i64,
        v688: 0.0_f64,
        v689: 0.0_f64,
        v69: 0_i64,
        v690: 0.0_f64,
        v691: 0_i64,
        v692: 0_i64,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0.0_f64,
        v696: 0.0_f64,
        v697: 0_i64,
        v698: 0.0_f64,
        v699: 0.0_f64,
        v70: 0.0_f64,
        v700: 0.0_f64,
        v701: 0.0_f64,
        v702: 0_i64,
        v703: 0_i64,
        v704: 0.0_f32,
        v705: 0.0_f32,
        v706: 0.0_f32,
        v707: 0.0_f32,
        v708: 0_i32,
        v709: 0_i128,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_i64,
        v714: 0_i64,
        v715: 0_i64,
        v716: 0_i64,
        v717: 0_i64,
        v718: 0.0_f64,
        v719: 0_i64,
        v72: 0_i64,
        v720: 0_i64,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0.0_f64,
        v725: 0_i64,
        v726: 0.0_f64,
        v727: 0_i64,
        v728: 0.0_f64,
        v729: 0_i64,
        v73: 0_i64,
        v730: 0.0_f64,
        v731: 0.0_f64,
        v732: 0.0_f64,
        v733: 0.0_f64,
        v734: 0.0_f64,
        v735: 0_i64,
        v736: 0.0_f64,
        v737: 0_i64,
        v738: 0.0_f64,
        v739: 0.0_f64,
        v74: 0_i64,
        v740: 0_i64,
        v741: 0.0_f64,
        v742: 0_i64,
        v743: 0.0_f64,
        v744: 0_i64,
        v745: 0.0_f64,
        v746: 0_i64,
        v747: 0_i64,
        v748: 0_i64,
        v749: 0.0_f64,
        v75: 0_i64,
        v750: 0.0_f64,
        v751: 0_i64,
        v752: 0.0_f64,
        v753: 0.0_f64,
        v754: 0.0_f64,
        v755: 0_i64,
        v756: 0.0_f64,
        v757: 0_i64,
        v758: 0.0_f64,
        v759: 0_i64,
        v76: 0_i64,
        v760: 0.0_f64,
        v761: 0_i64,
        v762: 0.0_f64,
        v763: 0_i64,
        v764: 0.0_f64,
        v765: 0.0_f64,
        v766: 0_i64,
        v767: 0.0_f64,
        v768: 0.0_f64,
        v769: 0.0_f64,
        v77: 0_i64,
        v770: 0.0_f64,
        v771: 0_i64,
        v772: 0_i64,
        v773: 0.0_f64,
        v774: 0_i64,
        v775: 0.0_f64,
        v776: 0_i64,
        v777: 0.0_f64,
        v778: 0_i64,
        v779: 0_i128,
        v78: 0_i32,
        v780: 0_i128,
        v781: 0_i128,
        v782: 0_i64,
        v783: 0_i128,
        v784: 0_i64,
        v785: 0_i64,
        v786: 0_i64,
        v787: 0_i64,
        v788: 0_i64,
        v789: 0_i128,
        v79: 0_i64,
        v790: 0_i64,
        v791: 0_u64,
        v793: 0_i64,
        v794: 0_i64,
        v795: 0_i64,
        v796: 0_u64,
        v797: 0_u64,
        v798: 0_i64,
        v799: 0_u64,
        v8: 0_i64,
        v80: 0_i64,
        v800: 0.0_f64,
        v801: 0_u64,
        v802: 0.0_f32,
        v803: 0_i32,
        v804: 0_i8,
        v805: 0_i8,
        v806: 0_i64,
        v807: 0_i8,
        v809: 0_i128,
        v81: 0_u32,
        v810: 0_i64,
        v811: 0_i64,
        v812: 0_i64,
        v813: 0_i128,
        v814: 0_i64,
        v815: 0_i128,
        v816: 0_i128,
        v817: 0_i128,
        v818: 0_i128,
        v819: 0_i128,
        v82: 0.0_f32,
        v820: 0_i128,
        v821: 0_i64,
        v822: 0_i64,
        v824: 0_i64,
        v825: 0_i128,
        v827: 0_i64,
        v828: 0_i64,
        v829: 0_i32,
        v83: 0_i8,
        v830: 0_i32,
        v831: 0_i8,
        v832: 0_i8,
        v833: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_u8,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0.0_f64,
        v95: 0_i128,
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
            0 => sub_60cae0_part0(&mut l, _pc),
            1 => sub_60cae0_part1(&mut l, _pc),
            2 => sub_60cae0_part2(&mut l, _pc),
            3 => sub_60cae0_part3(&mut l, _pc),
            4 => sub_60cae0_part4(&mut l, _pc),
            5 => sub_60cae0_part5(&mut l, _pc),
            6 => sub_60cae0_part6(&mut l, _pc),
            7 => sub_60cae0_part7(&mut l, _pc),
            8 => sub_60cae0_part8(&mut l, _pc),
            9 => sub_60cae0_part9(&mut l, _pc),
            10 => sub_60cae0_part10(&mut l, _pc),
            11 => sub_60cae0_part11(&mut l, _pc),
            12 => sub_60cae0_part12(&mut l, _pc),
            13 => sub_60cae0_part13(&mut l, _pc),
            14 => sub_60cae0_part14(&mut l, _pc),
            15 => sub_60cae0_part15(&mut l, _pc),
            16 => sub_60cae0_part16(&mut l, _pc),
            17 => sub_60cae0_part17(&mut l, _pc),
            18 => sub_60cae0_part18(&mut l, _pc),
            19 => sub_60cae0_part19(&mut l, _pc),
            20 => sub_60cae0_part20(&mut l, _pc),
            21 => sub_60cae0_part21(&mut l, _pc),
            22 => sub_60cae0_part22(&mut l, _pc),
            23 => sub_60cae0_part23(&mut l, _pc),
            24 => sub_60cae0_part24(&mut l, _pc),
            25 => sub_60cae0_part25(&mut l, _pc),
            26 => sub_60cae0_part26(&mut l, _pc),
            27 => sub_60cae0_part27(&mut l, _pc),
            28 => sub_60cae0_part28(&mut l, _pc),
            29 => sub_60cae0_part29(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0xbd1400 | size=6294B | source=crates/kr-render/src/canvas_text.rs:197 | panic_locs=4
// attributed_module=kr_render::canvas_text | attr_crate=kr-render | attr_source=crates/kr-render/src/canvas_text.rs:168 | confidence=high
pub fn sub_bd1400() {
    todo!()
}

// split-locals | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=358 | chunks=9
#[allow(dead_code)]
struct LocalsCD1970 {
    a1: i64,
    a2: u64,
    a3: u64,
    mem: i64,
    nmemb: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i128,
    v103: i64,
    v104: i64,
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
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i128,
    v123: i128,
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
    v133: i128,
    v134: i64,
    v135: i128,
    v136: i64,
    v137: i128,
    v138: i64,
    v139: i32,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i128,
    v143: i64,
    v144: i64,
    v145: i128,
    v146: i64,
    v147: u64,
    v148: i128,
    v149: i64,
    v15: i64,
    v150: i128,
    v151: i128,
    v152: i64,
    v153: i128,
    v154: i64,
    v155: i128,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i128,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i128,
    v165: i64,
    v166: i128,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i128,
    v174: i128,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i128,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i128,
    v19: i64,
    v190: i128,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i128,
    v2: i64,
    v20: i64,
    v200: i128,
    v201: i64,
    v202: i128,
    v203: i64,
    v204: i128,
    v205: i64,
    v206: i32,
    v207: i128,
    v208: i64,
    v209: i128,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i128,
    v213: i64,
    v214: u64,
    v215: i128,
    v216: i64,
    v217: i128,
    v218: i128,
    v219: i64,
    v22: i64,
    v220: i128,
    v221: i64,
    v222: i128,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i128,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i128,
    v230: i64,
    v231: i128,
    v232: i64,
    v233: i128,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i128,
    v240: i128,
    v241: i128,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i128,
    v246: i128,
    v247: i128,
    v248: i128,
    v249: i64,
    v25: i128,
    v250: i128,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i128,
    v255: i128,
    v256: i128,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i64,
    v260: i128,
    v261: i128,
    v262: i64,
    v263: i64,
    v264: i128,
    v265: i128,
    v266: i128,
    v267: i128,
    v268: i128,
    v269: i128,
    v27: i64,
    v270: i128,
    v271: i64,
    v272: u64,
    v273: i64,
    v274: i128,
    v275: i128,
    v276: i64,
    v277: i64,
    v278: i128,
    v279: i64,
    v28: i128,
    v280: i128,
    v281: i64,
    v282: i128,
    v283: i64,
    v284: i64,
    v285: i128,
    v286: i64,
    v287: i128,
    v288: i64,
    v289: i128,
    v29: i128,
    v290: i64,
    v3: i64,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i128,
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
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i128,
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
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i128,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i128,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part0(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.nmemb = 0_i64;
            l.mem = 0_i64;
            return Some(if (l.mem == 0_i64) { 1 } else { 3 });
        }
        1 => {
            panic!("allocation failed");
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.a2 as i64) < 4294967296_i64) { 4 } else { 5 });
        }
        4 => {
            l.v1 = 0_i64;
            return Some(6);
        }
        5 => {
            l.v1 = 0_i64;
            return Some(6);
        }
        6 => {
            l.v2 = l.mem;
            l.v3 = 0_i64;
            l.v4 = ({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v3.wrapping_rem(_d) } });
            l.v5 = 0_i64;
            l.v6 = (l.a1.wrapping_add(28_i64));
            l.v7 = (0_i64 as i128);
            l.v8 = (0_i64 as i128);
            l.v9 = 0_i64;
            l.v10 = l.a1;
            l.v11 = (l.a2 as i64);
            l.v12 = l.v2;
            l.v13 = 0_i64;
            l.v14 = l.v6;
            l.v15 = 0_i64;
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 25 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v16 = l.v15;
            l.v19 = l.v14;
            l.v20 = l.v19;
            l.v21 = l.v4;
            l.v17 = l.v16;
            l.v18 = l.v3;
            return Some(if (l.v13 == l.v1) { 10 } else { 12 });
        }
        10 => {
            return Some(25);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v22 = l.v11;
            l.v23 = (0_i64 as i128);
            l.v25 = ((l.v23 as i64) as i128);
            l.v26 = 0_i64;
            return Some(if ((l.a3 as i64) < 8_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(42);
        }
        14 => {
            return Some(24);
        }
        15 => {
            l.v27 = 0_i64;
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i128);
            l.v30 = (0_i64 as i128);
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v33 = (0_i64 as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = (l.v26.wrapping_add(8_i64));
            l.v25 = ((l.v34 as i64) as i128);
            l.v26 = l.v35;
            return Some(16);
        }
        16 => {
            return Some(if (l.v5 != l.v35) { 17 } else { 18 });
        }
        17 => {
            l.v27 = 0_i64;
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i128);
            l.v30 = (0_i64 as i128);
            l.v31 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v33 = (0_i64 as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = (l.v26.wrapping_add(8_i64));
            l.v25 = ((l.v34 as i64) as i128);
            l.v26 = l.v35;
            return Some(16);
        }
        18 => {
            l.v24 = ((l.v34 as i64) as i128);
            return Some(if (l.v4 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(47);
        }
        20 => {
            return Some(23);
        }
        21 => {
            return Some(42);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(7);
        }
        25 => {
            return Some(70);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if (l.v22 == (l.v272 as i64)) { 28 } else { 30 });
        }
        28 => {
            return Some(79);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v273 = 0_i64;
            l.v275 = ((l.v274 as i64) as i128);
            return Some(37);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v273 = l.v284;
            l.v275 = (0_i64 as i128);
            l.v71 = l.v22;
            l.v72 = l.v22;
            l.v73 = l.v19;
            l.v74 = l.v4;
            l.v75 = l.v16;
            l.v76 = l.v3;
            return Some(if (l.v22 == (l.v272 as i64)) { 33 } else { 35 });
        }
        33 => {
            return Some(79);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(37);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v276 = 0_i64;
            // *(int32_t *)(v273 + v12) = (int32_t)v276;
            l.v277 = ((l.v272 as i64).wrapping_add(1_i64));
            l.v278 = ((l.v275 as i64) as i128);
            l.v279 = l.v277;
            return Some(if (l.v277 == (l.a3 as i64)) { 38 } else { 40 });
        }
        38 => {
            return Some(65);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part1(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(50);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v286 = 0_i64;
            l.v287 = (0_i64 as i128);
            l.v288 = (l.v286.wrapping_add(1_i64));
            l.v289 = ((l.v287 as i64) as i128);
            l.v286 = l.v288;
            l.v24 = ((l.v287 as i64) as i128);
            return Some(43);
        }
        43 => {
            return Some(if (l.v4 != l.v288) { 44 } else { 45 });
        }
        44 => {
            l.v287 = (0_i64 as i128);
            l.v288 = (l.v286.wrapping_add(1_i64));
            l.v289 = ((l.v287 as i64) as i128);
            l.v286 = l.v288;
            l.v24 = ((l.v287 as i64) as i128);
            return Some(43);
        }
        45 => {
            return Some(47);
        }
        46 => {
            return Some(47);
        }
        47 => {
            // v13++;
            l.v283 = (l.v10.wrapping_add(40_i64));
            l.v290 = (l.v10.wrapping_sub(44_i64));
            l.v278 = ((l.v24 as i64) as i128);
            l.v279 = 0_i64;
            return Some(48);
        }
        48 => {
            return Some(if true { 49 } else { 64 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v272 = (l.v279 as u64);
            l.v280 = ((l.v278 as i64) as i128);
            return Some(if (((l.v272 as i64).wrapping_add(10_i64)) < (l.a3 as i64)) { 51 } else { 57 });
        }
        51 => {
            l.v281 = 0_i64;
            l.v282 = (0_i64 as i128);
            l.v274 = ((l.v282 as i64) as i128);
            l.v284 = l.v281;
            l.v285 = ((l.v282 as i64) as i128);
            return Some(if ((l.v272 as i64) < 11_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(27);
        }
        53 => {
            return Some(56);
        }
        54 => {
            return Some(32);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(63);
        }
        57 => {
            l.v274 = ((l.v280 as i64) as i128);
            return Some(if ((l.v272 as i64) >= 11_i64) { 58 } else { 60 });
        }
        58 => {
            l.v284 = 0_i64;
            l.v285 = ((l.v280 as i64) as i128);
            return Some(32);
        }
        59 => {
            return Some(62);
        }
        60 => {
            return Some(27);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(48);
        }
        64 => {
            return Some(65);
        }
        65 => {
            // v10 += v9;
            l.v11 = (l.v22.wrapping_sub((l.a3 as i64)));
            // v12 += v9;
            l.v14 = (l.v19.wrapping_add(l.v9));
            l.v15 = (l.v16.wrapping_sub((l.a3 as i64)));
            return Some(if (l.v13 == (l.a3 as i64)) { 66 } else { 68 });
        }
        66 => {
            l.v108 = 0_i64;
            l.v115 = 0_i64;
            l.v110 = 0_i64;
            l.v109 = 0_i64;
            l.v111 = 0_i64;
            l.v93 = ((l.v7 as i64) as i128);
            l.v95 = 0_i64;
            return Some(85);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(9);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v36 = 0_i64;
            // function_172550(v1 * a3, v36, a2, (char (**)[31])&g540);
            l.v38 = l.v37;
            l.v40 = l.v39;
            l.v41 = 0_i64;
            l.v42 = l.v36;
            l.v43 = l.v20;
            l.v44 = l.v21;
            l.v45 = l.v17;
            l.v46 = l.v18;
            return Some(72);
        }
        71 => {
            return Some(72);
        }
        72 => {
            panic!("index out of bounds");
            l.v47 = l.v38;
            l.v48 = l.v40;
            l.v49 = l.v41;
            l.v50 = l.v42;
            l.v51 = l.v43;
            l.v52 = l.v44;
            l.v53 = l.v45;
            l.v54 = l.v46;
            return Some(74);
        }
        73 => {
            return Some(74);
        }
        74 => {
            panic!("index out of bounds");
            l.v55 = l.v47;
            l.v56 = l.v48;
            l.v57 = l.v49;
            l.v58 = (l.a2 as i64);
            l.v59 = l.v51;
            l.v60 = l.v52;
            l.v61 = l.v53;
            l.v62 = l.v54;
            return Some(76);
        }
        75 => {
            return Some(76);
        }
        76 => {
            panic!("index out of bounds");
            l.v63 = l.v55;
            l.v64 = l.v57;
            l.v65 = (l.a2 as i64);
            l.v66 = l.v59;
            l.v67 = l.v60;
            l.v68 = l.v61;
            l.v69 = l.v62;
            return Some(78);
        }
        77 => {
            return Some(78);
        }
        78 => {
            panic!("index out of bounds");
            l.v70 = l.v63;
            l.v71 = l.v64;
            l.v72 = (l.a2 as i64);
            l.v73 = l.v66;
            l.v74 = l.v67;
            l.v75 = l.v68;
            l.v76 = l.v69;
            return Some(79);
        }
        79 => {
            l.v77 = (l.v72.wrapping_sub(l.v75));
            panic!("index out of bounds");
            l.v78 = l.v70;
            l.v79 = l.v71;
            l.v80 = l.v77;
            l.v81 = l.v73;
            l.v82 = l.v74;
            l.v83 = l.v75;
            l.v84 = l.v76;
            return Some(81);
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part2(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v85 = 0_i64;
            panic!("index out of bounds");
            l.v86 = l.v79;
            l.v87 = l.v85;
            l.v88 = l.v81;
            l.v89 = l.v82;
            l.v90 = l.v83;
            l.v91 = l.v84;
            return Some(83);
        }
        82 => {
            return Some(83);
        }
        83 => {
            panic!("index out of bounds");
            panic!("allocation failed");
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v92 = ((l.v93 as i64) as i128);
            l.v94 = (l.v95.wrapping_add(1_i64));
            l.v96 = (0_i64 as i128);
            l.v97 = l.v95;
            l.v98 = l.v3;
            return Some(87);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (l.v97 >= (l.a2 as i64)) { 88 } else { 90 });
        }
        88 => {
            return Some(72);
        }
        89 => {
            return Some(96);
        }
        90 => {
            l.v102 = (0_i64 as i128);
            l.v103 = (l.v98.wrapping_sub(1_i64));
            l.v96 = ((l.v102 as i64) as i128);
            // v97 += a3;
            l.v98 = l.v103;
            l.v101 = ((l.v102 as i64) as i128);
            l.v100 = l.v95;
            l.v99 = 0_i64;
            return Some(if (l.v103 != 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(87);
        }
        92 => {
            return Some(95);
        }
        93 => {
            return Some(97);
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
            l.v104 = l.v99;
            l.v105 = l.v100;
            l.v106 = ((l.v101 as i64) as i128);
            l.v107 = ((l.v106 as i64) as i128);
            return Some(if ((l.v104.wrapping_add(10_i64)) >= (l.a3 as i64)) { 98 } else { 100 });
        }
        98 => {
            return Some(107);
        }
        99 => {
            return Some(106);
        }
        100 => {
            l.v86 = l.v94;
            l.v87 = l.v105;
            l.v88 = l.v104;
            l.v89 = l.v108;
            l.v90 = l.v109;
            l.v91 = l.v3;
            return Some(if ((l.v105.wrapping_add(l.v110)) >= (l.a2 as i64)) { 101 } else { 103 });
        }
        101 => {
            return Some(83);
        }
        102 => {
            return Some(105);
        }
        103 => {
            l.v107 = (0_i64 as i128);
            return Some(107);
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
            l.v112 = ((l.v107 as i64) as i128);
            l.v113 = ((l.v112 as i64) as i128);
            return Some(if (l.v104 < 11_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(117);
        }
        109 => {
            return Some(116);
        }
        110 => {
            l.v114 = (l.v105.wrapping_add(l.v108));
            l.v64 = l.v94;
            l.v65 = l.v114;
            l.v66 = l.v104;
            l.v67 = l.v108;
            l.v68 = l.v109;
            l.v69 = l.v3;
            return Some(if (l.v114 >= (l.a2 as i64)) { 111 } else { 113 });
        }
        111 => {
            return Some(78);
        }
        112 => {
            return Some(115);
        }
        113 => {
            l.v113 = (0_i64 as i128);
            return Some(117);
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
            l.v49 = l.v94;
            l.v50 = l.v105;
            l.v51 = l.v104;
            l.v52 = l.v108;
            l.v53 = l.v109;
            l.v54 = l.v3;
            return Some(if (l.v105 >= (l.a2 as i64)) { 118 } else { 120 });
        }
        118 => {
            return Some(74);
        }
        119 => {
            return Some(134);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part3(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v123 = ((l.v113 as i64) as i128);
            l.v124 = (l.v104.wrapping_add(1_i64));
            l.v125 = 0_i64;
            // *(int32_t *)(4 * v105 + a1) = (int32_t)v125;
            l.v101 = ((l.v123 as i64) as i128);
            l.v100 = (l.v105.wrapping_add((l.a3 as i64)));
            l.v99 = l.v124;
            return Some(if (l.v124 != (l.a3 as i64)) { 121 } else { 123 });
        }
        121 => {
            return Some(97);
        }
        122 => {
            return Some(133);
        }
        123 => {
            l.v93 = ((l.v123 as i64) as i128);
            l.v95 = l.v94;
            return Some(if (l.v94 != (l.a3 as i64)) { 124 } else { 126 });
        }
        124 => {
            return Some(85);
        }
        125 => {
            return Some(132);
        }
        126 => {
            l.v122 = (0_i64 as i128);
            l.v117 = l.a1;
            l.v116 = l.v6;
            l.v120 = (l.a2 as i64);
            l.v121 = 0_i64;
            l.v119 = l.v2;
            l.v118 = 0_i64;
            return Some(if (l.v1 == 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(70);
        }
        128 => {
            return Some(131);
        }
        129 => {
            return Some(135);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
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
            l.v126 = l.v118;
            l.v127 = l.v119;
            l.v128 = l.v121;
            l.v129 = l.v120;
            l.v130 = l.v116;
            l.v131 = l.v117;
            l.v132 = (0_i64 as i128);
            l.v133 = ((l.v132 as i64) as i128);
            l.v134 = 0_i64;
            l.v135 = ((l.v132 as i64) as i128);
            l.v136 = 0_i64;
            return Some(if ((l.a3 as i64) < 8_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(141);
        }
        137 => {
            return Some(140);
        }
        138 => {
            return Some(143);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v137 = ((l.v135 as i64) as i128);
            l.v138 = 0_i64;
            return Some(153);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v263 = 0_i64;
            l.v264 = (0_i64 as i128);
            l.v265 = (0_i64 as i128);
            l.v266 = (0_i64 as i128);
            l.v267 = (0_i64 as i128);
            l.v268 = (0_i64 as i128);
            l.v269 = (0_i64 as i128);
            l.v270 = (0_i64 as i128);
            l.v271 = (l.v134.wrapping_add(8_i64));
            l.v133 = ((l.v270 as i64) as i128);
            l.v134 = l.v271;
            return Some(if (l.v5 != l.v271) { 144 } else { 146 });
        }
        144 => {
            return Some(143);
        }
        145 => {
            return Some(152);
        }
        146 => {
            l.v135 = ((l.v270 as i64) as i128);
            l.v136 = l.v271;
            l.v142 = ((l.v270 as i64) as i128);
            return Some(if (l.v4 == 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(159);
        }
        148 => {
            return Some(151);
        }
        149 => {
            return Some(141);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v139 = (0_i64 as i32);
            l.v140 = (0_i64 as i128);
            l.v141 = (l.v138.wrapping_add(1_i64));
            l.v137 = ((l.v140 as i64) as i128);
            l.v138 = l.v141;
            l.v142 = ((l.v140 as i64) as i128);
            return Some(if (l.v4 != l.v141) { 154 } else { 156 });
        }
        154 => {
            return Some(153);
        }
        155 => {
            return Some(158);
        }
        156 => {
            return Some(159);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v143 = (l.v131.wrapping_add(40_i64));
            l.v144 = (l.v131.wrapping_sub(44_i64));
            l.v145 = ((l.v142 as i64) as i128);
            l.v146 = 0_i64;
            return Some(161);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part4(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v147 = (l.v146 as u64);
            l.v148 = ((l.v145 as i64) as i128);
            return Some(if (((l.v147 as i64).wrapping_add(10_i64)) < (l.a3 as i64)) { 162 } else { 168 });
        }
        162 => {
            l.v152 = 0_i64;
            l.v153 = (0_i64 as i128);
            l.v150 = ((l.v153 as i64) as i128);
            l.v149 = l.v152;
            l.v151 = ((l.v153 as i64) as i128);
            return Some(if ((l.v147 as i64) < 11_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(175);
        }
        164 => {
            return Some(167);
        }
        165 => {
            return Some(181);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(174);
        }
        168 => {
            l.v150 = ((l.v148 as i64) as i128);
            return Some(if ((l.v147 as i64) >= 11_i64) { 169 } else { 171 });
        }
        169 => {
            l.v149 = 0_i64;
            l.v151 = ((l.v148 as i64) as i128);
            return Some(181);
        }
        170 => {
            return Some(173);
        }
        171 => {
            return Some(175);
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
            l.v55 = l.v109;
            l.v56 = l.v128;
            l.v57 = l.v127;
            l.v58 = (l.v147 as i64);
            l.v59 = l.v5;
            l.v60 = l.v108;
            l.v61 = l.v130;
            l.v62 = l.v131;
            return Some(if (l.v129 != (l.v147 as i64)) { 176 } else { 178 });
        }
        176 => {
            l.v154 = 0_i64;
            l.v155 = ((l.v150 as i64) as i128);
            return Some(187);
        }
        177 => {
            return Some(180);
        }
        178 => {
            return Some(76);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v154 = l.v149;
            l.v155 = (0_i64 as i128);
            l.v55 = l.v109;
            l.v56 = l.v128;
            l.v57 = l.v127;
            l.v58 = l.v129;
            l.v59 = l.v5;
            l.v60 = l.v108;
            l.v61 = l.v130;
            l.v62 = l.v131;
            return Some(if (l.v129 == (l.v147 as i64)) { 182 } else { 184 });
        }
        182 => {
            return Some(76);
        }
        183 => {
            return Some(186);
        }
        184 => {
            return Some(187);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v156 = 0_i64;
            // *(int32_t *)(v154 + v127) = (int32_t)v156;
            l.v157 = ((l.v147 as i64).wrapping_add(1_i64));
            l.v145 = ((l.v155 as i64) as i128);
            l.v146 = l.v157;
            return Some(if (l.v157 != (l.a3 as i64)) { 188 } else { 190 });
        }
        188 => {
            return Some(161);
        }
        189 => {
            return Some(200);
        }
        190 => {
            l.v160 = 0_i64;
            l.v159 = ((l.v122 as i64) as i128);
            l.v158 = 0_i64;
            return Some(if (l.v160 != (l.a3 as i64)) { 191 } else { 197 });
        }
        191 => {
            l.v161 = (l.v130.wrapping_add(l.v9));
            l.v162 = (l.v131.wrapping_add(l.v9));
            l.v117 = l.v162;
            l.v116 = l.v161;
            l.v120 = (l.v129.wrapping_sub((l.a3 as i64)));
            l.v121 = (l.v128.wrapping_sub((l.a3 as i64)));
            l.v119 = (l.v127.wrapping_add(l.v9));
            l.v118 = l.v160;
            l.v37 = l.v109;
            l.v39 = l.v128;
            l.v20 = l.v5;
            l.v21 = l.v108;
            l.v17 = l.v161;
            l.v18 = l.v162;
            return Some(if (l.v160 == l.v1) { 192 } else { 194 });
        }
        192 => {
            return Some(70);
        }
        193 => {
            return Some(196);
        }
        194 => {
            return Some(135);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(199);
        }
        197 => {
            return Some(201);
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

// split-helper 6/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part5(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v163 = l.v158;
            l.v164 = ((l.v159 as i64) as i128);
            l.v165 = (l.v163.wrapping_add(1_i64));
            l.v166 = (0_i64 as i128);
            l.v167 = l.v163;
            l.v168 = l.v3;
            return Some(203);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v169 = l.v168;
            l.v170 = l.v167;
            l.v38 = l.v109;
            l.v40 = l.v128;
            l.v41 = l.v165;
            l.v42 = l.v170;
            l.v43 = l.v169;
            l.v44 = l.v108;
            l.v45 = l.v3;
            l.v46 = l.v111;
            return Some(if (l.v170 >= (l.a2 as i64)) { 204 } else { 206 });
        }
        204 => {
            return Some(72);
        }
        205 => {
            return Some(212);
        }
        206 => {
            l.v174 = (0_i64 as i128);
            l.v175 = (l.v169.wrapping_sub(1_i64));
            l.v166 = ((l.v174 as i64) as i128);
            l.v167 = (l.v170.wrapping_add((l.a3 as i64)));
            l.v168 = l.v175;
            l.v173 = ((l.v174 as i64) as i128);
            l.v172 = l.v163;
            l.v171 = 0_i64;
            return Some(if (l.v175 != 0_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(203);
        }
        208 => {
            return Some(211);
        }
        209 => {
            return Some(213);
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
            l.v176 = l.v171;
            l.v177 = l.v172;
            l.v178 = ((l.v173 as i64) as i128);
            l.v179 = ((l.v178 as i64) as i128);
            return Some(if ((l.v176.wrapping_add(10_i64)) >= (l.a3 as i64)) { 214 } else { 216 });
        }
        214 => {
            return Some(223);
        }
        215 => {
            return Some(222);
        }
        216 => {
            l.v78 = l.v109;
            l.v79 = l.v165;
            l.v80 = l.v177;
            l.v81 = l.v176;
            l.v82 = l.v108;
            l.v83 = l.v3;
            l.v84 = l.v111;
            return Some(if ((l.v177.wrapping_add(l.v110)) >= (l.a2 as i64)) { 217 } else { 219 });
        }
        217 => {
            return Some(81);
        }
        218 => {
            return Some(221);
        }
        219 => {
            l.v179 = (0_i64 as i128);
            return Some(223);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v180 = ((l.v179 as i64) as i128);
            l.v181 = ((l.v180 as i64) as i128);
            return Some(if (l.v176 < 11_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(233);
        }
        225 => {
            return Some(232);
        }
        226 => {
            l.v182 = (l.v177.wrapping_add(l.v108));
            l.v63 = l.v109;
            l.v64 = l.v165;
            l.v65 = l.v182;
            l.v66 = l.v176;
            l.v67 = l.v108;
            l.v68 = l.v3;
            l.v69 = l.v111;
            return Some(if (l.v182 >= (l.a2 as i64)) { 227 } else { 229 });
        }
        227 => {
            return Some(78);
        }
        228 => {
            return Some(231);
        }
        229 => {
            l.v181 = (0_i64 as i128);
            return Some(233);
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
            l.v47 = l.v109;
            l.v48 = l.v128;
            l.v49 = l.v165;
            l.v50 = l.v177;
            l.v51 = l.v176;
            l.v52 = l.v108;
            l.v53 = l.v3;
            l.v54 = l.v111;
            return Some(if (l.v177 >= (l.a2 as i64)) { 234 } else { 236 });
        }
        234 => {
            return Some(74);
        }
        235 => {
            return Some(246);
        }
        236 => {
            l.v190 = ((l.v181 as i64) as i128);
            l.v191 = (l.v176.wrapping_add(1_i64));
            l.v192 = 0_i64;
            // *(int32_t *)(4 * v177 + a1) = (int32_t)v192;
            l.v173 = ((l.v190 as i64) as i128);
            l.v172 = (l.v177.wrapping_add((l.a3 as i64)));
            l.v171 = l.v191;
            return Some(if (l.v191 != (l.a3 as i64)) { 237 } else { 239 });
        }
        237 => {
            return Some(213);
        }
        238 => {
            return Some(245);
        }
        239 => {
            l.v159 = ((l.v190 as i64) as i128);
            l.v158 = l.v165;
            return Some(if (l.v165 != (l.a3 as i64)) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part6(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(201);
        }
        241 => {
            return Some(244);
        }
        242 => {
            l.v189 = (0_i64 as i128);
            l.v184 = l.a1;
            l.v183 = l.v6;
            l.v187 = (l.a2 as i64);
            l.v188 = 0_i64;
            l.v186 = l.v2;
            l.v185 = 0_i64;
            return Some(247);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v193 = l.v185;
            l.v194 = l.v186;
            l.v195 = l.v188;
            l.v196 = l.v187;
            l.v197 = l.v183;
            l.v198 = l.v184;
            l.v199 = (0_i64 as i128);
            l.v200 = ((l.v199 as i64) as i128);
            l.v201 = 0_i64;
            l.v202 = ((l.v199 as i64) as i128);
            l.v203 = 0_i64;
            return Some(if ((l.a3 as i64) < 8_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(253);
        }
        249 => {
            return Some(252);
        }
        250 => {
            return Some(255);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v204 = ((l.v202 as i64) as i128);
            l.v205 = 0_i64;
            return Some(265);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v253 = 0_i64;
            l.v254 = (0_i64 as i128);
            l.v255 = (0_i64 as i128);
            l.v256 = (0_i64 as i128);
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i128);
            l.v259 = (0_i64 as i128);
            l.v260 = (0_i64 as i128);
            l.v261 = (0_i64 as i128);
            l.v262 = (l.v201.wrapping_add(8_i64));
            l.v200 = ((l.v261 as i64) as i128);
            l.v201 = l.v262;
            return Some(if (l.v5 != l.v262) { 256 } else { 258 });
        }
        256 => {
            return Some(255);
        }
        257 => {
            return Some(264);
        }
        258 => {
            l.v202 = ((l.v261 as i64) as i128);
            l.v203 = l.v262;
            l.v209 = ((l.v261 as i64) as i128);
            return Some(if (l.v4 == 0_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(271);
        }
        260 => {
            return Some(263);
        }
        261 => {
            return Some(253);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v206 = (0_i64 as i32);
            l.v207 = (0_i64 as i128);
            l.v208 = (l.v205.wrapping_add(1_i64));
            l.v204 = ((l.v207 as i64) as i128);
            l.v205 = l.v208;
            l.v209 = ((l.v207 as i64) as i128);
            return Some(if (l.v4 != l.v208) { 266 } else { 268 });
        }
        266 => {
            return Some(265);
        }
        267 => {
            return Some(270);
        }
        268 => {
            return Some(271);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v210 = (l.v198.wrapping_add(40_i64));
            l.v211 = (l.v198.wrapping_sub(44_i64));
            l.v212 = ((l.v209 as i64) as i128);
            l.v213 = 0_i64;
            return Some(273);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v214 = (l.v213 as u64);
            l.v215 = ((l.v212 as i64) as i128);
            return Some(if (((l.v214 as i64).wrapping_add(10_i64)) < (l.a3 as i64)) { 274 } else { 280 });
        }
        274 => {
            l.v219 = 0_i64;
            l.v220 = (0_i64 as i128);
            l.v217 = ((l.v220 as i64) as i128);
            l.v216 = l.v219;
            l.v218 = ((l.v220 as i64) as i128);
            return Some(if ((l.v214 as i64) < 11_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(287);
        }
        276 => {
            return Some(279);
        }
        277 => {
            return Some(293);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(286);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part7(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v217 = ((l.v215 as i64) as i128);
            return Some(if ((l.v214 as i64) >= 11_i64) { 281 } else { 283 });
        }
        281 => {
            l.v216 = 0_i64;
            l.v218 = ((l.v215 as i64) as i128);
            return Some(293);
        }
        282 => {
            return Some(285);
        }
        283 => {
            return Some(287);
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
            l.v55 = l.v109;
            l.v56 = l.v195;
            l.v57 = l.v194;
            l.v58 = (l.v214 as i64);
            l.v59 = l.v5;
            l.v60 = l.v108;
            l.v61 = l.v197;
            l.v62 = l.v198;
            return Some(if (l.v196 != (l.v214 as i64)) { 288 } else { 290 });
        }
        288 => {
            l.v221 = 0_i64;
            l.v222 = ((l.v217 as i64) as i128);
            return Some(299);
        }
        289 => {
            return Some(292);
        }
        290 => {
            return Some(76);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v221 = l.v216;
            l.v222 = (0_i64 as i128);
            l.v55 = l.v109;
            l.v56 = l.v195;
            l.v57 = l.v194;
            l.v58 = l.v196;
            l.v59 = l.v5;
            l.v60 = l.v108;
            l.v61 = l.v197;
            l.v62 = l.v198;
            return Some(if (l.v196 == (l.v214 as i64)) { 294 } else { 296 });
        }
        294 => {
            return Some(76);
        }
        295 => {
            return Some(298);
        }
        296 => {
            return Some(299);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v223 = 0_i64;
            // *(int32_t *)(v221 + v194) = (int32_t)v223;
            l.v224 = ((l.v214 as i64).wrapping_add(1_i64));
            l.v212 = ((l.v222 as i64) as i128);
            l.v213 = l.v224;
            return Some(if (l.v224 != (l.a3 as i64)) { 300 } else { 302 });
        }
        300 => {
            return Some(273);
        }
        301 => {
            return Some(312);
        }
        302 => {
            l.v227 = 0_i64;
            l.v226 = ((l.v189 as i64) as i128);
            l.v225 = 0_i64;
            return Some(if (l.v227 != (l.a3 as i64)) { 303 } else { 309 });
        }
        303 => {
            l.v228 = (l.v197.wrapping_add(l.v9));
            l.v229 = (l.v198.wrapping_add(l.v9));
            l.v184 = l.v229;
            l.v183 = l.v228;
            l.v187 = (l.v196.wrapping_sub((l.a3 as i64)));
            l.v188 = (l.v195.wrapping_sub((l.a3 as i64)));
            l.v186 = (l.v194.wrapping_add(l.v9));
            l.v185 = l.v227;
            l.v37 = l.v109;
            l.v39 = l.v195;
            l.v20 = l.v5;
            l.v21 = l.v108;
            l.v17 = l.v228;
            l.v18 = l.v229;
            return Some(if (l.v227 == l.v1) { 304 } else { 306 });
        }
        304 => {
            return Some(70);
        }
        305 => {
            return Some(308);
        }
        306 => {
            return Some(247);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(311);
        }
        309 => {
            return Some(313);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v230 = l.v225;
            l.v231 = ((l.v226 as i64) as i128);
            l.v232 = (l.v230.wrapping_add(1_i64));
            l.v233 = (0_i64 as i128);
            l.v234 = l.v230;
            l.v235 = l.v3;
            return Some(315);
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v236 = l.v235;
            l.v237 = l.v234;
            l.v38 = l.v109;
            l.v40 = l.v195;
            l.v41 = l.v232;
            l.v42 = l.v237;
            l.v43 = l.v236;
            l.v44 = l.v108;
            l.v45 = l.v3;
            l.v46 = l.v111;
            return Some(if (l.v237 >= (l.a2 as i64)) { 316 } else { 318 });
        }
        316 => {
            return Some(72);
        }
        317 => {
            return Some(324);
        }
        318 => {
            l.v241 = (0_i64 as i128);
            l.v242 = (l.v236.wrapping_sub(1_i64));
            l.v233 = ((l.v241 as i64) as i128);
            l.v234 = (l.v237.wrapping_add((l.a3 as i64)));
            l.v235 = l.v242;
            l.v240 = ((l.v241 as i64) as i128);
            l.v239 = l.v230;
            l.v238 = 0_i64;
            return Some(if (l.v242 != 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(315);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0xcd1970 | source=crates/kr-render/src/canvas_text.rs:465 | blocks=320..358
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cd1970_part8(l: &mut LocalsCD1970, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(323);
        }
        321 => {
            return Some(325);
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
            l.v243 = l.v238;
            l.v244 = l.v239;
            l.v245 = ((l.v240 as i64) as i128);
            l.v246 = ((l.v245 as i64) as i128);
            return Some(if ((l.v243.wrapping_add(10_i64)) >= (l.a3 as i64)) { 326 } else { 328 });
        }
        326 => {
            return Some(335);
        }
        327 => {
            return Some(334);
        }
        328 => {
            l.v78 = l.v109;
            l.v79 = l.v232;
            l.v80 = l.v244;
            l.v81 = l.v243;
            l.v82 = l.v108;
            l.v83 = l.v3;
            l.v84 = l.v111;
            return Some(if ((l.v244.wrapping_add(l.v110)) >= (l.a2 as i64)) { 329 } else { 331 });
        }
        329 => {
            return Some(81);
        }
        330 => {
            return Some(333);
        }
        331 => {
            l.v246 = (0_i64 as i128);
            return Some(335);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v247 = ((l.v246 as i64) as i128);
            l.v248 = ((l.v247 as i64) as i128);
            return Some(if (l.v243 < 11_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(345);
        }
        337 => {
            return Some(344);
        }
        338 => {
            l.v249 = (l.v244.wrapping_add(l.v108));
            l.v63 = l.v109;
            l.v64 = l.v232;
            l.v65 = l.v249;
            l.v66 = l.v243;
            l.v67 = l.v108;
            l.v68 = l.v3;
            l.v69 = l.v111;
            return Some(if (l.v249 >= (l.a2 as i64)) { 339 } else { 341 });
        }
        339 => {
            return Some(78);
        }
        340 => {
            return Some(343);
        }
        341 => {
            l.v248 = (0_i64 as i128);
            return Some(345);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v47 = l.v109;
            l.v48 = l.v195;
            l.v49 = l.v232;
            l.v50 = l.v244;
            l.v51 = l.v243;
            l.v52 = l.v108;
            l.v53 = l.v3;
            l.v54 = l.v111;
            return Some(if (l.v244 >= (l.a2 as i64)) { 346 } else { 348 });
        }
        346 => {
            return Some(74);
        }
        347 => {
            return Some(357);
        }
        348 => {
            l.v250 = ((l.v248 as i64) as i128);
            l.v251 = (l.v243.wrapping_add(1_i64));
            l.v252 = 0_i64;
            // *(int32_t *)(4 * v244 + a1) = (int32_t)v252;
            l.v240 = ((l.v250 as i64) as i128);
            l.v239 = (l.v244.wrapping_add((l.a3 as i64)));
            l.v238 = l.v251;
            return Some(if (l.v251 != (l.a3 as i64)) { 349 } else { 351 });
        }
        349 => {
            return Some(325);
        }
        350 => {
            return Some(356);
        }
        351 => {
            l.v226 = ((l.v250 as i64) as i128);
            l.v225 = l.v232;
            return Some(if (l.v232 == (l.a3 as i64)) { 352 } else { 354 });
        }
        352 => {
            // free(mem);
            l._ret = 0_i64;
            return None;
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(313);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xcd1970 | size=1795B | source=crates/kr-render/src/canvas_text.rs:465
// attributed_module=kr_render::canvas_text | attr_crate=kr-render | attr_source=crates/kr-render/src/canvas_text.rs:465 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cd1970(a1: i64, a2: u64, a3: u64) -> i64 {
    let mut l = LocalsCD1970 {
        a1,
        a2,
        a3,
        mem: 0_i64,
        nmemb: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i64,
        v104: 0_i64,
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
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i128,
        v123: 0_i128,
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
        v133: 0_i128,
        v134: 0_i64,
        v135: 0_i128,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i64,
        v139: 0_i32,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i128,
        v146: 0_i64,
        v147: 0_u64,
        v148: 0_i128,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i64,
        v155: 0_i128,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i128,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i128,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i128,
        v201: 0_i64,
        v202: 0_i128,
        v203: 0_i64,
        v204: 0_i128,
        v205: 0_i64,
        v206: 0_i32,
        v207: 0_i128,
        v208: 0_i64,
        v209: 0_i128,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i128,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i128,
        v216: 0_i64,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i64,
        v222: 0_i128,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i128,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i128,
        v230: 0_i64,
        v231: 0_i128,
        v232: 0_i64,
        v233: 0_i128,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i128,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i128,
        v248: 0_i128,
        v249: 0_i64,
        v25: 0_i128,
        v250: 0_i128,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i128,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i128,
        v265: 0_i128,
        v266: 0_i128,
        v267: 0_i128,
        v268: 0_i128,
        v269: 0_i128,
        v27: 0_i64,
        v270: 0_i128,
        v271: 0_i64,
        v272: 0_u64,
        v273: 0_i64,
        v274: 0_i128,
        v275: 0_i128,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i128,
        v279: 0_i64,
        v28: 0_i128,
        v280: 0_i128,
        v281: 0_i64,
        v282: 0_i128,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i128,
        v286: 0_i64,
        v287: 0_i128,
        v288: 0_i64,
        v289: 0_i128,
        v29: 0_i128,
        v290: 0_i64,
        v3: 0_i64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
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
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i128,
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
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i128,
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
            0 => sub_cd1970_part0(&mut l, _pc),
            1 => sub_cd1970_part1(&mut l, _pc),
            2 => sub_cd1970_part2(&mut l, _pc),
            3 => sub_cd1970_part3(&mut l, _pc),
            4 => sub_cd1970_part4(&mut l, _pc),
            5 => sub_cd1970_part5(&mut l, _pc),
            6 => sub_cd1970_part6(&mut l, _pc),
            7 => sub_cd1970_part7(&mut l, _pc),
            8 => sub_cd1970_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=332 | chunks=9
#[allow(dead_code)]
struct LocalsCCF680 {
    a1: i64,
    a2: i64,
    mem: i64,
    mem2: Vec<u8>,
    mem3: i64,
    mem4: i64,
    mem5: Vec<u8>,
    nmemb: u32,
    nmemb2: i32,
    result: i64,
    result2: i64,
    size: i64,
    size2: i64,
    v1: i128,
    v10: i64,
    v100: i128,
    v1000: i128,
    v1001: i128,
    v1002: i128,
    v1003: i128,
    v1004: i128,
    v1005: u32,
    v1006: i128,
    v1007: i64,
    v1008: i64,
    v1009: i128,
    v101: i128,
    v1010: i128,
    v1011: i128,
    v1012: i128,
    v1013: i128,
    v1014: i128,
    v1015: bool,
    v1016: bool,
    v1017: bool,
    v1018: bool,
    v1019: i128,
    v102: i128,
    v1020: i32,
    v1021: i128,
    v1022: i128,
    v1023: i128,
    v1024: i128,
    v1025: i128,
    v1026: i128,
    v1027: i128,
    v1028: i128,
    v1029: i128,
    v103: i128,
    v1030: i128,
    v1031: i128,
    v1032: i128,
    v1033: i128,
    v1034: i128,
    v1035: i128,
    v1036: i128,
    v1037: i128,
    v1038: i128,
    v1039: i128,
    v104: i128,
    v1040: i128,
    v1041: i128,
    v1042: i128,
    v1043: i128,
    v1044: i128,
    v1045: i128,
    v1046: i128,
    v1047: i128,
    v1048: i128,
    v1049: i128,
    v105: i128,
    v1050: i128,
    v1051: i128,
    v1052: i128,
    v1053: i128,
    v1054: i128,
    v1055: i128,
    v1056: i128,
    v1057: i128,
    v1058: i128,
    v1059: i128,
    v106: i128,
    v1060: i128,
    v1061: i128,
    v1062: i128,
    v1063: i128,
    v1064: i128,
    v1065: i128,
    v1066: i128,
    v1067: i128,
    v1068: i128,
    v1069: i128,
    v107: i128,
    v1070: i128,
    v1071: i128,
    v1072: i128,
    v1073: i128,
    v1074: i128,
    v1075: i128,
    v1076: i128,
    v1077: i128,
    v1078: i128,
    v1079: i128,
    v108: i128,
    v1080: i128,
    v1081: i64,
    v1082: i128,
    v1083: i128,
    v1084: i64,
    v1085: i64,
    v1086: i64,
    v1087: i64,
    v1088: i64,
    v1089: i128,
    v109: i128,
    v1090: i128,
    v1091: i128,
    v1092: i64,
    v1093: i64,
    v1094: i8,
    v1095: i64,
    v1096: i64,
    v1097: i64,
    v1098: i64,
    v11: i128,
    v110: i128,
    v1100: i128,
    v1101: i128,
    v1102: i128,
    v1103: i128,
    v1104: bool,
    v1105: i128,
    v1106: i128,
    v1107: i128,
    v1108: i128,
    v1109: i128,
    v111: i128,
    v1110: i128,
    v1111: i128,
    v1112: i128,
    v1113: i128,
    v1114: i128,
    v1115: i128,
    v1116: i64,
    v1117: bool,
    v1118: bool,
    v1119: i64,
    v112: i128,
    v1120: i32,
    v1121: i128,
    v1122: i32,
    v1123: i128,
    v1124: i64,
    v1125: u64,
    v1126: i128,
    v1127: i128,
    v1128: i128,
    v1129: i128,
    v113: i64,
    v1130: i128,
    v1131: i128,
    v1132: i128,
    v1133: i128,
    v1134: i128,
    v1135: i128,
    v1136: i128,
    v1137: i128,
    v1138: i64,
    v1139: i64,
    v114: i64,
    v1140: i128,
    v1141: i128,
    v1142: i32,
    v1143: i128,
    v1144: i128,
    v1145: i128,
    v1146: i128,
    v1147: i128,
    v1148: i128,
    v1149: i64,
    v115: i64,
    v1150: i64,
    v1151: i64,
    v1152: i128,
    v1153: i64,
    v1154: i64,
    v1155: i64,
    v116: i64,
    v117: i64,
    v118: i128,
    v119: i128,
    v12: i128,
    v120: i128,
    v121: i128,
    v122: i128,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: u64,
    v127: i64,
    v128: i128,
    v129: i128,
    v13: i128,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i32,
    v134: i128,
    v135: i128,
    v136: i32,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i128,
    v140: i128,
    v141: i128,
    v142: i64,
    v143: i64,
    v144: i128,
    v145: i128,
    v146: i128,
    v147: i32,
    v148: i128,
    v149: i128,
    v15: i128,
    v150: i128,
    v151: i32,
    v152: i32,
    v153: i32,
    v154: i32,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i128,
    v159: i128,
    v16: i128,
    v160: i128,
    v161: i128,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i128,
    v169: i32,
    v17: i128,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i32,
    v176: i128,
    v177: i128,
    v178: i128,
    v179: i64,
    v18: i128,
    v180: i128,
    v181: i128,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i128,
    v190: i128,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i128,
    v196: i64,
    v197: i32,
    v198: i128,
    v199: i128,
    v2: i128,
    v20: i128,
    v200: i128,
    v201: i128,
    v202: i128,
    v203: u32,
    v204: i128,
    v205: i32,
    v206: i128,
    v207: i128,
    v208: i32,
    v209: i128,
    v21: u64,
    v210: i128,
    v211: i32,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i128,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i128,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: u64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i128,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i128,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i128,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i32,
    v244: i32,
    v245: i32,
    v246: i32,
    v247: i8,
    v248: i128,
    v249: i64,
    v25: i128,
    v250: i128,
    v251: i32,
    v252: i128,
    v253: i64,
    v254: i128,
    v255: i128,
    v256: i128,
    v257: i128,
    v258: i128,
    v259: i128,
    v26: i128,
    v260: i128,
    v261: i128,
    v262: i128,
    v263: i128,
    v264: i128,
    v265: i128,
    v266: i128,
    v267: i128,
    v268: i128,
    v269: i128,
    v27: i128,
    v270: i128,
    v271: i128,
    v272: i128,
    v273: i128,
    v274: i128,
    v275: i128,
    v276: i128,
    v277: i128,
    v278: i128,
    v279: i128,
    v28: i128,
    v280: i128,
    v281: i128,
    v282: i128,
    v283: i128,
    v284: i128,
    v285: i128,
    v286: i128,
    v287: i128,
    v288: i128,
    v289: i128,
    v29: i128,
    v290: i128,
    v291: i128,
    v292: i128,
    v293: i128,
    v294: i128,
    v295: i128,
    v296: i128,
    v297: i128,
    v298: i128,
    v299: i64,
    v3: i128,
    v30: i128,
    v300: i64,
    v301: i64,
    v302: u64,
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
    v312: i64,
    v313: i64,
    v314: i128,
    v315: i128,
    v316: i128,
    v317: i128,
    v318: i128,
    v319: i128,
    v32: i128,
    v320: i128,
    v321: i128,
    v322: i128,
    v323: i128,
    v324: i128,
    v325: i128,
    v326: i128,
    v327: i128,
    v328: u64,
    v329: i64,
    v33: i128,
    v330: u64,
    v331: u64,
    v332: u64,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i64,
    v337: i128,
    v338: i32,
    v339: i64,
    v34: i128,
    v340: i128,
    v341: i128,
    v342: i128,
    v343: i128,
    v344: i128,
    v345: i128,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i128,
    v350: i128,
    v351: i128,
    v352: i128,
    v353: i128,
    v354: i128,
    v355: i128,
    v356: i128,
    v357: i128,
    v358: i64,
    v359: u64,
    v36: i128,
    v360: i64,
    v361: i64,
    v362: u32,
    v363: u32,
    v364: i64,
    v365: i128,
    v366: i128,
    v367: i128,
    v368: i128,
    v369: i128,
    v37: i128,
    v370: i128,
    v371: i128,
    v372: i128,
    v373: i128,
    v374: i64,
    v375: i128,
    v376: i128,
    v377: i128,
    v378: i128,
    v379: i128,
    v38: i128,
    v380: i128,
    v381: i128,
    v382: i128,
    v383: i128,
    v384: i128,
    v385: i128,
    v386: i128,
    v387: i128,
    v388: i128,
    v389: i64,
    v39: i128,
    v390: i64,
    v391: i128,
    v392: i128,
    v393: i128,
    v394: i128,
    v395: i128,
    v396: i128,
    v397: i128,
    v398: i128,
    v399: i128,
    v4: u32,
    v40: i128,
    v400: i128,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i128,
    v406: i128,
    v407: i128,
    v408: i64,
    v409: i128,
    v41: i128,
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
    v42: i128,
    v420: i128,
    v421: i128,
    v422: i128,
    v423: i128,
    v424: i128,
    v425: i128,
    v426: i128,
    v427: i128,
    v428: i128,
    v429: i128,
    v43: i128,
    v430: i128,
    v431: i128,
    v432: i128,
    v433: i128,
    v434: i128,
    v435: i128,
    v436: i128,
    v437: i128,
    v438: i128,
    v439: i128,
    v44: i128,
    v440: i128,
    v441: i128,
    v442: i128,
    v443: i128,
    v444: i128,
    v445: i128,
    v446: i128,
    v447: i128,
    v448: i128,
    v449: i128,
    v45: i128,
    v450: i128,
    v451: i128,
    v452: i128,
    v453: i64,
    v454: i128,
    v455: i128,
    v456: i128,
    v457: i128,
    v458: i128,
    v459: i128,
    v46: i128,
    v460: i128,
    v461: i128,
    v462: i128,
    v463: i128,
    v464: i128,
    v465: i128,
    v466: i128,
    v467: i128,
    v468: i128,
    v469: i128,
    v47: i128,
    v470: i128,
    v471: i128,
    v472: i128,
    v473: i128,
    v474: i128,
    v475: i128,
    v476: i128,
    v477: i128,
    v478: i128,
    v479: i128,
    v48: i128,
    v480: i128,
    v481: i128,
    v482: i128,
    v483: i128,
    v484: i128,
    v485: i128,
    v486: i128,
    v487: i128,
    v488: i128,
    v489: i128,
    v49: i128,
    v490: i128,
    v491: i128,
    v492: i128,
    v493: i128,
    v494: i128,
    v495: i128,
    v496: i128,
    v497: i128,
    v498: i128,
    v499: i128,
    v5: i64,
    v50: i128,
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
    v51: i128,
    v510: i128,
    v511: i128,
    v512: i128,
    v513: i128,
    v514: i128,
    v515: i128,
    v516: i128,
    v517: i128,
    v518: i128,
    v519: i128,
    v52: i128,
    v520: i128,
    v521: i128,
    v522: i128,
    v523: i128,
    v524: i128,
    v525: i128,
    v526: i128,
    v527: i128,
    v528: i128,
    v529: i128,
    v53: i128,
    v530: i128,
    v531: i128,
    v532: i128,
    v533: i128,
    v534: i128,
    v535: i128,
    v536: i128,
    v537: i128,
    v538: i128,
    v539: i128,
    v54: i128,
    v540: i128,
    v541: i128,
    v542: i128,
    v543: i128,
    v544: i128,
    v545: i128,
    v546: i128,
    v547: i128,
    v548: i128,
    v549: i128,
    v55: i128,
    v550: i128,
    v551: i128,
    v552: i128,
    v553: i128,
    v554: i128,
    v555: i128,
    v556: i128,
    v557: i128,
    v558: i128,
    v559: i128,
    v56: i128,
    v560: i128,
    v561: i128,
    v562: i64,
    v563: i64,
    v564: i128,
    v565: i128,
    v566: i128,
    v567: i128,
    v568: i128,
    v569: i128,
    v57: i128,
    v570: i64,
    v571: i128,
    v572: i128,
    v573: i128,
    v574: u32,
    v575: i128,
    v576: i32,
    v577: i128,
    v578: u32,
    v579: u32,
    v58: i128,
    v580: i128,
    v581: i128,
    v582: i128,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: i64,
    v587: i64,
    v588: i64,
    v589: i128,
    v59: i128,
    v590: i64,
    v591: i128,
    v592: i128,
    v593: i128,
    v594: i128,
    v595: i128,
    v596: i128,
    v597: i128,
    v598: i128,
    v599: i128,
    v6: i64,
    v60: i128,
    v600: i128,
    v601: i128,
    v602: i128,
    v603: i128,
    v604: i64,
    v605: i128,
    v606: i128,
    v607: i128,
    v608: i64,
    v609: i64,
    v61: i128,
    v610: i64,
    v611: i64,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: i64,
    v618: i64,
    v619: i64,
    v62: i128,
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
    v63: i128,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i128,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: i64,
    v646: i64,
    v647: i64,
    v648: i64,
    v649: i64,
    v65: i128,
    v650: i64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: i64,
    v656: i64,
    v657: i64,
    v658: i64,
    v659: i64,
    v66: i128,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i32,
    v664: i64,
    v665: i64,
    v666: i64,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i128,
    v670: i64,
    v671: i64,
    v672: i64,
    v673: i64,
    v674: i64,
    v675: i128,
    v676: i64,
    v677: i64,
    v678: i128,
    v679: i32,
    v68: i128,
    v680: i128,
    v681: i128,
    v682: i128,
    v683: i128,
    v684: i128,
    v685: i128,
    v686: i32,
    v687: i8,
    v688: i128,
    v689: i128,
    v69: i128,
    v690: i128,
    v691: i128,
    v692: i128,
    v693: i128,
    v694: i128,
    v695: i128,
    v696: i128,
    v697: i128,
    v698: i128,
    v699: i128,
    v7: i64,
    v70: i128,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i64,
    v704: i128,
    v705: i128,
    v706: i32,
    v707: i64,
    v708: i64,
    v709: i64,
    v71: i128,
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
    v723: i64,
    v724: i64,
    v725: i64,
    v726: i64,
    v727: i64,
    v728: i64,
    v729: i64,
    v73: i128,
    v730: i64,
    v731: i64,
    v732: i64,
    v733: i128,
    v734: i128,
    v735: i128,
    v736: i128,
    v737: i128,
    v738: i128,
    v739: i128,
    v74: i128,
    v740: i128,
    v741: i64,
    v742: i64,
    v743: i128,
    v744: i128,
    v745: i32,
    v746: i64,
    v747: i128,
    v748: i128,
    v749: i128,
    v75: i128,
    v750: i32,
    v751: i128,
    v752: i32,
    v753: i128,
    v754: i128,
    v755: i128,
    v756: i128,
    v757: i128,
    v758: i128,
    v759: i128,
    v76: i128,
    v760: i64,
    v761: i64,
    v762: i64,
    v763: i64,
    v764: i64,
    v765: i64,
    v766: i64,
    v767: i64,
    v768: i64,
    v769: i128,
    v77: i128,
    v770: i128,
    v771: i128,
    v772: i128,
    v773: i128,
    v774: i128,
    v775: i128,
    v776: i64,
    v777: i128,
    v778: i64,
    v779: i128,
    v78: i128,
    v780: i64,
    v781: i128,
    v782: i64,
    v783: i64,
    v784: i64,
    v785: i64,
    v786: i128,
    v787: i128,
    v788: i128,
    v789: i128,
    v79: i128,
    v790: i32,
    v791: i128,
    v792: i128,
    v793: i64,
    v794: i128,
    v795: i128,
    v796: i128,
    v797: i128,
    v798: i128,
    v799: i128,
    v8: i64,
    v80: i128,
    v800: i128,
    v801: i128,
    v802: i128,
    v803: i128,
    v804: i128,
    v805: i128,
    v806: i128,
    v807: i128,
    v808: i128,
    v809: i128,
    v81: i128,
    v810: i128,
    v811: i128,
    v812: i128,
    v813: i128,
    v814: i128,
    v815: i128,
    v816: i128,
    v817: i128,
    v818: i128,
    v819: i128,
    v82: i128,
    v820: i128,
    v821: i128,
    v822: i128,
    v823: i128,
    v824: i128,
    v825: i128,
    v826: i128,
    v827: i128,
    v828: i128,
    v829: i128,
    v83: i128,
    v830: i128,
    v831: i128,
    v832: i128,
    v833: i128,
    v834: i128,
    v835: i128,
    v836: i128,
    v837: bool,
    v838: i64,
    v839: i64,
    v84: i128,
    v840: i64,
    v841: i64,
    v842: i64,
    v843: i64,
    v844: i128,
    v845: i128,
    v846: i128,
    v847: i128,
    v848: i128,
    v849: i128,
    v85: i128,
    v850: i128,
    v851: i128,
    v852: i128,
    v853: i128,
    v854: i128,
    v855: i128,
    v856: i128,
    v857: i128,
    v858: i128,
    v859: i128,
    v86: i128,
    v860: i128,
    v861: i128,
    v862: i128,
    v863: i128,
    v864: i128,
    v865: i128,
    v866: i128,
    v867: i128,
    v868: i128,
    v869: i128,
    v87: i128,
    v870: i128,
    v871: bool,
    v872: bool,
    v873: i128,
    v874: i128,
    v875: i32,
    v876: i128,
    v877: i128,
    v878: i64,
    v879: i64,
    v88: i128,
    v880: i64,
    v881: i128,
    v882: i128,
    v883: i128,
    v884: i128,
    v885: i128,
    v886: i128,
    v887: i32,
    v888: i128,
    v889: i64,
    v89: i128,
    v890: i64,
    v891: i64,
    v892: i128,
    v893: i128,
    v894: i128,
    v895: i128,
    v896: i128,
    v897: i128,
    v898: i128,
    v899: i128,
    v9: bool,
    v90: i128,
    v900: i128,
    v901: i128,
    v902: i128,
    v903: i128,
    v904: i128,
    v905: i128,
    v906: i128,
    v907: i128,
    v908: i128,
    v909: i128,
    v91: i128,
    v910: i128,
    v911: i128,
    v912: i128,
    v913: i128,
    v914: i128,
    v915: bool,
    v916: i128,
    v917: i128,
    v918: i128,
    v919: i128,
    v92: i128,
    v920: i128,
    v921: i128,
    v922: i128,
    v923: i128,
    v924: i64,
    v925: i64,
    v926: i64,
    v927: i64,
    v928: i64,
    v929: i64,
    v93: i128,
    v930: i128,
    v931: i128,
    v932: i128,
    v933: i128,
    v934: i128,
    v935: i128,
    v936: i128,
    v937: i128,
    v938: bool,
    v939: i128,
    v94: i128,
    v940: i128,
    v941: i128,
    v942: i128,
    v943: i128,
    v944: i128,
    v945: i128,
    v946: i128,
    v947: i128,
    v948: i128,
    v949: i128,
    v95: i128,
    v950: i128,
    v951: i128,
    v952: i128,
    v953: i128,
    v954: i128,
    v955: i128,
    v956: i128,
    v957: i128,
    v958: i128,
    v959: i128,
    v96: i128,
    v960: i128,
    v961: i128,
    v962: i128,
    v963: i64,
    v964: i64,
    v965: i64,
    v966: i64,
    v967: i64,
    v968: i64,
    v969: i64,
    v97: i128,
    v970: i128,
    v971: i128,
    v972: i128,
    v973: i8,
    v974: i64,
    v975: i64,
    v976: i64,
    v977: i128,
    v978: i64,
    v979: i64,
    v98: i128,
    v980: i128,
    v981: i128,
    v982: i32,
    v983: i128,
    v984: i128,
    v985: i128,
    v986: i32,
    v987: i128,
    v988: i128,
    v989: i128,
    v99: i128,
    v990: i128,
    v991: i32,
    v992: i64,
    v993: i128,
    v994: i128,
    v995: i128,
    v996: i32,
    v997: i128,
    v998: i128,
    v999: i128,
    _ret: i64,
}

// split-helper 1/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part0(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = ((l.v1 as i64) as i128);
            l.v4 = (0_i64 as u32);
            l.v5 = 0_i64;
            l.v6 = 0_i64;
            l.v7 = 0_i64;
            l.v8 = 0_i64;
            l.nmemb = (l.v7 as u32);
            l.v9 = (1_i64 != 0_i64);
            l.result = 1_i64;
            return Some(if ((l.nmemb as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(41);
        }
        2 => {
            return Some(9);
        }
        3 => {
            l.mem = 0_i64;
            l.v9 = (0_i64 != 0_i64);
            l.result = l.mem;
            l.v10 = l.v8;
            return Some(if (l.mem != 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(41);
        }
        5 => {
            return Some(8);
        }
        6 => {
            return Some(75);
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
            l.v12 = ((l.v11 as i64) as i128);
            l.v14 = ((l.v13 as i64) as i128);
            l.v15 = ((l.v14 as i64) as i128);
            l.v16 = ((l.v12 as i64) as i128);
            l.v17 = ((l.v14 as i64) as i128);
            l.v18 = ((l.v12 as i64) as i128);
            l.v20 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(22);
        }
        12 => {
            return Some(15);
        }
        13 => {
            return Some(28);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v23 = ((l.v22 as i64) as i128);
            l.v25 = (0_i64 as i128);
            l.v15 = ((l.v23 as i64) as i128);
            l.v16 = ((l.v25 as i64) as i128);
            l.v17 = ((l.v23 as i64) as i128);
            l.v18 = ((l.v25 as i64) as i128);
            l.v20 = (0_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(28);
        }
        18 => {
            return Some(21);
        }
        19 => {
            return Some(22);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v26 = ((l.v20 as i64) as i128);
            l.v27 = ((l.v18 as i64) as i128);
            l.v28 = ((l.v17 as i64) as i128);
            l.v29 = ((l.v28 as i64) as i128);
            l.v30 = ((l.v27 as i64) as i128);
            l.v31 = ((l.v26 as i64) as i128);
            l.v32 = ((l.v28 as i64) as i128);
            l.v33 = ((l.v27 as i64) as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = ((l.v26 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v21 as i64).wrapping_rem(_d) } }) != 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(34);
        }
        24 => {
            return Some(27);
        }
        25 => {
            return Some(39);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v36 = ((l.v16 as i64) as i128);
            l.v37 = ((l.v15 as i64) as i128);
            l.v38 = (0_i64 as i128);
            l.v29 = ((l.v37 as i64) as i128);
            l.v30 = ((l.v36 as i64) as i128);
            l.v31 = ((l.v38 as i64) as i128);
            l.v32 = ((l.v37 as i64) as i128);
            l.v33 = ((l.v36 as i64) as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = ((l.v38 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v21 as i64).wrapping_rem(_d) } }) == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(39);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(34);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v39 = ((l.v35 as i64) as i128);
            l.v40 = ((l.v34 as i64) as i128);
            l.v41 = ((l.v33 as i64) as i128);
            l.v42 = ((l.v32 as i64) as i128);
            l.v44 = (0_i64 as i128);
            l.v45 = (0_i64 as i128);
            l.v47 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v50 = (0_i64 as i128);
            l.v51 = (0_i64 as i128);
            l.v53 = (0_i64 as i128);
            l.v54 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            l.v56 = (0_i64 as i128);
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v60 = (0_i64 as i128);
            l.v61 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v68 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            // __asm_xorps(v55, v55);
            l.v70 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            l.v75 = (0_i64 as i128);
            l.v77 = (0_i64 as i128);
            l.v79 = (0_i64 as i128);
            l.v80 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v83 = (0_i64 as i128);
            l.v84 = (0_i64 as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = (0_i64 as i128);
            l.v87 = (0_i64 as i128);
            l.v88 = (0_i64 as i128);
            // __asm_ucomiss(v58, v82);
            // __asm_ucomiss(v72, v82);
            // __asm_ucomiss(v88, v82);
            l.v89 = (0_i64 as i128);
            l.v90 = (0_i64 as i128);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v94 = (0_i64 as i128);
            l.v95 = (0_i64 as i128);
            l.v96 = (0_i64 as i128);
            l.v98 = (0_i64 as i128);
            l.v100 = (0_i64 as i128);
            l.v102 = (0_i64 as i128);
            l.v103 = (0_i64 as i128);
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            l.v107 = (0_i64 as i128);
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            l.v113 = 0_i64;
            // *(int32_t *)(v115 + v114) = (int32_t)v113;
            l.v117 = (l.v116.wrapping_add(1_i64));
            l.v118 = ((l.v82 as i64) as i128);
            l.v119 = ((l.v112 as i64) as i128);
            l.v120 = ((l.v104 as i64) as i128);
            l.v121 = ((l.v107 as i64) as i128);
            l.v122 = ((l.v102 as i64) as i128);
            l.v123 = l.v117;
            return Some(if (l.v124 == l.v117) { 35 } else { 37 });
        }
        35 => {
            return Some(132);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(114);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v172 = ((l.v31 as i64) as i128);
            l.v173 = ((l.v30 as i64) as i128);
            l.v174 = ((l.v29 as i64) as i128);
            l.v32 = ((l.v174 as i64) as i128);
            l.v33 = ((l.v173 as i64) as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = ((l.v172 as i64) as i128);
            return Some(34);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part1(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v175 = (l.v5 as i32);
            l.v176 = (l.v8 as i128);
            l.v177 = (0_i64 as i128);
            l.v178 = (0_i64 as i128);
            l.v179 = 0_i64;
            l.v180 = (0_i64 as i128);
            l.v181 = (0_i64 as i128);
            l.v182 = 0_i64;
            // __asm_ucomiss(v181, v180);
            return Some(if (0_i64 != 0_i64) { 42 } else { 44 });
        }
        42 => {
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(a1 + 16) = v8;
            // *(int64_t *)a1 = (int64_t)v176;
            // *(int64_t *)(a1 + 8) = result;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int32_t *)(a1 + 24) = v175;
            // *(int32_t *)(a1 + 28) = v175;
            // field: Material::uv0 ([f32; 4] @ +32) | *(char *)(a1 + 32) = 0;
            l._ret = l.result;
            return None;
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v183 = 0_i64;
            return Some(if (l.v183 == 0_i64) { 45 } else { 51 });
        }
        45 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v191 = 0_i64;
            l.v190 = ((l.v181 as i64) as i128);
            l.v189 = l.v191;
            l.v186 = l.v8;
            l.v185 = l.v191;
            return Some(if (l.v191 >= 1152921504606846976_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(77);
        }
        47 => {
            return Some(50);
        }
        48 => {
            return Some(79);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(74);
        }
        51 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v192 = 0_i64;
            l.size = 0_i64;
            l.mem2 = vec![0u8; (l.size as usize).min(65536)];
            l.v10 = l.size;
            l.v184 = l.v192;
            return Some(if l.mem2.is_empty() { 52 } else { 54 });
        }
        52 => {
            return Some(75);
        }
        53 => {
            return Some(73);
        }
        54 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v193 = (l.v192.wrapping_add(16_i64));
            l.v194 = 0_i64;
            l.v195 = ((l.v180 as i64) as i128);
            l.v196 = 0_i64;
            // function_13065e0(&v187, *(int64_t *)(v193 - 8), v196);
            return Some(if (l.v187 == 0_i64) { 55 } else { 56 });
        }
        55 => {
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            l.v200 = (0_i64 as i128);
            l.v201 = (0_i64 as i128);
            l.v202 = (0_i64 as i128);
            l.v203 = (0_i64 as u32);
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i32);
            l.v206 = (0_i64 as i128);
            l.v207 = (0_i64 as i128);
            l.v208 = (0_i64 as i32);
            l.v209 = (0_i64 as i128);
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i32);
            l.v212 = ((l.v210 as i64) as i128);
            l.v213 = ((l.v209 as i64) as i128);
            l.v197 = (0_i64 as i32);
            return Some(59);
        }
        56 => {
            l.v212 = ((l.v181 as i64) as i128);
            l.v213 = ((l.v195 as i64) as i128);
            l.v197 = (-16777216_i64 as i32);
            return Some(if (l.v188 != 0_i64) { 57 } else { 58 });
        }
        57 => {
            // free((int64_t *)v188);
            l.v212 = ((l.v181 as i64) as i128);
            l.v213 = ((l.v195 as i64) as i128);
            l.v197 = (-16777216_i64 as i32);
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v214 = ((l.v212 as i64) as i128);
            // *(int32_t *)(4 * v194 + (int64_t)mem2) = v197;
            // v194++;
            l.v215 = ((l.v214 as i64) as i128);
            // v193 += 24;
            return Some(60);
        }
        60 => {
            return Some(if (l.v183 != l.v194) { 61 } else { 67 });
        }
        61 => {
            l.v195 = ((l.v213 as i64) as i128);
            l.v196 = 0_i64;
            // function_13065e0(&v187, *(int64_t *)(v193 - 8), v196);
            return Some(if (l.v187 == 0_i64) { 62 } else { 63 });
        }
        62 => {
            l.v198 = (0_i64 as i128);
            l.v199 = (0_i64 as i128);
            l.v200 = (0_i64 as i128);
            l.v201 = (0_i64 as i128);
            l.v202 = (0_i64 as i128);
            l.v203 = (0_i64 as u32);
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i32);
            l.v206 = (0_i64 as i128);
            l.v207 = (0_i64 as i128);
            l.v208 = (0_i64 as i32);
            l.v209 = (0_i64 as i128);
            l.v210 = (0_i64 as i128);
            l.v211 = (0_i64 as i32);
            l.v212 = ((l.v210 as i64) as i128);
            l.v213 = ((l.v209 as i64) as i128);
            l.v197 = (0_i64 as i32);
            return Some(66);
        }
        63 => {
            l.v216 = ((l.v215 as i64) as i128);
            l.v212 = ((l.v216 as i64) as i128);
            l.v213 = ((l.v195 as i64) as i128);
            l.v197 = (-16777216_i64 as i32);
            return Some(if (l.v188 != 0_i64) { 64 } else { 65 });
        }
        64 => {
            // free((int64_t *)v188);
            l.v212 = ((l.v216 as i64) as i128);
            l.v213 = ((l.v195 as i64) as i128);
            l.v197 = (-16777216_i64 as i32);
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v214 = ((l.v212 as i64) as i128);
            // *(int32_t *)(4 * v194 + (int64_t)mem2) = v197;
            // v194++;
            l.v215 = ((l.v214 as i64) as i128);
            // v193 += 24;
            return Some(60);
        }
        67 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v189 = 0_i64;
            l.v190 = ((l.v214 as i64) as i128);
            l.v186 = 0_i64;
            l.v185 = l.v189;
            return Some(if (l.v189 >= 1152921504606846976_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(77);
        }
        69 => {
            return Some(72);
        }
        70 => {
            return Some(79);
        }
        71 => {
            return Some(72);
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
            panic!("allocation failed");
            l.v217 = l.v10;
            l.v218 = l.v184;
            return Some(96);
        }
        76 => {
            return Some(77);
        }
        77 => {
            panic!("capacity overflow");
            l.v270 = ((l.v605 as i64) as i128);
            l.v285 = ((l.v606 as i64) as i128);
            l.v287 = ((l.v607 as i64) as i128);
            l.v219 = l.v186;
            l.v220 = l.v185;
            return Some(98);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v608 = 0_i64;
            return Some(if (l.v189 == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part2(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(141);
        }
        81 => {
            return Some(95);
        }
        82 => {
            l.size2 = 0_i64;
            l.mem5 = vec![0u8; (l.size2 as usize).min(65536)];
            l.v217 = l.size2;
            l.v218 = l.v189;
            return Some(if l.mem5.is_empty() { 83 } else { 85 });
        }
        83 => {
            return Some(96);
        }
        84 => {
            return Some(94);
        }
        85 => {
            l.v1133 = ((l.v190 as i64) as i128);
            l.v1134 = (0_i64 as i128);
            l.v1135 = (0_i64 as i128);
            l.v1136 = (0_i64 as i128);
            l.v1137 = (0_i64 as i128);
            l.v1138 = 0_i64;
            l.v1139 = 0_i64;
            l.v1140 = ((l.v1137 as i64) as i128);
            l.v1141 = ((l.v1134 as i64) as i128);
            l.v1142 = (0_i64 as i32);
            l.v1143 = (0_i64 as i128);
            l.v1144 = ((l.v1141 as i64) as i128);
            l.v1145 = ((l.v1135 as i64) as i128);
            l.v1146 = ((l.v1136 as i64) as i128);
            l.v1147 = ((l.v1143 as i64) as i128);
            l.v1148 = ((l.v1140 as i64) as i128);
            return Some(if (l.v1139 == l.v189) { 86 } else { 87 });
        }
        86 => {
            l.v1149 = 0_i64;
            l.v1150 = 0_i64;
            // function_174d60();
            l.v1148 = (0_i64 as i128);
            l.v1147 = (0_i64 as i128);
            l.v1146 = (0_i64 as i128);
            l.v1145 = (0_i64 as i128);
            l.v1144 = (0_i64 as i128);
            return Some(87);
        }
        87 => {
            l.v1151 = l.v189;
            l.v1136 = ((l.v1146 as i64) as i128);
            l.v1135 = ((l.v1145 as i64) as i128);
            l.v1152 = (0_i64 as i128);
            l.v1153 = 0_i64;
            l.v1154 = 0_i64;
            // *(int32_t *)v1154 = (int32_t)v1153;
            // *(int32_t *)(v1154 + 4) = (int32_t)__asm_movss_97(v1152);
            // v1139++;
            l.v1137 = (0_i64 as i128);
            // v1138 -= 4;
            l.v592 = ((l.v1137 as i64) as i128);
            l.v608 = l.v1151;
            return Some(88);
        }
        88 => {
            return Some(if (l.v1138 != 0_i64) { 89 } else { 92 });
        }
        89 => {
            l.v1140 = ((l.v1137 as i64) as i128);
            l.v1141 = ((l.v1144 as i64) as i128);
            l.v1142 = (0_i64 as i32);
            l.v1143 = (0_i64 as i128);
            l.v1144 = ((l.v1141 as i64) as i128);
            l.v1145 = ((l.v1135 as i64) as i128);
            l.v1146 = ((l.v1136 as i64) as i128);
            l.v1147 = ((l.v1143 as i64) as i128);
            l.v1148 = ((l.v1140 as i64) as i128);
            l.v1155 = l.v1151;
            return Some(if (l.v1139 == l.v1151) { 90 } else { 91 });
        }
        90 => {
            l.v1149 = 0_i64;
            l.v1150 = 0_i64;
            // function_174d60();
            l.v1148 = (0_i64 as i128);
            l.v1147 = (0_i64 as i128);
            l.v1146 = (0_i64 as i128);
            l.v1145 = (0_i64 as i128);
            l.v1144 = (0_i64 as i128);
            l.v1155 = l.v189;
            return Some(91);
        }
        91 => {
            l.v1151 = l.v1155;
            l.v1136 = ((l.v1146 as i64) as i128);
            l.v1135 = ((l.v1145 as i64) as i128);
            l.v1152 = (0_i64 as i128);
            l.v1153 = 0_i64;
            l.v1154 = 0_i64;
            // *(int32_t *)v1154 = (int32_t)v1153;
            // *(int32_t *)(v1154 + 4) = (int32_t)__asm_movss_97(v1152);
            // v1139++;
            l.v1137 = (0_i64 as i128);
            // v1138 -= 4;
            l.v592 = ((l.v1137 as i64) as i128);
            l.v608 = l.v1151;
            return Some(88);
        }
        92 => {
            return Some(141);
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
            panic!("allocation failed");
            panic!("allocation failed");
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.nmemb2 = (l.v219 as i32);
            l.mem3 = 0_i64;
            l.v217 = l.v219;
            l.v218 = l.v220;
            return Some(if (l.mem3 == 0_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(96);
        }
        100 => {
            return Some(140);
        }
        101 => {
            l.mem4 = 0_i64;
            l.v217 = l.v219;
            l.v218 = l.v220;
            return Some(if (l.mem4 == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(96);
        }
        103 => {
            return Some(139);
        }
        104 => {
            l.v261 = (0_i64 as i128);
            l.v262 = (0_i64 as i128);
            l.v263 = (0_i64 as i128);
            l.v264 = (0_i64 as i128);
            l.v265 = (0_i64 as i128);
            // __asm_movaps_92(v263);
            l.v266 = (0_i64 as i128);
            l.v267 = (0_i64 as i128);
            // __asm_movaps_92(v264);
            l.v268 = (0_i64 as i128);
            l.v269 = (0_i64 as i128);
            l.v271 = (0_i64 as i128);
            l.v272 = (0_i64 as i128);
            // __asm_ucomiss(v269, __asm_xorps(v268, v268));
            l.v273 = (0_i64 as i128);
            l.v274 = (0_i64 as i128);
            // __asm_movaps_92(v274);
            l.v275 = (0_i64 as i128);
            l.v276 = (0_i64 as i128);
            l.v277 = (0_i64 as i128);
            l.v278 = (0_i64 as i128);
            l.v279 = (0_i64 as i128);
            l.v280 = (0_i64 as i128);
            // __asm_movaps_92(v280);
            l.v281 = (0_i64 as i128);
            l.v282 = (0_i64 as i128);
            l.v283 = (0_i64 as i128);
            // __asm_movaps_92(__asm_shufps(v262, v262, 0));
            // __asm_movss(0x3f800000);
            // __asm_movaps_92(v271);
            // __asm_movaps_92(v273);
            // __asm_movaps_92(v278);
            // __asm_movaps_92(v283);
            // __asm_movaps_92(v272);
            // __asm_movaps_92(v277);
            // __asm_movaps_92(v281);
            l.v284 = (0_i64 as i128);
            // __asm_movaps_92(__asm_shufps(v284, v284, 0));
            l.v286 = (0_i64 as i128);
            l.v288 = (0_i64 as i128);
            // __asm_movaps_92(__asm_shufps(__asm_movaps(v271), v271, 0));
            l.v289 = (0_i64 as i128);
            l.v290 = (0_i64 as i128);
            l.v291 = (0_i64 as i128);
            l.v292 = (0_i64 as i128);
            l.v293 = (0_i64 as i128);
            l.v294 = (0_i64 as i128);
            l.v295 = (0_i64 as i128);
            // __asm_movaps_92(__asm_movss_107(__asm_shufps(v295, __asm_shufps(__asm_movaps(v273), v295, -11), -124), v278));
            l.v296 = (0_i64 as i128);
            l.v297 = (0_i64 as i128);
            // __asm_movaps_92(__asm_shufps(v296, __asm_movlhps(__asm_movaps(v297), v271), 34));
            l.v298 = (0_i64 as i128);
            // __asm_movaps_92(v298);
            // __asm_movss(0x3f000000);
            // __asm_movd(0x3f800000);
            // __asm_movaps(g291);
            // __asm_xorps(v298, v298);
            // __asm_movaps_92(v288);
            // __asm_movaps_92(v290);
            // __asm_movaps_92(v292);
            // __asm_movaps_92(v289);
            // __asm_movaps_92(v294);
            // __asm_movaps_92(v293);
            // __asm_movaps_92(v291);
            return Some(105);
        }
        105 => {
            return Some(if true { 106 } else { 136 });
        }
        106 => {
            l.v302 = (l.v301 as u64);
            l.v304 = l.v303;
            l.v126 = (l.v305 as u64);
            l.v307 = l.v306;
            l.v114 = l.v308;
            l.v143 = l.v309;
            l.v311 = l.v310;
            l.v313 = l.v312;
            l.v315 = ((l.v314 as i64) as i128);
            l.v317 = ((l.v316 as i64) as i128);
            l.v319 = ((l.v318 as i64) as i128);
            l.v321 = ((l.v320 as i64) as i128);
            l.v323 = ((l.v322 as i64) as i128);
            l.v325 = ((l.v324 as i64) as i128);
            l.v327 = ((l.v326 as i64) as i128);
            l.v328 = (0_i64 as u64);
            l.v329 = 0_i64;
            l.v330 = ((l.v329.wrapping_sub((l.v328 as i64))) as u64);
            l.v332 = (0_i64 as u64);
            // __asm_xorps(v327, v327);
            l.v333 = (0_i64 as i128);
            l.v334 = (0_i64 as i128);
            l.v335 = (0_i64 as i128);
            l.v336 = 0_i64;
            l.v337 = (0_i64 as i128);
            l.v150 = (0_i64 as i128);
            l.v339 = 0_i64;
            l.v340 = ((l.v325 as i64) as i128);
            l.v341 = ((l.v323 as i64) as i128);
            l.v342 = ((l.v321 as i64) as i128);
            l.v343 = ((l.v319 as i64) as i128);
            l.v344 = ((l.v317 as i64) as i128);
            l.v345 = ((l.v315 as i64) as i128);
            l.v346 = l.v311;
            l.v347 = l.v304;
            l.v348 = (l.v302 as i64);
            l.v349 = 0_i64;
            return Some(if ((l.v332 as i64) >= 4_i64) { 107 } else { 111 });
        }
        107 => {
            l.v354 = ((l.v351 as i64) as i128);
            l.v355 = ((l.v350 as i64) as i128);
            l.v356 = ((l.v353 as i64) as i128);
            l.v357 = ((l.v352 as i64) as i128);
            l.v358 = 0_i64;
            l.v359 = ((l.v358.wrapping_add(l.v307)) as u64);
            l.v360 = 0_i64;
            l.v361 = ((l.v332 as i64).wrapping_add(1_i64));
            l.v362 = (({ let _d = 4_i64; if _d == 0 { 0_i64 } else { l.v361.wrapping_rem(_d) } }) as u32);
            l.v363 = (0_i64 as u32);
            l.v364 = (l.v363 as i64);
            l.v365 = (0_i64 as i128);
            l.v366 = (0_i64 as i128);
            l.v367 = (0_i64 as i128);
            l.v368 = (0_i64 as i128);
            l.v369 = (0_i64 as i128);
            l.v370 = (0_i64 as i128);
            l.v371 = (0_i64 as i128);
            l.v372 = (0_i64 as i128);
            l.v373 = (0_i64 as i128);
            l.v374 = (l.v360.wrapping_sub(l.v364));
            l.v376 = (0_i64 as i128);
            l.v378 = (0_i64 as i128);
            l.v379 = ((l.v323 as i64) as i128);
            l.v380 = (0_i64 as i128);
            l.v382 = (0_i64 as i128);
            l.v384 = (0_i64 as i128);
            l.v385 = ((l.v355 as i64) as i128);
            l.v386 = ((l.v354 as i64) as i128);
            l.v387 = (0_i64 as i128);
            l.v388 = ((l.v315 as i64) as i128);
            l.v389 = 0_i64;
            l.v390 = l.v389;
            l.v391 = ((l.v388 as i64) as i128);
            l.v392 = ((l.v387 as i64) as i128);
            l.v393 = ((l.v386 as i64) as i128);
            l.v394 = ((l.v385 as i64) as i128);
            l.v395 = ((l.v384 as i64) as i128);
            l.v396 = ((l.v382 as i64) as i128);
            l.v397 = ((l.v380 as i64) as i128);
            l.v398 = ((l.v379 as i64) as i128);
            l.v399 = ((l.v378 as i64) as i128);
            l.v400 = ((l.v376 as i64) as i128);
            l.v401 = 0_i64;
            l.v402 = 0_i64;
            l.v403 = 0_i64;
            l.v404 = 0_i64;
            // __asm_xorps(v391, v391);
            l.v405 = (0_i64 as i128);
            l.v406 = (0_i64 as i128);
            // __asm_xorps(v399, v399);
            l.v407 = (0_i64 as i128);
            l.v408 = 0_i64;
            // __asm_xorps(v406, v406);
            l.v409 = (0_i64 as i128);
            // __asm_xorps(v398, v398);
            l.v410 = (0_i64 as i128);
            l.v411 = (0_i64 as i128);
            l.v412 = (0_i64 as i128);
            l.v413 = (0_i64 as i128);
            l.v414 = (0_i64 as i128);
            l.v415 = (0_i64 as i128);
            l.v417 = (0_i64 as i128);
            l.v418 = (0_i64 as i128);
            l.v419 = (0_i64 as i128);
            l.v420 = (0_i64 as i128);
            l.v421 = (0_i64 as i128);
            l.v423 = (0_i64 as i128);
            l.v424 = (0_i64 as i128);
            l.v425 = (0_i64 as i128);
            l.v426 = (0_i64 as i128);
            l.v427 = (0_i64 as i128);
            l.v428 = (0_i64 as i128);
            l.v430 = (0_i64 as i128);
            l.v431 = (0_i64 as i128);
            l.v432 = (0_i64 as i128);
            l.v433 = (0_i64 as i128);
            l.v434 = (0_i64 as i128);
            l.v435 = (0_i64 as i128);
            l.v436 = (0_i64 as i128);
            l.v437 = (0_i64 as i128);
            l.v438 = (0_i64 as i128);
            l.v439 = (0_i64 as i128);
            l.v441 = (0_i64 as i128);
            l.v442 = (0_i64 as i128);
            l.v443 = (0_i64 as i128);
            l.v444 = (0_i64 as i128);
            l.v445 = (0_i64 as i128);
            l.v446 = (0_i64 as i128);
            l.v447 = (0_i64 as i128);
            l.v449 = (0_i64 as i128);
            l.v450 = (0_i64 as i128);
            l.v451 = (0_i64 as i128);
            l.v452 = (0_i64 as i128);
            l.v453 = 0_i64;
            l.v454 = (0_i64 as i128);
            // __asm_movups_94(v454, v446);
            l.v455 = (0_i64 as i128);
            l.v456 = (0_i64 as i128);
            l.v457 = (0_i64 as i128);
            l.v458 = (0_i64 as i128);
            l.v459 = (0_i64 as i128);
            l.v460 = (0_i64 as i128);
            l.v461 = (0_i64 as i128);
            l.v462 = (0_i64 as i128);
            l.v463 = (0_i64 as i128);
            l.v464 = (0_i64 as i128);
            l.v465 = (0_i64 as i128);
            l.v466 = (0_i64 as i128);
            l.v467 = (0_i64 as i128);
            l.v469 = (0_i64 as i128);
            l.v470 = (0_i64 as i128);
            l.v471 = (0_i64 as i128);
            l.v472 = (0_i64 as i128);
            l.v473 = (0_i64 as i128);
            l.v474 = (0_i64 as i128);
            l.v475 = (0_i64 as i128);
            l.v476 = (0_i64 as i128);
            l.v477 = (0_i64 as i128);
            l.v478 = (0_i64 as i128);
            l.v479 = (0_i64 as i128);
            l.v480 = (0_i64 as i128);
            l.v481 = (0_i64 as i128);
            l.v482 = (0_i64 as i128);
            l.v483 = (0_i64 as i128);
            l.v484 = (0_i64 as i128);
            l.v485 = (0_i64 as i128);
            l.v487 = (0_i64 as i128);
            l.v489 = (0_i64 as i128);
            l.v490 = (0_i64 as i128);
            l.v491 = (0_i64 as i128);
            l.v492 = (0_i64 as i128);
            l.v493 = (0_i64 as i128);
            l.v494 = (0_i64 as i128);
            l.v496 = (0_i64 as i128);
            l.v497 = (0_i64 as i128);
            l.v498 = (0_i64 as i128);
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
            l.v512 = (0_i64 as i128);
            l.v513 = (0_i64 as i128);
            l.v514 = (0_i64 as i128);
            l.v515 = (0_i64 as i128);
            l.v516 = (0_i64 as i128);
            l.v517 = (0_i64 as i128);
            l.v518 = (0_i64 as i128);
            l.v519 = (0_i64 as i128);
            l.v520 = (0_i64 as i128);
            l.v521 = (0_i64 as i128);
            l.v522 = (0_i64 as i128);
            l.v523 = (0_i64 as i128);
            l.v524 = (0_i64 as i128);
            l.v525 = (0_i64 as i128);
            l.v526 = (0_i64 as i128);
            l.v527 = (0_i64 as i128);
            l.v528 = (0_i64 as i128);
            l.v529 = (0_i64 as i128);
            l.v530 = (0_i64 as i128);
            l.v531 = (0_i64 as i128);
            l.v532 = (0_i64 as i128);
            l.v533 = (0_i64 as i128);
            l.v534 = (0_i64 as i128);
            l.v535 = (0_i64 as i128);
            l.v536 = (0_i64 as i128);
            l.v537 = (0_i64 as i128);
            l.v538 = (0_i64 as i128);
            l.v539 = (0_i64 as i128);
            l.v540 = (0_i64 as i128);
            l.v541 = (0_i64 as i128);
            l.v543 = (0_i64 as i128);
            l.v544 = (0_i64 as i128);
            l.v545 = (0_i64 as i128);
            l.v546 = (0_i64 as i128);
            l.v547 = (0_i64 as i128);
            l.v548 = (0_i64 as i128);
            l.v549 = (0_i64 as i128);
            l.v550 = (0_i64 as i128);
            l.v551 = (0_i64 as i128);
            l.v552 = (0_i64 as i128);
            l.v553 = (0_i64 as i128);
            l.v554 = (0_i64 as i128);
            l.v555 = (0_i64 as i128);
            l.v556 = (0_i64 as i128);
            // __asm_movups_94(v556, v555);
            l.v558 = (0_i64 as i128);
            l.v559 = (0_i64 as i128);
            l.v376 = ((l.v559 as i64) as i128);
            l.v378 = (0_i64 as i128);
            l.v379 = ((l.v544 as i64) as i128);
            l.v380 = ((l.v531 as i64) as i128);
            l.v382 = ((l.v519 as i64) as i128);
            l.v384 = ((l.v525 as i64) as i128);
            l.v385 = ((l.v504 as i64) as i128);
            l.v386 = ((l.v547 as i64) as i128);
            l.v387 = ((l.v524 as i64) as i128);
            l.v388 = ((l.v518 as i64) as i128);
            l.v389 = (l.v390.wrapping_add(4_i64));
            return Some(108);
        }
        108 => {
            return Some(if (l.v374 != 0_i64) { 109 } else { 110 });
        }
        109 => {
            l.v390 = l.v389;
            l.v391 = ((l.v388 as i64) as i128);
            l.v392 = ((l.v387 as i64) as i128);
            l.v393 = ((l.v386 as i64) as i128);
            l.v394 = ((l.v385 as i64) as i128);
            l.v395 = ((l.v384 as i64) as i128);
            l.v396 = ((l.v382 as i64) as i128);
            l.v397 = ((l.v380 as i64) as i128);
            l.v398 = ((l.v379 as i64) as i128);
            l.v399 = ((l.v378 as i64) as i128);
            l.v400 = ((l.v376 as i64) as i128);
            l.v401 = 0_i64;
            l.v402 = 0_i64;
            l.v403 = 0_i64;
            l.v404 = 0_i64;
            // __asm_xorps(v391, v391);
            l.v405 = (0_i64 as i128);
            l.v406 = (0_i64 as i128);
            // __asm_xorps(v399, v399);
            l.v407 = (0_i64 as i128);
            l.v408 = 0_i64;
            // __asm_xorps(v406, v406);
            l.v409 = (0_i64 as i128);
            // __asm_xorps(v398, v398);
            l.v410 = (0_i64 as i128);
            l.v411 = (0_i64 as i128);
            l.v412 = (0_i64 as i128);
            l.v413 = (0_i64 as i128);
            l.v414 = (0_i64 as i128);
            l.v415 = (0_i64 as i128);
            l.v417 = (0_i64 as i128);
            l.v418 = (0_i64 as i128);
            l.v419 = (0_i64 as i128);
            l.v420 = (0_i64 as i128);
            l.v421 = (0_i64 as i128);
            l.v423 = (0_i64 as i128);
            l.v424 = (0_i64 as i128);
            l.v425 = (0_i64 as i128);
            l.v426 = (0_i64 as i128);
            l.v427 = (0_i64 as i128);
            l.v428 = (0_i64 as i128);
            l.v430 = (0_i64 as i128);
            l.v431 = (0_i64 as i128);
            l.v432 = (0_i64 as i128);
            l.v433 = (0_i64 as i128);
            l.v434 = (0_i64 as i128);
            l.v435 = (0_i64 as i128);
            l.v436 = (0_i64 as i128);
            l.v437 = (0_i64 as i128);
            l.v438 = (0_i64 as i128);
            l.v439 = (0_i64 as i128);
            l.v441 = (0_i64 as i128);
            l.v442 = (0_i64 as i128);
            l.v443 = (0_i64 as i128);
            l.v444 = (0_i64 as i128);
            l.v445 = (0_i64 as i128);
            l.v446 = (0_i64 as i128);
            l.v447 = (0_i64 as i128);
            l.v449 = (0_i64 as i128);
            l.v450 = (0_i64 as i128);
            l.v451 = (0_i64 as i128);
            l.v452 = (0_i64 as i128);
            l.v453 = 0_i64;
            l.v454 = (0_i64 as i128);
            // __asm_movups_94(v454, v446);
            l.v455 = (0_i64 as i128);
            l.v456 = (0_i64 as i128);
            l.v457 = (0_i64 as i128);
            l.v458 = (0_i64 as i128);
            l.v459 = (0_i64 as i128);
            l.v460 = (0_i64 as i128);
            l.v461 = (0_i64 as i128);
            l.v462 = (0_i64 as i128);
            l.v463 = (0_i64 as i128);
            l.v464 = (0_i64 as i128);
            l.v465 = (0_i64 as i128);
            l.v466 = (0_i64 as i128);
            l.v467 = (0_i64 as i128);
            l.v469 = (0_i64 as i128);
            l.v470 = (0_i64 as i128);
            l.v471 = (0_i64 as i128);
            l.v472 = (0_i64 as i128);
            l.v473 = (0_i64 as i128);
            l.v474 = (0_i64 as i128);
            l.v475 = (0_i64 as i128);
            l.v476 = (0_i64 as i128);
            l.v477 = (0_i64 as i128);
            l.v478 = (0_i64 as i128);
            l.v479 = (0_i64 as i128);
            l.v480 = (0_i64 as i128);
            l.v481 = (0_i64 as i128);
            l.v482 = (0_i64 as i128);
            l.v483 = (0_i64 as i128);
            l.v484 = (0_i64 as i128);
            l.v485 = (0_i64 as i128);
            l.v487 = (0_i64 as i128);
            l.v489 = (0_i64 as i128);
            l.v490 = (0_i64 as i128);
            l.v491 = (0_i64 as i128);
            l.v492 = (0_i64 as i128);
            l.v493 = (0_i64 as i128);
            l.v494 = (0_i64 as i128);
            l.v496 = (0_i64 as i128);
            l.v497 = (0_i64 as i128);
            l.v498 = (0_i64 as i128);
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
            l.v512 = (0_i64 as i128);
            l.v513 = (0_i64 as i128);
            l.v514 = (0_i64 as i128);
            l.v515 = (0_i64 as i128);
            l.v516 = (0_i64 as i128);
            l.v517 = (0_i64 as i128);
            l.v518 = (0_i64 as i128);
            l.v519 = (0_i64 as i128);
            l.v520 = (0_i64 as i128);
            l.v521 = (0_i64 as i128);
            l.v522 = (0_i64 as i128);
            l.v523 = (0_i64 as i128);
            l.v524 = (0_i64 as i128);
            l.v525 = (0_i64 as i128);
            l.v526 = (0_i64 as i128);
            l.v527 = (0_i64 as i128);
            l.v528 = (0_i64 as i128);
            l.v529 = (0_i64 as i128);
            l.v530 = (0_i64 as i128);
            l.v531 = (0_i64 as i128);
            l.v532 = (0_i64 as i128);
            l.v533 = (0_i64 as i128);
            l.v534 = (0_i64 as i128);
            l.v535 = (0_i64 as i128);
            l.v536 = (0_i64 as i128);
            l.v537 = (0_i64 as i128);
            l.v538 = (0_i64 as i128);
            l.v539 = (0_i64 as i128);
            l.v540 = (0_i64 as i128);
            l.v541 = (0_i64 as i128);
            l.v543 = (0_i64 as i128);
            l.v544 = (0_i64 as i128);
            l.v545 = (0_i64 as i128);
            l.v546 = (0_i64 as i128);
            l.v547 = (0_i64 as i128);
            l.v548 = (0_i64 as i128);
            l.v549 = (0_i64 as i128);
            l.v550 = (0_i64 as i128);
            l.v551 = (0_i64 as i128);
            l.v552 = (0_i64 as i128);
            l.v553 = (0_i64 as i128);
            l.v554 = (0_i64 as i128);
            l.v555 = (0_i64 as i128);
            l.v556 = (0_i64 as i128);
            // __asm_movups_94(v556, v555);
            l.v558 = (0_i64 as i128);
            l.v559 = (0_i64 as i128);
            l.v376 = ((l.v559 as i64) as i128);
            l.v378 = (0_i64 as i128);
            l.v379 = ((l.v544 as i64) as i128);
            l.v380 = ((l.v531 as i64) as i128);
            l.v382 = ((l.v519 as i64) as i128);
            l.v384 = ((l.v525 as i64) as i128);
            l.v385 = ((l.v504 as i64) as i128);
            l.v386 = ((l.v547 as i64) as i128);
            l.v387 = ((l.v524 as i64) as i128);
            l.v388 = ((l.v518 as i64) as i128);
            l.v389 = (l.v390.wrapping_add(4_i64));
            return Some(108);
        }
        110 => {
            l.v560 = (0_i64 as i128);
            l.v561 = (0_i64 as i128);
            l.v340 = ((l.v560 as i64) as i128);
            l.v341 = ((l.v544 as i64) as i128);
            l.v342 = (0_i64 as i128);
            l.v343 = (0_i64 as i128);
            l.v344 = (0_i64 as i128);
            l.v345 = ((l.v561 as i64) as i128);
            l.v346 = l.v5;
            l.v347 = l.v5;
            l.v348 = l.v222;
            l.v349 = (l.v361.wrapping_sub(l.v364));
            return Some(111);
        }
        111 => {
            l.v562 = l.v349;
            l.v127 = l.v348;
            l.v124 = l.v347;
            l.v563 = l.v346;
            l.v564 = ((l.v345 as i64) as i128);
            l.v565 = ((l.v344 as i64) as i128);
            l.v566 = ((l.v343 as i64) as i128);
            l.v567 = ((l.v342 as i64) as i128);
            l.v568 = ((l.v341 as i64) as i128);
            l.v569 = ((l.v340 as i64) as i128);
            l.v300 = (l.v313.wrapping_add(1_i64));
            l.v136 = (l.v336 as i32);
            l.v151 = (l.v339 as i32);
            l.v118 = ((l.v569 as i64) as i128);
            l.v119 = ((l.v568 as i64) as i128);
            l.v120 = ((l.v567 as i64) as i128);
            l.v121 = ((l.v566 as i64) as i128);
            l.v122 = ((l.v565 as i64) as i128);
            l.v123 = l.v562;
            return Some(112);
        }
        112 => {
            return Some(if true { 113 } else { 131 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v116 = l.v123;
            l.v125 = (l.v116.wrapping_add((l.v126 as i64)));
            return Some(if (l.v125 >= l.v127) { 115 } else { 117 });
        }
        115 => {
            return Some(137);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v128 = ((l.v122 as i64) as i128);
            l.v19 = ((l.v121 as i64) as i128);
            l.v129 = ((l.v120 as i64) as i128);
            l.v130 = ((l.v119 as i64) as i128);
            l.v64 = ((l.v118 as i64) as i128);
            l.v101 = (0_i64 as i128);
            // __asm_xorps(v128, v128);
            l.v131 = (0_i64 as i128);
            l.v132 = (0_i64 as i128);
            l.v134 = (0_i64 as i128);
            l.v135 = (0_i64 as i128);
            l.v137 = (0_i64 as i128);
            l.v139 = (0_i64 as i128);
            l.v140 = (0_i64 as i128);
            l.v141 = (0_i64 as i128);
            l.v142 = 0_i64;
            l.v115 = 0_i64;
            // *(int32_t *)(v115 + v143) = (int32_t)v142;
            l.v144 = (0_i64 as i128);
            l.v146 = (0_i64 as i128);
            l.v148 = (0_i64 as i128);
            l.v66 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            l.v52 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            l.v155 = (0_i64 as i128);
            l.v156 = (0_i64 as i128);
            l.v157 = (0_i64 as i128);
            l.v158 = (0_i64 as i128);
            l.v159 = (0_i64 as i128);
            l.v160 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v164 = (0_i64 as i128);
            l.v166 = (0_i64 as i128);
            l.v24 = (0_i64 as i128);
            l.v167 = (0_i64 as i128);
            l.v169 = (0_i64 as i32);
            l.v21 = ((l.v169 as i64) as u64);
            l.v170 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 118 } else { 124 });
        }
        118 => {
            l.v13 = ((l.v170 as i64) as i128);
            l.v11 = (0_i64 as i128);
            l.v22 = ((l.v170 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(10);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part3(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            return Some(16);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(130);
        }
        124 => {
            l.v171 = (0_i64 as i128);
            l.v13 = ((l.v171 as i64) as i128);
            l.v11 = (0_i64 as i128);
            l.v22 = ((l.v171 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(16);
        }
        126 => {
            return Some(129);
        }
        127 => {
            return Some(10);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(112);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v241 = (l.v114.wrapping_add(l.v299));
            l.v242 = (l.v143.wrapping_add(l.v299));
            l.v326 = ((l.v42 as i64) as i128);
            l.v324 = ((l.v82 as i64) as i128);
            l.v322 = ((l.v112 as i64) as i128);
            l.v352 = ((l.v111 as i64) as i128);
            l.v320 = ((l.v104 as i64) as i128);
            l.v318 = ((l.v107 as i64) as i128);
            l.v353 = ((l.v100 as i64) as i128);
            l.v316 = ((l.v102 as i64) as i128);
            l.v350 = ((l.v60 as i64) as i128);
            l.v351 = ((l.v98 as i64) as i128);
            l.v314 = ((l.v564 as i64) as i128);
            l.v312 = l.v300;
            l.v310 = l.v563;
            l.v309 = l.v242;
            l.v308 = l.v241;
            l.v306 = (l.v307.wrapping_sub(l.v124));
            l.v305 = (l.v124.wrapping_add((l.v126 as i64)));
            l.v303 = l.v124;
            l.v301 = l.v127;
            return Some(if (l.v300 == l.v124) { 133 } else { 135 });
        }
        133 => {
            l.v224 = (0_i64 as u64);
            l.v571 = (0_i64 as i128);
            l.v243 = (0_i64 as i32);
            l.v572 = (0_i64 as i128);
            l.v244 = (0_i64 as i32);
            // function_cd1970(v238, v127, v124);
            // function_cd1970(v239, v127, v124);
            l.v573 = (0_i64 as i128);
            l.v574 = (0_i64 as u32);
            l.v575 = (0_i64 as i128);
            l.v245 = (0_i64 as i32);
            // field: Material::pbr ([f32; 4] @ +80)
            l.v576 = (0_i64 as i32);
            l.v577 = (0_i64 as i128);
            l.v246 = (0_i64 as i32);
            // __asm_xorps(v577, v577);
            // __asm_movss_97(__asm_cvtsi2ss_111(v578 % 256));
            l.v579 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) as u32);
            l.v580 = (0_i64 as i128);
            l.v581 = (0_i64 as i128);
            // __asm_movaps_92(v581);
            // field: Material::extra ([f32; 4] @ +96)
            l.v247 = (0_i64 as i8);
            l.v582 = (0_i64 as i128);
            l.v248 = (0_i64 as i128);
            l.v249 = 0_i64;
            l.v250 = (0_i64 as i128);
            l.v251 = (l.v583 as i32);
            l.v252 = (0_i64 as i128);
            l.v253 = 0_i64;
            l.v254 = ((l.v582 as i64) as i128);
            l.v259 = ((l.v111 as i64) as i128);
            l.v260 = ((l.v573 as i64) as i128);
            l.v255 = (0_i64 as i128);
            l.v256 = ((l.v72 as i64) as i128);
            l.v257 = ((l.v564 as i64) as i128);
            l.v258 = ((l.v58 as i64) as i128);
            l.v227 = 0_i64;
            l.v231 = (l.v579 as i64);
            l.v234 = l.a2;
            l.v230 = (l.v574 as i64);
            l.v228 = l.v563;
            l.v221 = l.v124;
            return Some(212);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(105);
        }
        136 => {
            return Some(137);
        }
        137 => {
            panic!("index out of bounds");
            l.v232 = l.v299;
            l.v229 = l.v300;
            l.v233 = l.v125;
            l.v225 = l.v143;
            l.v226 = l.v114;
            l.v223 = l.v116;
            return Some(152);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            // __asm_movss(*(int32_t *)(a2 + 84));
            l.v585 = 0_i64;
            // sincosf(&v586, &v587);
            l.v588 = 0_i64;
            l.v589 = (0_i64 as i128);
            l.v590 = 0_i64;
            // function_13065e0(&v187, (int64_t)&g435, 7);
            return Some(if (l.v187 == 0_i64) { 142 } else { 143 });
        }
        142 => {
            l.v591 = ((l.v592 as i64) as i128);
            l.v593 = (0_i64 as i128);
            // __asm_movmskps(__asm_cmpltps(__asm_movaps(g297), v593));
            l.v594 = (0_i64 as i128);
            l.v595 = (0_i64 as i128);
            l.v596 = (0_i64 as i128);
            l.v597 = (0_i64 as i128);
            // __asm_cvttss2si(__asm_minss(__asm_movaps(v594), v597));
            l.v598 = (0_i64 as i128);
            l.v599 = (0_i64 as i128);
            // __asm_cvttss2si(v599);
            l.v600 = (0_i64 as i128);
            // __asm_cvttss2si(__asm_minss(v594, __asm_maxss(v600, __asm_addss(__asm_mulss(__asm_movhlps(v593, v593), v594), v596))));
            return Some(146);
        }
        143 => {
            return Some(if (l.v188 != 0_i64) { 144 } else { 145 });
        }
        144 => {
            // free((int64_t *)v188);
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v601 = (l.v585 as i128);
            l.v602 = (l.v588 as i128);
            l.v603 = (l.v590 as i128);
            l.v604 = 0_i64;
            l.v605 = ((l.v601 as i64) as i128);
            l.v606 = ((l.v602 as i64) as i128);
            l.v607 = ((l.v603 as i64) as i128);
            l.v186 = l.v604;
            l.v185 = l.v608;
            l.v270 = ((l.v601 as i64) as i128);
            l.v285 = ((l.v602 as i64) as i128);
            l.v287 = ((l.v603 as i64) as i128);
            l.v219 = l.v604;
            l.v220 = l.v608;
            return Some(if (0_i64 == 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(98);
        }
        148 => {
            return Some(151);
        }
        149 => {
            return Some(77);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v609 = l.v223;
            l.v610 = l.v226;
            l.v611 = l.v225;
            l.v612 = l.v233;
            l.v613 = l.v229;
            l.v614 = l.v232;
            panic!("index out of bounds");
            l.v615 = l.v614;
            l.v616 = 0_i64;
            l.v617 = l.v613;
            l.v618 = l.v609;
            return Some(154);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v619 = l.v618;
            l.v620 = l.v617;
            l.v621 = l.v616;
            l.v622 = l.v615;
            panic!("runtime panic");
            l.v624 = l.v623;
            l.v625 = l.v622;
            l.v626 = l.v621;
            l.v627 = l.v620;
            l.v628 = l.v619;
            return Some(156);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v629 = l.v628;
            l.v630 = l.v627;
            l.v631 = l.v624;
            l.v632 = l.v630;
            l.v633 = l.v629;
            return Some(if (l.v631 != 1_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(166);
        }
        158 => {
            return Some(165);
        }
        159 => {
            l.v640 = l.v626;
            l.v641 = l.v625;
            // function_182f040(v630, 0xbd2df0);
            // __writefsbyte(-3392, 0);
            l.v638 = l.v641;
            l.v639 = l.v640;
            l.v637 = l.v630;
            l.v635 = l.v5;
            l.v636 = l.v630;
            l.v634 = l.v629;
            return Some(if (0_i64 == 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part4(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(168);
        }
        161 => {
            return Some(164);
        }
        162 => {
            return Some(185);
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
            l.v642 = l.v633;
            l.v643 = l.v632;
            // function_225610(&g551);
            l.v10 = l.v643;
            l.v184 = l.v642;
            return Some(75);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v644 = l.v635;
            l.v645 = l.v637;
            // __writefsqword(-0x1180, -1);
            l.v646 = (l.v645.wrapping_add(8_i64));
            l.v647 = l.v646;
            l.v648 = l.v644;
            l.v650 = l.v649;
            return Some(if (0_i64 != -1_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(187);
        }
        170 => {
            return Some(184);
        }
        171 => {
            l.v662 = l.v638;
            // function_12f89c0(&v661);
            l.v663 = (0_i64 as i32);
            l.v660 = l.v662;
            l.v657 = l.v646;
            l.v656 = l.v644;
            l.v653 = l.v649;
            return Some(if ((l.v663 as i64) != 0_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(198);
        }
        173 => {
            return Some(183);
        }
        174 => {
            l.v664 = 0_i64;
            l.v658 = l.v646;
            l.v654 = l.v644;
            l.v651 = l.v649;
            return Some(if (l.v664 == 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(204);
        }
        176 => {
            return Some(182);
        }
        177 => {
            l.v665 = l.v639;
            l.v666 = 0_i64;
            l.v667 = 0_i64;
            l.v668 = l.v664;
            return Some(if (l.v667 == 0_i64) { 178 } else { 180 });
        }
        178 => {
            l.v669 = l.v668;
            panic!("allocation failed");
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v187 = l.v664;
            // memcpy: memcpy((int64_t *)v667, (int64_t *)v666, (int32_t)v664);
            l.v659 = l.v646;
            l.v655 = l.v644;
            l.v652 = l.v649;
            return Some(206);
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
            l.v670 = l.v634;
            l.v671 = l.v636;
            // function_1726d0(&g517);
            l.v632 = l.v671;
            l.v633 = l.v670;
            return Some(166);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v672 = l.v650;
            l.v673 = l.v648;
            l.v674 = l.v647;
            l.v675 = (0_i64 as i128);
            l.v676 = 0_i64;
            // function_bd3ac0();
            l.v678 = (0_i64 as i128);
            l.v680 = (0_i64 as i128);
            // __asm_movups_94(v681, v678);
            // __asm_movss_97(v680);
            l.v683 = (0_i64 as i128);
            l.v684 = (0_i64 as i128);
            // __asm_movups_94(v685, __asm_shufps(v683, v684, 76));
            // function_391930(&v661, &v686);
            return Some(188);
        }
        188 => {
            return Some(if ((l.v687 as i64) != 2_i64) { 189 } else { 190 });
        }
        189 => {
            // function_391930(&v661, &v686);
            return Some(188);
        }
        190 => {
            // function_bd3cc0(&v187);
            l.v688 = (0_i64 as i128);
            l.v689 = (0_i64 as i128);
            l.v690 = (0_i64 as i128);
            l.v692 = (0_i64 as i128);
            l.v693 = (0_i64 as i128);
            // __asm_addss(__asm_mulss(v693, v689), v692);
            l.v187 = 0_i64;
            l.v694 = (0_i64 as i128);
            // function_bd4850(v674, (int64_t *)&v176, v694);
            l.v695 = (0_i64 as i128);
            l.v696 = (0_i64 as i128);
            l.v697 = (0_i64 as i128);
            l.v698 = (0_i64 as i128);
            l.v699 = (0_i64 as i128);
            // __asm_addss(__asm_addss(v698, v699), v697);
            // function_bd4850(v674, (int64_t *)&v176, v697);
            // __writefsqword(-0x1180, __readfsqword(-0x1180) + 1);
            l.v700 = l.v673;
            l.v701 = l.v672;
            return Some(192);
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v702 = l.v701;
            l.v703 = l.v700;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v702 + 16) = v8;
            l.v704 = (0_i64 as i128);
            l.v705 = (0_i64 as i128);
            // __asm_movups_94(v705, v704);
            l.v706 = (l.v703 as i32);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int32_t *)(v702 + 24) = v706;
            // *(int32_t *)(v702 + 28) = v706;
            // field: Material::uv0 ([f32; 4] @ +32) | *(char *)(v702 + 32) = 0;
            // free(mem4);
            // free(mem3);
            return Some(if (l.v707 != 0_i64) { 193 } else { 194 });
        }
        193 => {
            // free((int64_t *)v237);
            return Some(194);
        }
        194 => {
            l.v708 = 0_i64;
            return Some(if (l.v183 != 0_i64) { 195 } else { 196 });
        }
        195 => {
            // free((int64_t *)v709);
            l.v708 = 0_i64;
            return Some(196);
        }
        196 => {
            l.result2 = l.v708;
            l._ret = l.result2;
            return None;
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v710 = l.v653;
            l.v711 = l.v656;
            l.v712 = l.v657;
            l.v713 = l.v660;
            // memcpy: memcpy(&v187, &v661, (int32_t)&g607);
            // function_bd2e00(v712);
            // memcpy: memcpy((int64_t *)v712, &v187, (int32_t)&g607);
            l.v714 = 0_i64;
            l.v647 = l.v712;
            l.v648 = l.v711;
            l.v650 = l.v710;
            l.v615 = l.v713;
            l.v616 = 0_i64;
            l.v617 = l.v712;
            l.v618 = 0_i64;
            return Some(if (l.v714 == -1_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(154);
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part5(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(203);
        }
        201 => {
            return Some(187);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v715 = l.v651;
            l.v716 = l.v654;
            l.v717 = l.v658;
            l.v187 = 0_i64;
            l.v659 = l.v717;
            l.v655 = l.v716;
            l.v652 = l.v715;
            return Some(206);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v718 = l.v652;
            l.v719 = l.v655;
            l.v720 = l.v659;
            l.v721 = 0_i64;
            l.v660 = 1_i64;
            l.v657 = l.v720;
            l.v656 = l.v719;
            l.v653 = l.v718;
            return Some(if (l.v721 != 0_i64) { 207 } else { 210 });
        }
        207 => {
            l.v723 = l.v722;
            l.v724 = l.v723;
            l.v725 = 0_i64;
            l.v726 = (l.v725.wrapping_sub(1_i64));
            // *v724 = v726;
            return Some(if (l.v726 == 0_i64) { 208 } else { 209 });
        }
        208 => {
            // function_15ef448(&v722);
            return Some(209);
        }
        209 => {
            l.v722 = l.v721;
            l.v660 = l.v723;
            l.v657 = l.v720;
            l.v656 = l.v719;
            l.v653 = l.v718;
            return Some(210);
        }
        210 => {
            return Some(198);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v727 = l.v221;
            l.v728 = l.v228;
            l.v729 = l.v230;
            l.v730 = l.v234;
            l.v731 = l.v231;
            l.v732 = l.v227;
            l.v733 = ((l.v258 as i64) as i128);
            l.v734 = ((l.v257 as i64) as i128);
            l.v735 = ((l.v256 as i64) as i128);
            l.v736 = ((l.v255 as i64) as i128);
            l.v737 = ((l.v260 as i64) as i128);
            l.v738 = ((l.v259 as i64) as i128);
            l.v739 = ((l.v254 as i64) as i128);
            // __asm_xorps(v739, v739);
            l.v740 = (0_i64 as i128);
            l.v741 = (l.v732.wrapping_add(1_i64));
            l.v742 = 0_i64;
            l.v743 = (0_i64 as i128);
            l.v744 = (0_i64 as i128);
            l.v745 = (0_i64 as i32);
            l.v746 = 0_i64;
            l.v747 = (0_i64 as i128);
            l.v748 = (0_i64 as i128);
            l.v749 = (0_i64 as i128);
            l.v750 = (0_i64 as i32);
            l.v751 = (0_i64 as i128);
            l.v752 = (0_i64 as i32);
            l.v753 = ((l.v743 as i64) as i128);
            l.v754 = ((l.v738 as i64) as i128);
            l.v755 = ((l.v737 as i64) as i128);
            l.v756 = ((l.v736 as i64) as i128);
            l.v757 = ((l.v735 as i64) as i128);
            l.v758 = ((l.v734 as i64) as i128);
            l.v759 = ((l.v733 as i64) as i128);
            l.v760 = l.v731;
            l.v761 = l.v730;
            l.v762 = l.v729;
            l.v763 = l.v727;
            l.v764 = 0_i64;
            return Some(214);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v765 = l.v764;
            l.v766 = l.v763;
            l.v767 = l.v762;
            l.v768 = l.v761;
            l.v769 = ((l.v759 as i64) as i128);
            l.v770 = ((l.v758 as i64) as i128);
            l.v771 = ((l.v757 as i64) as i128);
            l.v772 = ((l.v756 as i64) as i128);
            l.v773 = ((l.v755 as i64) as i128);
            l.v774 = ((l.v754 as i64) as i128);
            l.v775 = ((l.v753 as i64) as i128);
            return Some(if (l.v765 < 0_i64) { 215 } else { 217 });
        }
        215 => {
            l.v778 = (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v765.wrapping_rem(_d) } }) | 0_i64);
            // __asm_xorps(v775, v775);
            l.v779 = (0_i64 as i128);
            l.v776 = l.v778;
            l.v777 = (0_i64 as i128);
            return Some(220);
        }
        216 => {
            return Some(219);
        }
        217 => {
            l.v780 = l.v760;
            // __asm_xorps(v775, v775);
            l.v776 = l.v780;
            l.v777 = (0_i64 as i128);
            return Some(220);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v781 = ((l.v777 as i64) as i128);
            l.v782 = l.v776;
            // __asm_movaps_92(__asm_addss(v781, v772));
            l.v783 = 0_i64;
            l.v232 = l.v782;
            l.v229 = l.v767;
            l.v233 = l.v783;
            l.v225 = l.v242;
            l.v226 = l.v241;
            l.v223 = l.v765;
            return Some(if (l.v222 > l.v783) { 221 } else { 227 });
        }
        221 => {
            l.v784 = 0_i64;
            l.v790 = (0_i64 as i32);
            l.v791 = (0_i64 as i128);
            l.v792 = (0_i64 as i128);
            l.v793 = 0_i64;
            l.v794 = (0_i64 as i128);
            l.v785 = 0_i64;
            // function_1fa2180(v785, v794);
            l.v795 = (0_i64 as i128);
            return Some(if (l.v767 >= 2_i64) { 222 } else { 224 });
        }
        222 => {
            l.v796 = (0_i64 as i128);
            l.v797 = (0_i64 as i128);
            l.v787 = ((l.v795 as i64) as i128);
            l.v788 = ((l.v796 as i64) as i128);
            l.v789 = ((l.v797 as i64) as i128);
            l.v786 = (0_i64 as i128);
            return Some(230);
        }
        223 => {
            return Some(226);
        }
        224 => {
            l.v798 = (0_i64 as i128);
            l.v787 = ((l.v791 as i64) as i128);
            l.v788 = (0_i64 as i128);
            l.v789 = ((l.v795 as i64) as i128);
            l.v786 = ((l.v798 as i64) as i128);
            return Some(230);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(229);
        }
        227 => {
            return Some(152);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v799 = ((l.v786 as i64) as i128);
            l.v800 = ((l.v789 as i64) as i128);
            l.v801 = ((l.v788 as i64) as i128);
            l.v802 = ((l.v787 as i64) as i128);
            l.v803 = (0_i64 as i128);
            // __asm_ucomiss(v803, v801);
            l.v804 = (0_i64 as i128);
            l.v805 = (0_i64 as i128);
            l.v806 = (0_i64 as i128);
            l.v807 = (0_i64 as i128);
            l.v808 = ((l.v802 as i64) as i128);
            l.v809 = ((l.v803 as i64) as i128);
            l.v810 = ((l.v804 as i64) as i128);
            return Some(if (l.v767 >= 2_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(236);
        }
        232 => {
            return Some(235);
        }
        233 => {
            l.v811 = (0_i64 as i128);
            l.v812 = (0_i64 as i128);
            l.v813 = (0_i64 as i128);
            l.v814 = (0_i64 as i128);
            l.v815 = (0_i64 as i128);
            l.v816 = (0_i64 as i128);
            l.v808 = ((l.v814 as i64) as i128);
            l.v809 = (0_i64 as i128);
            l.v810 = ((l.v813 as i64) as i128);
            return Some(236);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v817 = ((l.v810 as i64) as i128);
            l.v818 = ((l.v809 as i64) as i128);
            l.v819 = ((l.v808 as i64) as i128);
            l.v820 = (0_i64 as i128);
            l.v821 = (0_i64 as i128);
            l.v822 = (0_i64 as i128);
            // __asm_xorps(v774, v774);
            l.v823 = (0_i64 as i128);
            l.v824 = (0_i64 as i128);
            l.v825 = (0_i64 as i128);
            l.v826 = (0_i64 as i128);
            l.v827 = (0_i64 as i128);
            // __asm_ucomiss(v799, v827);
            l.v828 = ((l.v818 as i64) as i128);
            l.v829 = ((l.v817 as i64) as i128);
            return Some(if (l.v767 >= 2_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(242);
        }
        238 => {
            return Some(241);
        }
        239 => {
            l.v830 = (0_i64 as i128);
            l.v831 = (0_i64 as i128);
            l.v832 = (0_i64 as i128);
            l.v833 = (0_i64 as i128);
            l.v834 = (0_i64 as i128);
            l.v828 = (0_i64 as i128);
            l.v829 = ((l.v833 as i64) as i128);
            return Some(242);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part6(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v835 = ((l.v829 as i64) as i128);
            l.v836 = ((l.v828 as i64) as i128);
            // __asm_ucomiss(__asm_movss(v245), v823);
            return Some(if (l.v767 >= 2_i64) { 243 } else { 249 });
        }
        243 => {
            return Some(if (l.v236 == 0_i64) { 244 } else { 246 });
        }
        244 => {
            l.v873 = (0_i64 as i128);
            l.v874 = (0_i64 as i128);
            l.v875 = (0_i64 as i32);
            // __asm_ucomiss(v799, __asm_movss(v875));
            l.v872 = (1_i64 != 0_i64);
            l.v863 = ((l.v874 as i64) as i128);
            l.v865 = ((l.v823 as i64) as i128);
            l.v867 = ((l.v873 as i64) as i128);
            l.v868 = ((l.v805 as i64) as i128);
            l.v870 = ((l.v800 as i64) as i128);
            l.v853 = ((l.v820 as i64) as i128);
            l.v855 = ((l.v806 as i64) as i128);
            l.v857 = ((l.v799 as i64) as i128);
            l.v859 = ((l.v836 as i64) as i128);
            l.v861 = ((l.v835 as i64) as i128);
            l.v841 = l.v782;
            l.v843 = l.v768;
            return Some(254);
        }
        245 => {
            return Some(248);
        }
        246 => {
            l.v876 = (0_i64 as i128);
            l.v844 = (0_i64 as i128);
            l.v877 = (0_i64 as i128);
            l.v878 = 0_i64;
            l.v879 = 0_i64;
            l.v880 = 0_i64;
            l.v881 = (0_i64 as i128);
            // __asm_movss(0x40c90fdb);
            // function_1fa21d0();
            l.v845 = (0_i64 as i128);
            l.v846 = (0_i64 as i128);
            l.v847 = (0_i64 as i128);
            l.v848 = (0_i64 as i128);
            l.v849 = (0_i64 as i128);
            l.v850 = (0_i64 as i128);
            l.v882 = (0_i64 as i128);
            l.v883 = (0_i64 as i128);
            l.v884 = (0_i64 as i128);
            l.v851 = (0_i64 as i128);
            l.v837 = (0_i64 != 0_i64);
            l.v871 = (1_i64 != 0_i64);
            l.v840 = 0_i64;
            return Some(264);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(251);
        }
        249 => {
            l.v885 = (0_i64 as i128);
            l.v886 = (0_i64 as i128);
            l.v887 = (0_i64 as i32);
            l.v888 = (0_i64 as i128);
            // __asm_ucomiss(v799, v888);
            l.v852 = ((l.v888 as i64) as i128);
            l.v862 = ((l.v886 as i64) as i128);
            l.v864 = ((l.v823 as i64) as i128);
            l.v866 = ((l.v885 as i64) as i128);
            l.v869 = ((l.v800 as i64) as i128);
            l.v854 = ((l.v806 as i64) as i128);
            l.v856 = ((l.v799 as i64) as i128);
            l.v858 = ((l.v836 as i64) as i128);
            l.v860 = ((l.v835 as i64) as i128);
            l.v839 = l.v782;
            l.v842 = l.v768;
            l.v838 = l.v766;
            return Some(252);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v889 = l.v838;
            l.v890 = l.v842;
            l.v891 = l.v839;
            l.v892 = ((l.v860 as i64) as i128);
            l.v893 = ((l.v858 as i64) as i128);
            l.v894 = ((l.v856 as i64) as i128);
            l.v895 = ((l.v854 as i64) as i128);
            l.v896 = ((l.v869 as i64) as i128);
            l.v897 = ((l.v866 as i64) as i128);
            l.v898 = ((l.v864 as i64) as i128);
            l.v899 = ((l.v862 as i64) as i128);
            l.v900 = ((l.v852 as i64) as i128);
            l.v901 = (0_i64 as i128);
            l.v902 = (0_i64 as i128);
            l.v903 = (0_i64 as i128);
            l.v904 = (0_i64 as i128);
            l.v905 = (0_i64 as i128);
            l.v906 = (0_i64 as i128);
            l.v907 = (0_i64 as i128);
            l.v908 = (0_i64 as i128);
            l.v909 = (0_i64 as i128);
            l.v910 = (0_i64 as i128);
            l.v911 = (0_i64 as i128);
            l.v912 = (0_i64 as i128);
            l.v913 = (0_i64 as i128);
            // __asm_ucomiss(__asm_movaps(v914), v894);
            l.v915 = (0_i64 != 0_i64);
            l.v916 = ((l.v911 as i64) as i128);
            l.v917 = ((l.v898 as i64) as i128);
            l.v918 = ((l.v913 as i64) as i128);
            l.v919 = ((l.v896 as i64) as i128);
            l.v920 = ((l.v895 as i64) as i128);
            l.v921 = ((l.v894 as i64) as i128);
            l.v922 = ((l.v909 as i64) as i128);
            l.v923 = ((l.v906 as i64) as i128);
            l.v924 = l.v891;
            l.v925 = l.v890;
            l.v926 = l.v889;
            return Some(274);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v1085 = l.v843;
            l.v1084 = l.v841;
            l.v1083 = ((l.v861 as i64) as i128);
            l.v1082 = ((l.v859 as i64) as i128);
            l.v1040 = ((l.v857 as i64) as i128);
            l.v1100 = ((l.v855 as i64) as i128);
            l.v1004 = ((l.v870 as i64) as i128);
            l.v1101 = ((l.v867 as i64) as i128);
            l.v1102 = ((l.v865 as i64) as i128);
            l.v1103 = ((l.v863 as i64) as i128);
            l.v1104 = ((l.v872 as i64) != 0_i64);
            l.v1105 = (0_i64 as i128);
            // __asm_ucomiss(__asm_movaps(v914), v1040);
            l.v915 = (1_i64 != 0_i64);
            l.v916 = ((l.v1103 as i64) as i128);
            l.v917 = ((l.v1102 as i64) as i128);
            l.v918 = ((l.v1105 as i64) as i128);
            l.v919 = ((l.v1004 as i64) as i128);
            l.v920 = ((l.v1100 as i64) as i128);
            l.v921 = ((l.v1040 as i64) as i128);
            l.v922 = ((l.v1082 as i64) as i128);
            l.v923 = ((l.v1083 as i64) as i128);
            l.v924 = l.v1084;
            l.v925 = l.v1085;
            l.v926 = l.v5;
            return Some(if ((l.v1104 as i64) != 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(274);
        }
        256 => {
            return Some(263);
        }
        257 => {
            l.v1106 = ((l.v853 as i64) as i128);
            l.v1026 = ((l.v868 as i64) as i128);
            // __asm_movaps_92(v1105);
            l.v1081 = 0_i64;
            l.v1107 = (0_i64 as i128);
            l.v1030 = (0_i64 as i128);
            l.v1042 = (0_i64 as i128);
            l.v1108 = (0_i64 as i128);
            l.v1024 = (0_i64 as i128);
            l.v1109 = (0_i64 as i128);
            l.v1110 = (0_i64 as i128);
            l.v1112 = (0_i64 as i128);
            l.v1113 = (0_i64 as i128);
            l.v1114 = (0_i64 as i128);
            l.v1006 = (0_i64 as i128);
            l.v1115 = (0_i64 as i128);
            l.v1005 = (0_i64 as u32);
            l.v1002 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 258 } else { 260 });
        }
        258 => {
            return Some(294);
        }
        259 => {
            return Some(262);
        }
        260 => {
            l.v1002 = (0_i64 as i128);
            return Some(294);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v1116 = l.v840;
            l.v1117 = ((l.v871 as i64) != 0_i64);
            l.v1118 = ((l.v837 as i64) != 0_i64);
            l.v1119 = 0_i64;
            l.v1120 = (0_i64 as i32);
            l.v1121 = (0_i64 as i128);
            l.v1122 = (0_i64 as i32);
            l.v1123 = (0_i64 as i128);
            // __asm_ucomiss(v1123, v1121);
            return Some(if (0_i64 != 0_i64) { 265 } else { 271 });
        }
        265 => {
            l.v1124 = (l.v1116.wrapping_add(1_i64));
            l.v1125 = ((l.v1119.wrapping_add(8_i64)) as u64);
            l.v837 = (0_i64 != 0_i64);
            l.v871 = (0_i64 != 0_i64);
            l.v840 = l.v1124;
            return Some(if ((l.v1125 as i64) == l.v249) { 266 } else { 268 });
        }
        266 => {
            l.v1126 = (0_i64 as i128);
            l.v1018 = (0_i64 != 0_i64);
            l.v1016 = (1_i64 != 0_i64);
            l.v1014 = (0_i64 as i128);
            l.v1012 = ((l.v1126 as i64) as i128);
            l.v1010 = (0_i64 as i128);
            l.v1008 = l.v1124;
            return Some(300);
        }
        267 => {
            return Some(270);
        }
        268 => {
            return Some(264);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(273);
        }
        271 => {
            // __asm_ucomiss(v851, v1121);
            // __asm_ucomiss(v1123, v851);
            l.v1127 = (0_i64 as i128);
            l.v1128 = (0_i64 as i128);
            l.v1129 = (0_i64 as i128);
            l.v1130 = (0_i64 as i128);
            // __asm_ucomiss(v848, __asm_minss(v1130, v1129));
            l.v1131 = (0_i64 as i128);
            l.v1132 = (0_i64 as i128);
            l.v1018 = (0_i64 != 0_i64);
            l.v1016 = (0_i64 != 0_i64);
            l.v1014 = (0_i64 as i128);
            l.v1012 = ((l.v1132 as i64) as i128);
            l.v1010 = ((l.v1131 as i64) as i128);
            l.v1008 = l.v1116;
            return Some(300);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v927 = l.v926;
            l.v928 = l.v925;
            l.v929 = l.v924;
            l.v930 = ((l.v923 as i64) as i128);
            l.v931 = ((l.v922 as i64) as i128);
            l.v932 = ((l.v921 as i64) as i128);
            l.v933 = ((l.v920 as i64) as i128);
            l.v934 = ((l.v919 as i64) as i128);
            l.v935 = ((l.v918 as i64) as i128);
            l.v936 = ((l.v917 as i64) as i128);
            l.v937 = ((l.v916 as i64) as i128);
            l.v938 = ((l.v915 as i64) != 0_i64);
            l.v939 = (0_i64 as i128);
            l.v940 = (0_i64 as i128);
            l.v941 = (0_i64 as i128);
            l.v942 = (0_i64 as i128);
            // __asm_ucomiss(v932, v942);
            l.v943 = ((l.v941 as i64) as i128);
            l.v944 = ((l.v935 as i64) as i128);
            l.v945 = ((l.v931 as i64) as i128);
            l.v946 = ((l.v930 as i64) as i128);
            return Some(if ((l.v938 as i64) != 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(280);
        }
        276 => {
            return Some(279);
        }
        277 => {
            l.v947 = (0_i64 as i128);
            l.v948 = (0_i64 as i128);
            l.v949 = (0_i64 as i128);
            l.v950 = (0_i64 as i128);
            l.v951 = (0_i64 as i128);
            l.v952 = (0_i64 as i128);
            l.v953 = (0_i64 as i128);
            l.v954 = (0_i64 as i128);
            l.v955 = (0_i64 as i128);
            l.v956 = (0_i64 as i128);
            l.v957 = (0_i64 as i128);
            l.v943 = ((l.v952 as i64) as i128);
            l.v944 = (0_i64 as i128);
            l.v945 = ((l.v956 as i64) as i128);
            l.v946 = ((l.v953 as i64) as i128);
            return Some(280);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part7(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            l.v958 = ((l.v946 as i64) as i128);
            l.v959 = ((l.v945 as i64) as i128);
            l.v960 = ((l.v944 as i64) as i128);
            l.v961 = ((l.v943 as i64) as i128);
            l.v962 = (0_i64 as i128);
            return Some(if ((l.v247 as i64) != 0_i64) { 281 } else { 291 });
        }
        281 => {
            // __asm_ucomiss(v958, v932);
            l.v974 = 0_i64;
            l.v975 = (l.v974 | 3_i64);
            return Some(if (l.v975 > (l.v224 as i64)) { 282 } else { 284 });
        }
        282 => {
            // function_172550(v974, v975, v224, (char (**)[31])&g533);
            l.v658 = l.v767;
            l.v654 = l.v783;
            l.v651 = l.v975;
            return Some(204);
        }
        283 => {
            return Some(290);
        }
        284 => {
            l.v976 = 0_i64;
            l.v977 = (0_i64 as i128);
            l.v978 = 0_i64;
            l.v979 = 0_i64;
            // function_1fa2330(v977);
            l.v980 = (0_i64 as i128);
            l.v981 = (0_i64 as i128);
            l.v982 = (0_i64 as i32);
            l.v983 = (0_i64 as i128);
            // function_1fa2330(v983);
            l.v984 = (0_i64 as i128);
            l.v985 = (0_i64 as i128);
            l.v986 = (0_i64 as i32);
            l.v987 = (0_i64 as i128);
            // function_1fa2330(v987);
            l.v988 = (0_i64 as i128);
            l.v989 = (0_i64 as i128);
            l.v990 = (0_i64 as i128);
            l.v991 = (0_i64 as i32);
            l.v992 = (l.v974.wrapping_add(l.v253));
            // *(char *)v992 = (char)v982;
            // *(char *)(v992 + 1) = (char)v986;
            // *(char *)(v992 + 2) = (char)v991;
            return Some(if ((l.nmemb as i64) > l.v975) { 285 } else { 287 });
        }
        285 => {
            l.v993 = (0_i64 as i128);
            // function_1fa2330(v993);
            l.v994 = (0_i64 as i128);
            l.v995 = (0_i64 as i128);
            l.v996 = (0_i64 as i32);
            // *(char *)(v975 + v253) = (char)v996;
            l.v970 = ((l.v995 as i64) as i128);
            l.v972 = (0_i64 as i128);
            l.v971 = (0_i64 as i128);
            l.v968 = l.v253;
            l.v966 = l.v785;
            l.v963 = l.v5;
            return Some(308);
        }
        286 => {
            return Some(289);
        }
        287 => {
            panic!("index out of bounds");
            l.v973 = (0_i64 as i8);
            l.v967 = l.v253;
            l.v969 = 0_i64;
            l.v965 = l.v253;
            l.v964 = l.v974;
            return Some(318);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(293);
        }
        291 => {
            l.v997 = (0_i64 as i128);
            l.v998 = (0_i64 as i128);
            l.v999 = (0_i64 as i128);
            l.v1000 = (0_i64 as i128);
            // __asm_ucomiss(v932, v1000);
            // __asm_ucomiss(v958, v932);
            l.v970 = ((l.v1000 as i64) as i128);
            l.v972 = ((l.v934 as i64) as i128);
            l.v971 = ((l.v933 as i64) as i128);
            l.v968 = l.v929;
            l.v966 = l.v767;
            l.v963 = l.v927;
            return Some(308);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v1001 = ((l.v1002 as i64) as i128);
            l.v1003 = (0_i64 as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v1005 as i64).wrapping_rem(_d) } }) != 0_i64) { 295 } else { 297 });
        }
        295 => {
            return Some(306);
        }
        296 => {
            return Some(299);
        }
        297 => {
            l.v1003 = (0_i64 as i128);
            return Some(306);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v1007 = l.v1008;
            l.v1009 = ((l.v1010 as i64) as i128);
            l.v1011 = ((l.v1012 as i64) as i128);
            l.v1013 = ((l.v1014 as i64) as i128);
            l.v1015 = ((l.v1016 as i64) != 0_i64);
            l.v1017 = ((l.v1018 as i64) != 0_i64);
            l.v1019 = (0_i64 as i128);
            l.v1020 = (0_i64 as i32);
            l.v1021 = (0_i64 as i128);
            // __asm_ucomiss(v848, v1021);
            l.v852 = ((l.v1021 as i64) as i128);
            l.v862 = ((l.v1013 as i64) as i128);
            l.v864 = ((l.v845 as i64) as i128);
            l.v866 = ((l.v1011 as i64) as i128);
            l.v869 = ((l.v850 as i64) as i128);
            l.v854 = ((l.v849 as i64) as i128);
            l.v856 = ((l.v848 as i64) as i128);
            l.v858 = ((l.v847 as i64) as i128);
            l.v860 = ((l.v846 as i64) as i128);
            l.v839 = l.v1007;
            l.v842 = l.v249;
            l.v838 = l.v5;
            l.v872 = ((l.v1015 as i64) != 0_i64);
            l.v863 = ((l.v1013 as i64) as i128);
            l.v865 = ((l.v845 as i64) as i128);
            l.v867 = ((l.v1011 as i64) as i128);
            l.v868 = ((l.v1009 as i64) as i128);
            l.v870 = ((l.v850 as i64) as i128);
            l.v853 = ((l.v1019 as i64) as i128);
            l.v855 = ((l.v849 as i64) as i128);
            l.v857 = ((l.v848 as i64) as i128);
            l.v859 = ((l.v847 as i64) as i128);
            l.v861 = ((l.v846 as i64) as i128);
            l.v841 = l.v1007;
            l.v843 = l.v249;
            return Some(if ((l.v1017 as i64) != 0_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(252);
        }
        302 => {
            return Some(305);
        }
        303 => {
            return Some(254);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            l.v1022 = ((l.v1003 as i64) as i128);
            l.v1023 = (0_i64 as i128);
            l.v1025 = (0_i64 as i128);
            l.v1027 = (0_i64 as i128);
            l.v1028 = (0_i64 as i128);
            l.v1029 = (0_i64 as i128);
            l.v1031 = (0_i64 as i128);
            l.v1032 = (0_i64 as i128);
            l.v1033 = (0_i64 as i128);
            l.v1034 = (0_i64 as i128);
            l.v1035 = (0_i64 as i128);
            l.v1036 = (0_i64 as i128);
            l.v1037 = (0_i64 as i128);
            l.v1038 = (0_i64 as i128);
            l.v1039 = (0_i64 as i128);
            l.v1041 = (0_i64 as i128);
            l.v1043 = (0_i64 as i128);
            l.v1044 = (0_i64 as i128);
            l.v1045 = (0_i64 as i128);
            l.v1046 = (0_i64 as i128);
            l.v1047 = (0_i64 as i128);
            l.v1048 = (0_i64 as i128);
            l.v1049 = (0_i64 as i128);
            l.v1050 = (0_i64 as i128);
            l.v1051 = (0_i64 as i128);
            l.v1052 = (0_i64 as i128);
            l.v1053 = (0_i64 as i128);
            l.v1054 = (0_i64 as i128);
            l.v1055 = (0_i64 as i128);
            l.v1056 = (0_i64 as i128);
            l.v1057 = (0_i64 as i128);
            l.v1058 = (0_i64 as i128);
            l.v1059 = (0_i64 as i128);
            l.v1060 = (0_i64 as i128);
            l.v1061 = (0_i64 as i128);
            l.v1062 = (0_i64 as i128);
            l.v1063 = (0_i64 as i128);
            // __asm_xorps(v1055, v1055);
            l.v1064 = (0_i64 as i128);
            // __asm_xorps(v1035, v1035);
            l.v1065 = (0_i64 as i128);
            l.v1066 = (0_i64 as i128);
            // __asm_ucomiss(v1029, v1040);
            // __asm_ucomiss(v1046, v1040);
            // __asm_ucomiss(v1063, v1040);
            l.v1067 = (0_i64 as i128);
            l.v1068 = (0_i64 as i128);
            l.v1069 = (0_i64 as i128);
            l.v1070 = (0_i64 as i128);
            l.v1071 = (0_i64 as i128);
            l.v1072 = (0_i64 as i128);
            l.v1073 = (0_i64 as i128);
            l.v1074 = (0_i64 as i128);
            l.v1075 = (0_i64 as i128);
            l.v1076 = (0_i64 as i128);
            l.v1077 = (0_i64 as i128);
            l.v1078 = (0_i64 as i128);
            l.v1079 = (0_i64 as i128);
            l.v1080 = (0_i64 as i128);
            // __asm_ucomiss(v1040, __asm_minss(v1080, v1079));
            l.v915 = (1_i64 != 0_i64);
            l.v916 = ((l.v1079 as i64) as i128);
            l.v917 = (0_i64 as i128);
            l.v918 = ((l.v1075 as i64) as i128);
            l.v919 = ((l.v1004 as i64) as i128);
            l.v920 = ((l.v1077 as i64) as i128);
            l.v921 = ((l.v1040 as i64) as i128);
            l.v922 = ((l.v1082 as i64) as i128);
            l.v923 = ((l.v1083 as i64) as i128);
            l.v924 = l.v1084;
            l.v925 = l.v1085;
            l.v926 = l.v5;
            return Some(274);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v1086 = l.v963;
            l.v1087 = l.v966;
            l.v1088 = l.v968;
            l.v1089 = ((l.v971 as i64) as i128);
            l.v1090 = ((l.v972 as i64) as i128);
            l.v1091 = ((l.v970 as i64) as i128);
            l.v1092 = (l.v765.wrapping_add(1_i64));
            l.v753 = ((l.v1091 as i64) as i128);
            l.v754 = ((l.v936 as i64) as i128);
            l.v755 = ((l.v1090 as i64) as i128);
            l.v756 = ((l.v1089 as i64) as i128);
            l.v757 = ((l.v932 as i64) as i128);
            l.v758 = ((l.v959 as i64) as i128);
            l.v759 = ((l.v958 as i64) as i128);
            l.v760 = l.v1088;
            l.v761 = l.v928;
            l.v762 = l.v1087;
            l.v763 = l.v1086;
            l.v764 = l.v1092;
            return Some(if (l.v1092 == l.v1086) { 309 } else { 315 });
        }
        309 => {
            l.v254 = ((l.v1091 as i64) as i128);
            l.v259 = ((l.v936 as i64) as i128);
            l.v260 = ((l.v1090 as i64) as i128);
            l.v255 = ((l.v1089 as i64) as i128);
            l.v256 = ((l.v932 as i64) as i128);
            l.v257 = ((l.v959 as i64) as i128);
            l.v258 = ((l.v958 as i64) as i128);
            l.v227 = l.v742;
            l.v231 = l.v1088;
            l.v234 = l.v928;
            l.v230 = l.v1087;
            l.v228 = l.v5;
            l.v221 = l.v1086;
            l.v973 = (1_i64 as i8);
            l.v967 = l.v1088;
            l.v969 = l.v928;
            l.v965 = l.v5;
            l.v964 = l.v1086;
            return Some(if ((l.v175 as i64) == l.v741) { 310 } else { 312 });
        }
        310 => {
            return Some(318);
        }
        311 => {
            return Some(314);
        }
        312 => {
            return Some(212);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(317);
        }
        315 => {
            return Some(214);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v1093 = l.v965;
            l.v1094 = ((l.v973 as i64) as i8);
            // __asm_ucomiss_99(__asm_movaps(v149), 0x40800000);
            l.v700 = l.v1093;
            l.v701 = l.v649;
            return Some(if (0_i64 != 0_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(192);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0xccf680 | source=crates/kr-render/src/canvas_text.rs:573 | blocks=320..332
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_ccf680_part8(l: &mut LocalsCCF680, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(331);
        }
        321 => {
            l.v1095 = l.v964;
            l.v1096 = l.v969;
            l.v1097 = l.v967;
            l.v1098 = 0_i64;
            // unsigned char v1099 = __readfsbyte(-3392);
            l.v624 = 0_i64;
            l.v625 = l.v1097;
            l.v626 = l.v1096;
            l.v627 = l.v1098;
            l.v628 = l.v1095;
            return Some(if (0_i64 != 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(156);
        }
        323 => {
            return Some(330);
        }
        324 => {
            l.v638 = l.v1097;
            l.v639 = l.v1096;
            l.v637 = l.v1098;
            l.v635 = l.v1093;
            l.v636 = l.v1098;
            l.v634 = l.v1095;
            return Some(if (0_i64 != 0_i64) { 325 } else { 327 });
        }
        325 => {
            return Some(185);
        }
        326 => {
            return Some(329);
        }
        327 => {
            return Some(168);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xccf680 | size=8935B | source=crates/kr-render/src/canvas_text.rs:573
// attributed_module=kr_render::canvas_text | attr_crate=kr-render | attr_source=crates/kr-render/src/canvas_text.rs:529 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_ccf680(a1: i64, a2: i64) -> i64 {
    let mut l = LocalsCCF680 {
        a1,
        a2,
        mem: 0_i64,
        mem2: Vec::new(),
        mem3: 0_i64,
        mem4: 0_i64,
        mem5: Vec::new(),
        nmemb: 0_u32,
        nmemb2: 0_i32,
        result: 0_i64,
        result2: 0_i64,
        size: 0_i64,
        size2: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v1000: 0_i128,
        v1001: 0_i128,
        v1002: 0_i128,
        v1003: 0_i128,
        v1004: 0_i128,
        v1005: 0_u32,
        v1006: 0_i128,
        v1007: 0_i64,
        v1008: 0_i64,
        v1009: 0_i128,
        v101: 0_i128,
        v1010: 0_i128,
        v1011: 0_i128,
        v1012: 0_i128,
        v1013: 0_i128,
        v1014: 0_i128,
        v1015: false,
        v1016: false,
        v1017: false,
        v1018: false,
        v1019: 0_i128,
        v102: 0_i128,
        v1020: 0_i32,
        v1021: 0_i128,
        v1022: 0_i128,
        v1023: 0_i128,
        v1024: 0_i128,
        v1025: 0_i128,
        v1026: 0_i128,
        v1027: 0_i128,
        v1028: 0_i128,
        v1029: 0_i128,
        v103: 0_i128,
        v1030: 0_i128,
        v1031: 0_i128,
        v1032: 0_i128,
        v1033: 0_i128,
        v1034: 0_i128,
        v1035: 0_i128,
        v1036: 0_i128,
        v1037: 0_i128,
        v1038: 0_i128,
        v1039: 0_i128,
        v104: 0_i128,
        v1040: 0_i128,
        v1041: 0_i128,
        v1042: 0_i128,
        v1043: 0_i128,
        v1044: 0_i128,
        v1045: 0_i128,
        v1046: 0_i128,
        v1047: 0_i128,
        v1048: 0_i128,
        v1049: 0_i128,
        v105: 0_i128,
        v1050: 0_i128,
        v1051: 0_i128,
        v1052: 0_i128,
        v1053: 0_i128,
        v1054: 0_i128,
        v1055: 0_i128,
        v1056: 0_i128,
        v1057: 0_i128,
        v1058: 0_i128,
        v1059: 0_i128,
        v106: 0_i128,
        v1060: 0_i128,
        v1061: 0_i128,
        v1062: 0_i128,
        v1063: 0_i128,
        v1064: 0_i128,
        v1065: 0_i128,
        v1066: 0_i128,
        v1067: 0_i128,
        v1068: 0_i128,
        v1069: 0_i128,
        v107: 0_i128,
        v1070: 0_i128,
        v1071: 0_i128,
        v1072: 0_i128,
        v1073: 0_i128,
        v1074: 0_i128,
        v1075: 0_i128,
        v1076: 0_i128,
        v1077: 0_i128,
        v1078: 0_i128,
        v1079: 0_i128,
        v108: 0_i128,
        v1080: 0_i128,
        v1081: 0_i64,
        v1082: 0_i128,
        v1083: 0_i128,
        v1084: 0_i64,
        v1085: 0_i64,
        v1086: 0_i64,
        v1087: 0_i64,
        v1088: 0_i64,
        v1089: 0_i128,
        v109: 0_i128,
        v1090: 0_i128,
        v1091: 0_i128,
        v1092: 0_i64,
        v1093: 0_i64,
        v1094: 0_i8,
        v1095: 0_i64,
        v1096: 0_i64,
        v1097: 0_i64,
        v1098: 0_i64,
        v11: 0_i128,
        v110: 0_i128,
        v1100: 0_i128,
        v1101: 0_i128,
        v1102: 0_i128,
        v1103: 0_i128,
        v1104: false,
        v1105: 0_i128,
        v1106: 0_i128,
        v1107: 0_i128,
        v1108: 0_i128,
        v1109: 0_i128,
        v111: 0_i128,
        v1110: 0_i128,
        v1111: 0_i128,
        v1112: 0_i128,
        v1113: 0_i128,
        v1114: 0_i128,
        v1115: 0_i128,
        v1116: 0_i64,
        v1117: false,
        v1118: false,
        v1119: 0_i64,
        v112: 0_i128,
        v1120: 0_i32,
        v1121: 0_i128,
        v1122: 0_i32,
        v1123: 0_i128,
        v1124: 0_i64,
        v1125: 0_u64,
        v1126: 0_i128,
        v1127: 0_i128,
        v1128: 0_i128,
        v1129: 0_i128,
        v113: 0_i64,
        v1130: 0_i128,
        v1131: 0_i128,
        v1132: 0_i128,
        v1133: 0_i128,
        v1134: 0_i128,
        v1135: 0_i128,
        v1136: 0_i128,
        v1137: 0_i128,
        v1138: 0_i64,
        v1139: 0_i64,
        v114: 0_i64,
        v1140: 0_i128,
        v1141: 0_i128,
        v1142: 0_i32,
        v1143: 0_i128,
        v1144: 0_i128,
        v1145: 0_i128,
        v1146: 0_i128,
        v1147: 0_i128,
        v1148: 0_i128,
        v1149: 0_i64,
        v115: 0_i64,
        v1150: 0_i64,
        v1151: 0_i64,
        v1152: 0_i128,
        v1153: 0_i64,
        v1154: 0_i64,
        v1155: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i128,
        v119: 0_i128,
        v12: 0_i128,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i128,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i32,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i32,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i128,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i32,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i128,
        v150: 0_i128,
        v151: 0_i32,
        v152: 0_i32,
        v153: 0_i32,
        v154: 0_i32,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i128,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i128,
        v169: 0_i32,
        v17: 0_i128,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i32,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i64,
        v18: 0_i128,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i128,
        v190: 0_i128,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i32,
        v198: 0_i128,
        v199: 0_i128,
        v2: 0_i128,
        v20: 0_i128,
        v200: 0_i128,
        v201: 0_i128,
        v202: 0_i128,
        v203: 0_u32,
        v204: 0_i128,
        v205: 0_i32,
        v206: 0_i128,
        v207: 0_i128,
        v208: 0_i32,
        v209: 0_i128,
        v21: 0_u64,
        v210: 0_i128,
        v211: 0_i32,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i128,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i128,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i128,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i128,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i128,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i32,
        v244: 0_i32,
        v245: 0_i32,
        v246: 0_i32,
        v247: 0_i8,
        v248: 0_i128,
        v249: 0_i64,
        v25: 0_i128,
        v250: 0_i128,
        v251: 0_i32,
        v252: 0_i128,
        v253: 0_i64,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i128,
        v257: 0_i128,
        v258: 0_i128,
        v259: 0_i128,
        v26: 0_i128,
        v260: 0_i128,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_i128,
        v265: 0_i128,
        v266: 0_i128,
        v267: 0_i128,
        v268: 0_i128,
        v269: 0_i128,
        v27: 0_i128,
        v270: 0_i128,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0_i128,
        v274: 0_i128,
        v275: 0_i128,
        v276: 0_i128,
        v277: 0_i128,
        v278: 0_i128,
        v279: 0_i128,
        v28: 0_i128,
        v280: 0_i128,
        v281: 0_i128,
        v282: 0_i128,
        v283: 0_i128,
        v284: 0_i128,
        v285: 0_i128,
        v286: 0_i128,
        v287: 0_i128,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_i128,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0_i128,
        v296: 0_i128,
        v297: 0_i128,
        v298: 0_i128,
        v299: 0_i64,
        v3: 0_i128,
        v30: 0_i128,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_u64,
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
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i128,
        v315: 0_i128,
        v316: 0_i128,
        v317: 0_i128,
        v318: 0_i128,
        v319: 0_i128,
        v32: 0_i128,
        v320: 0_i128,
        v321: 0_i128,
        v322: 0_i128,
        v323: 0_i128,
        v324: 0_i128,
        v325: 0_i128,
        v326: 0_i128,
        v327: 0_i128,
        v328: 0_u64,
        v329: 0_i64,
        v33: 0_i128,
        v330: 0_u64,
        v331: 0_u64,
        v332: 0_u64,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i64,
        v337: 0_i128,
        v338: 0_i32,
        v339: 0_i64,
        v34: 0_i128,
        v340: 0_i128,
        v341: 0_i128,
        v342: 0_i128,
        v343: 0_i128,
        v344: 0_i128,
        v345: 0_i128,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i128,
        v350: 0_i128,
        v351: 0_i128,
        v352: 0_i128,
        v353: 0_i128,
        v354: 0_i128,
        v355: 0_i128,
        v356: 0_i128,
        v357: 0_i128,
        v358: 0_i64,
        v359: 0_u64,
        v36: 0_i128,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_u32,
        v363: 0_u32,
        v364: 0_i64,
        v365: 0_i128,
        v366: 0_i128,
        v367: 0_i128,
        v368: 0_i128,
        v369: 0_i128,
        v37: 0_i128,
        v370: 0_i128,
        v371: 0_i128,
        v372: 0_i128,
        v373: 0_i128,
        v374: 0_i64,
        v375: 0_i128,
        v376: 0_i128,
        v377: 0_i128,
        v378: 0_i128,
        v379: 0_i128,
        v38: 0_i128,
        v380: 0_i128,
        v381: 0_i128,
        v382: 0_i128,
        v383: 0_i128,
        v384: 0_i128,
        v385: 0_i128,
        v386: 0_i128,
        v387: 0_i128,
        v388: 0_i128,
        v389: 0_i64,
        v39: 0_i128,
        v390: 0_i64,
        v391: 0_i128,
        v392: 0_i128,
        v393: 0_i128,
        v394: 0_i128,
        v395: 0_i128,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0_i128,
        v399: 0_i128,
        v4: 0_u32,
        v40: 0_i128,
        v400: 0_i128,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i128,
        v406: 0_i128,
        v407: 0_i128,
        v408: 0_i64,
        v409: 0_i128,
        v41: 0_i128,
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
        v42: 0_i128,
        v420: 0_i128,
        v421: 0_i128,
        v422: 0_i128,
        v423: 0_i128,
        v424: 0_i128,
        v425: 0_i128,
        v426: 0_i128,
        v427: 0_i128,
        v428: 0_i128,
        v429: 0_i128,
        v43: 0_i128,
        v430: 0_i128,
        v431: 0_i128,
        v432: 0_i128,
        v433: 0_i128,
        v434: 0_i128,
        v435: 0_i128,
        v436: 0_i128,
        v437: 0_i128,
        v438: 0_i128,
        v439: 0_i128,
        v44: 0_i128,
        v440: 0_i128,
        v441: 0_i128,
        v442: 0_i128,
        v443: 0_i128,
        v444: 0_i128,
        v445: 0_i128,
        v446: 0_i128,
        v447: 0_i128,
        v448: 0_i128,
        v449: 0_i128,
        v45: 0_i128,
        v450: 0_i128,
        v451: 0_i128,
        v452: 0_i128,
        v453: 0_i64,
        v454: 0_i128,
        v455: 0_i128,
        v456: 0_i128,
        v457: 0_i128,
        v458: 0_i128,
        v459: 0_i128,
        v46: 0_i128,
        v460: 0_i128,
        v461: 0_i128,
        v462: 0_i128,
        v463: 0_i128,
        v464: 0_i128,
        v465: 0_i128,
        v466: 0_i128,
        v467: 0_i128,
        v468: 0_i128,
        v469: 0_i128,
        v47: 0_i128,
        v470: 0_i128,
        v471: 0_i128,
        v472: 0_i128,
        v473: 0_i128,
        v474: 0_i128,
        v475: 0_i128,
        v476: 0_i128,
        v477: 0_i128,
        v478: 0_i128,
        v479: 0_i128,
        v48: 0_i128,
        v480: 0_i128,
        v481: 0_i128,
        v482: 0_i128,
        v483: 0_i128,
        v484: 0_i128,
        v485: 0_i128,
        v486: 0_i128,
        v487: 0_i128,
        v488: 0_i128,
        v489: 0_i128,
        v49: 0_i128,
        v490: 0_i128,
        v491: 0_i128,
        v492: 0_i128,
        v493: 0_i128,
        v494: 0_i128,
        v495: 0_i128,
        v496: 0_i128,
        v497: 0_i128,
        v498: 0_i128,
        v499: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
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
        v51: 0_i128,
        v510: 0_i128,
        v511: 0_i128,
        v512: 0_i128,
        v513: 0_i128,
        v514: 0_i128,
        v515: 0_i128,
        v516: 0_i128,
        v517: 0_i128,
        v518: 0_i128,
        v519: 0_i128,
        v52: 0_i128,
        v520: 0_i128,
        v521: 0_i128,
        v522: 0_i128,
        v523: 0_i128,
        v524: 0_i128,
        v525: 0_i128,
        v526: 0_i128,
        v527: 0_i128,
        v528: 0_i128,
        v529: 0_i128,
        v53: 0_i128,
        v530: 0_i128,
        v531: 0_i128,
        v532: 0_i128,
        v533: 0_i128,
        v534: 0_i128,
        v535: 0_i128,
        v536: 0_i128,
        v537: 0_i128,
        v538: 0_i128,
        v539: 0_i128,
        v54: 0_i128,
        v540: 0_i128,
        v541: 0_i128,
        v542: 0_i128,
        v543: 0_i128,
        v544: 0_i128,
        v545: 0_i128,
        v546: 0_i128,
        v547: 0_i128,
        v548: 0_i128,
        v549: 0_i128,
        v55: 0_i128,
        v550: 0_i128,
        v551: 0_i128,
        v552: 0_i128,
        v553: 0_i128,
        v554: 0_i128,
        v555: 0_i128,
        v556: 0_i128,
        v557: 0_i128,
        v558: 0_i128,
        v559: 0_i128,
        v56: 0_i128,
        v560: 0_i128,
        v561: 0_i128,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i128,
        v565: 0_i128,
        v566: 0_i128,
        v567: 0_i128,
        v568: 0_i128,
        v569: 0_i128,
        v57: 0_i128,
        v570: 0_i64,
        v571: 0_i128,
        v572: 0_i128,
        v573: 0_i128,
        v574: 0_u32,
        v575: 0_i128,
        v576: 0_i32,
        v577: 0_i128,
        v578: 0_u32,
        v579: 0_u32,
        v58: 0_i128,
        v580: 0_i128,
        v581: 0_i128,
        v582: 0_i128,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i128,
        v59: 0_i128,
        v590: 0_i64,
        v591: 0_i128,
        v592: 0_i128,
        v593: 0_i128,
        v594: 0_i128,
        v595: 0_i128,
        v596: 0_i128,
        v597: 0_i128,
        v598: 0_i128,
        v599: 0_i128,
        v6: 0_i64,
        v60: 0_i128,
        v600: 0_i128,
        v601: 0_i128,
        v602: 0_i128,
        v603: 0_i128,
        v604: 0_i64,
        v605: 0_i128,
        v606: 0_i128,
        v607: 0_i128,
        v608: 0_i64,
        v609: 0_i64,
        v61: 0_i128,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_i128,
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
        v63: 0_i128,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i128,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i128,
        v650: 0_i64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i64,
        v656: 0_i64,
        v657: 0_i64,
        v658: 0_i64,
        v659: 0_i64,
        v66: 0_i128,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i32,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i128,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i128,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i128,
        v679: 0_i32,
        v68: 0_i128,
        v680: 0_i128,
        v681: 0_i128,
        v682: 0_i128,
        v683: 0_i128,
        v684: 0_i128,
        v685: 0_i128,
        v686: 0_i32,
        v687: 0_i8,
        v688: 0_i128,
        v689: 0_i128,
        v69: 0_i128,
        v690: 0_i128,
        v691: 0_i128,
        v692: 0_i128,
        v693: 0_i128,
        v694: 0_i128,
        v695: 0_i128,
        v696: 0_i128,
        v697: 0_i128,
        v698: 0_i128,
        v699: 0_i128,
        v7: 0_i64,
        v70: 0_i128,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i64,
        v704: 0_i128,
        v705: 0_i128,
        v706: 0_i32,
        v707: 0_i64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0_i128,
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
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_i64,
        v726: 0_i64,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i128,
        v730: 0_i64,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i128,
        v734: 0_i128,
        v735: 0_i128,
        v736: 0_i128,
        v737: 0_i128,
        v738: 0_i128,
        v739: 0_i128,
        v74: 0_i128,
        v740: 0_i128,
        v741: 0_i64,
        v742: 0_i64,
        v743: 0_i128,
        v744: 0_i128,
        v745: 0_i32,
        v746: 0_i64,
        v747: 0_i128,
        v748: 0_i128,
        v749: 0_i128,
        v75: 0_i128,
        v750: 0_i32,
        v751: 0_i128,
        v752: 0_i32,
        v753: 0_i128,
        v754: 0_i128,
        v755: 0_i128,
        v756: 0_i128,
        v757: 0_i128,
        v758: 0_i128,
        v759: 0_i128,
        v76: 0_i128,
        v760: 0_i64,
        v761: 0_i64,
        v762: 0_i64,
        v763: 0_i64,
        v764: 0_i64,
        v765: 0_i64,
        v766: 0_i64,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_i128,
        v77: 0_i128,
        v770: 0_i128,
        v771: 0_i128,
        v772: 0_i128,
        v773: 0_i128,
        v774: 0_i128,
        v775: 0_i128,
        v776: 0_i64,
        v777: 0_i128,
        v778: 0_i64,
        v779: 0_i128,
        v78: 0_i128,
        v780: 0_i64,
        v781: 0_i128,
        v782: 0_i64,
        v783: 0_i64,
        v784: 0_i64,
        v785: 0_i64,
        v786: 0_i128,
        v787: 0_i128,
        v788: 0_i128,
        v789: 0_i128,
        v79: 0_i128,
        v790: 0_i32,
        v791: 0_i128,
        v792: 0_i128,
        v793: 0_i64,
        v794: 0_i128,
        v795: 0_i128,
        v796: 0_i128,
        v797: 0_i128,
        v798: 0_i128,
        v799: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v800: 0_i128,
        v801: 0_i128,
        v802: 0_i128,
        v803: 0_i128,
        v804: 0_i128,
        v805: 0_i128,
        v806: 0_i128,
        v807: 0_i128,
        v808: 0_i128,
        v809: 0_i128,
        v81: 0_i128,
        v810: 0_i128,
        v811: 0_i128,
        v812: 0_i128,
        v813: 0_i128,
        v814: 0_i128,
        v815: 0_i128,
        v816: 0_i128,
        v817: 0_i128,
        v818: 0_i128,
        v819: 0_i128,
        v82: 0_i128,
        v820: 0_i128,
        v821: 0_i128,
        v822: 0_i128,
        v823: 0_i128,
        v824: 0_i128,
        v825: 0_i128,
        v826: 0_i128,
        v827: 0_i128,
        v828: 0_i128,
        v829: 0_i128,
        v83: 0_i128,
        v830: 0_i128,
        v831: 0_i128,
        v832: 0_i128,
        v833: 0_i128,
        v834: 0_i128,
        v835: 0_i128,
        v836: 0_i128,
        v837: false,
        v838: 0_i64,
        v839: 0_i64,
        v84: 0_i128,
        v840: 0_i64,
        v841: 0_i64,
        v842: 0_i64,
        v843: 0_i64,
        v844: 0_i128,
        v845: 0_i128,
        v846: 0_i128,
        v847: 0_i128,
        v848: 0_i128,
        v849: 0_i128,
        v85: 0_i128,
        v850: 0_i128,
        v851: 0_i128,
        v852: 0_i128,
        v853: 0_i128,
        v854: 0_i128,
        v855: 0_i128,
        v856: 0_i128,
        v857: 0_i128,
        v858: 0_i128,
        v859: 0_i128,
        v86: 0_i128,
        v860: 0_i128,
        v861: 0_i128,
        v862: 0_i128,
        v863: 0_i128,
        v864: 0_i128,
        v865: 0_i128,
        v866: 0_i128,
        v867: 0_i128,
        v868: 0_i128,
        v869: 0_i128,
        v87: 0_i128,
        v870: 0_i128,
        v871: false,
        v872: false,
        v873: 0_i128,
        v874: 0_i128,
        v875: 0_i32,
        v876: 0_i128,
        v877: 0_i128,
        v878: 0_i64,
        v879: 0_i64,
        v88: 0_i128,
        v880: 0_i64,
        v881: 0_i128,
        v882: 0_i128,
        v883: 0_i128,
        v884: 0_i128,
        v885: 0_i128,
        v886: 0_i128,
        v887: 0_i32,
        v888: 0_i128,
        v889: 0_i64,
        v89: 0_i128,
        v890: 0_i64,
        v891: 0_i64,
        v892: 0_i128,
        v893: 0_i128,
        v894: 0_i128,
        v895: 0_i128,
        v896: 0_i128,
        v897: 0_i128,
        v898: 0_i128,
        v899: 0_i128,
        v9: false,
        v90: 0_i128,
        v900: 0_i128,
        v901: 0_i128,
        v902: 0_i128,
        v903: 0_i128,
        v904: 0_i128,
        v905: 0_i128,
        v906: 0_i128,
        v907: 0_i128,
        v908: 0_i128,
        v909: 0_i128,
        v91: 0_i128,
        v910: 0_i128,
        v911: 0_i128,
        v912: 0_i128,
        v913: 0_i128,
        v914: 0_i128,
        v915: false,
        v916: 0_i128,
        v917: 0_i128,
        v918: 0_i128,
        v919: 0_i128,
        v92: 0_i128,
        v920: 0_i128,
        v921: 0_i128,
        v922: 0_i128,
        v923: 0_i128,
        v924: 0_i64,
        v925: 0_i64,
        v926: 0_i64,
        v927: 0_i64,
        v928: 0_i64,
        v929: 0_i64,
        v93: 0_i128,
        v930: 0_i128,
        v931: 0_i128,
        v932: 0_i128,
        v933: 0_i128,
        v934: 0_i128,
        v935: 0_i128,
        v936: 0_i128,
        v937: 0_i128,
        v938: false,
        v939: 0_i128,
        v94: 0_i128,
        v940: 0_i128,
        v941: 0_i128,
        v942: 0_i128,
        v943: 0_i128,
        v944: 0_i128,
        v945: 0_i128,
        v946: 0_i128,
        v947: 0_i128,
        v948: 0_i128,
        v949: 0_i128,
        v95: 0_i128,
        v950: 0_i128,
        v951: 0_i128,
        v952: 0_i128,
        v953: 0_i128,
        v954: 0_i128,
        v955: 0_i128,
        v956: 0_i128,
        v957: 0_i128,
        v958: 0_i128,
        v959: 0_i128,
        v96: 0_i128,
        v960: 0_i128,
        v961: 0_i128,
        v962: 0_i128,
        v963: 0_i64,
        v964: 0_i64,
        v965: 0_i64,
        v966: 0_i64,
        v967: 0_i64,
        v968: 0_i64,
        v969: 0_i64,
        v97: 0_i128,
        v970: 0_i128,
        v971: 0_i128,
        v972: 0_i128,
        v973: 0_i8,
        v974: 0_i64,
        v975: 0_i64,
        v976: 0_i64,
        v977: 0_i128,
        v978: 0_i64,
        v979: 0_i64,
        v98: 0_i128,
        v980: 0_i128,
        v981: 0_i128,
        v982: 0_i32,
        v983: 0_i128,
        v984: 0_i128,
        v985: 0_i128,
        v986: 0_i32,
        v987: 0_i128,
        v988: 0_i128,
        v989: 0_i128,
        v99: 0_i128,
        v990: 0_i128,
        v991: 0_i32,
        v992: 0_i64,
        v993: 0_i128,
        v994: 0_i128,
        v995: 0_i128,
        v996: 0_i32,
        v997: 0_i128,
        v998: 0_i128,
        v999: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_ccf680_part0(&mut l, _pc),
            1 => sub_ccf680_part1(&mut l, _pc),
            2 => sub_ccf680_part2(&mut l, _pc),
            3 => sub_ccf680_part3(&mut l, _pc),
            4 => sub_ccf680_part4(&mut l, _pc),
            5 => sub_ccf680_part5(&mut l, _pc),
            6 => sub_ccf680_part6(&mut l, _pc),
            7 => sub_ccf680_part7(&mut l, _pc),
            8 => sub_ccf680_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-neighbor | addr=0xbd4850 | size=2265B | source=crates/kr-render/src/canvas_text.rs:? | panic_locs=0
pub fn sub_bd4850() {
    todo!()
}

#[inline]
unsafe fn canvas_movemask_high_bit(ctrl: *const u8) -> u32 {
    let mut mask = 0u32;
    for lane in 0..16usize {
        if (ctrl.add(lane).read() & 0x80) != 0 {
            mask |= 1u32 << lane;
        }
    }
    mask
}

// evidence=native-neighbor | addr=0xbd5130 | size=281B | source=crates/kr-render/src/canvas_text.rs:? | panic_locs=0
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_bd5130(a1: *mut u64) {
    let mut remaining = a1.add(3).read_unaligned() as usize;
    if remaining == 0 {
        return;
    }
    let ctrl_start = a1.read_unaligned() as *mut u8;
    let mut entry_base = ctrl_start;
    let mut ctrl_cursor = ctrl_start.add(16);
    let mut mask = (!canvas_movemask_high_bit(ctrl_start)) & 0xFFFF;

    loop {
        while (mask as u16) == 0 {
            let next_mask = canvas_movemask_high_bit(ctrl_cursor);
            entry_base = entry_base.sub(512);
            ctrl_cursor = ctrl_cursor.add(16);
            mask = (!next_mask) & 0xFFFF;
        }
        let bit = (mask as u16).trailing_zeros() as usize;
        let slot = entry_base.sub(32 * bit);
        let key_cap = (slot.sub(32) as *const usize).read_unaligned();
        if key_cap != 0 {
            let key_ptr = (slot.sub(24) as *const *mut u8).read_unaligned();
            if !key_ptr.is_null() {
                let layout = std::alloc::Layout::from_size_align_unchecked(key_cap, 1);
                std::alloc::dealloc(key_ptr, layout);
            }
        }
        let rc_ptr = (slot.sub(8) as *const *mut core::sync::atomic::AtomicI64).read_unaligned();
        if !rc_ptr.is_null() {
            let prev = (*rc_ptr).fetch_sub(1, core::sync::atomic::Ordering::Release);
            if prev == 1 {
                core::sync::atomic::fence(core::sync::atomic::Ordering::Acquire);
                let rc_layout = std::alloc::Layout::from_size_align_unchecked(24, 8);
                std::alloc::dealloc(rc_ptr as *mut u8, rc_layout);
            }
        }
        mask &= mask - 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }

    let bucket_mask = a1.add(1).read_unaligned() as usize;
    let growth_left = if bucket_mask != 0 {
        core::ptr::write_bytes(ctrl_start, 0xFF, bucket_mask + 17);
        if bucket_mask < 8 {
            bucket_mask
        } else {
            ((bucket_mask + 1) & !7usize) - ((bucket_mask + 1) >> 3)
        }
    } else {
        0
    };
    a1.add(3).write_unaligned(0);
    a1.add(2).write_unaligned(growth_left as u64);
}

#[cfg(test)]
mod canvas_text_lift_tests {
    use super::*;

    #[test]
    fn canvas_text_blit_source_over_rgba() {
        let mut dst_buf = [0u64; 8]; // 64 bytes = 4x4 RGBA
        let dst_ptr = dst_buf.as_mut_ptr() as *mut u8;
        let mut canvas_hdr: [u64; 4] = [4 * 4 * 4, dst_ptr as u64, 4 * 4 * 4, 0];
        let hb = canvas_hdr.as_mut_ptr() as *mut u8;
        unsafe {
            (hb.add(24) as *mut i32).write_unaligned(4);
            (hb.add(28) as *mut i32).write_unaligned(4);
        }
        let mask: [u8; 4] = [255, 128, 0, 255];
        let mut glyph_hdr: [u64; 6] = [4, mask.as_ptr() as u64, 4, 0, 0, 0];
        unsafe {
            let gb = glyph_hdr.as_mut_ptr() as *mut u8;
            (gb.add(24) as *mut i32).write_unaligned(1); // bearing_x
            (gb.add(28) as *mut i32).write_unaligned(0); // bearing_y
            (gb.add(32) as *mut i32).write_unaligned(2); // width
            (gb.add(36) as *mut i32).write_unaligned(2); // height
            gb.add(40).write(0); // alpha mask

            let color = 0xFF00_00FFu32; // opaque red (R=255, G=0, B=0, A=255)
            sub_bd5250(hb, gb, 0, 1, color);

            // Pixel (1, 1) has full coverage -> opaque red.
            let p11 = (dst_ptr.add(4 * (1 * 4 + 1)) as *const u32).read_unaligned();
            assert_eq!(p11, 0xFF00_00FF);
            // Pixel (2, 1) has 128/255 alpha coverage.
            let p21_a = dst_ptr.add(4 * (1 * 4 + 2) + 3).read();
            assert!((p21_a as i32 - 128).abs() <= 1);
            // Pixel (1, 2) has 0 coverage -> untouched.
            let p12 = (dst_ptr.add(4 * (2 * 4 + 1)) as *const u32).read_unaligned();
            assert_eq!(p12, 0);
        }
    }

    #[test]
    fn canvas_text_table_clear_drops_keys_and_resets_ctrl() {
        let mut backing = [0u64; 68]; // 512 bytes for 16*32B entries + 32B ctrl
        let ctrl = unsafe { (backing.as_mut_ptr() as *mut u8).add(512) };
        unsafe {
            core::ptr::write_bytes(ctrl, 0xFF, 32);
            // Allocate one owned key buffer and one refcount block (refcount = 1).
            let key_layout = std::alloc::Layout::from_size_align(8, 1).unwrap();
            let key_ptr = std::alloc::alloc(key_layout);
            core::ptr::copy_nonoverlapping(b"glyphkey".as_ptr(), key_ptr, 8);

            let rc_layout = std::alloc::Layout::from_size_align(24, 8).unwrap();
            let rc_ptr = std::alloc::alloc_zeroed(rc_layout) as *mut core::sync::atomic::AtomicI64;
            (*rc_ptr).store(1, core::sync::atomic::Ordering::Relaxed);

            let idx = 3usize;
            ctrl.add(idx).write(0x2A);
            let slot = ctrl.sub(32 * idx);
            (slot.sub(32) as *mut usize).write_unaligned(8);
            (slot.sub(24) as *mut usize).write_unaligned(key_ptr as usize);
            (slot.sub(16) as *mut usize).write_unaligned(8);
            (slot.sub(8) as *mut usize).write_unaligned(rc_ptr as usize);

            let mut table: [u64; 4] = [ctrl as u64, 15, 13, 1];
            sub_bd5130(table.as_mut_ptr());
            assert_eq!(table[3], 0);
            assert_eq!(table[2], 14);
            assert_eq!(ctrl.add(idx).read(), 0xFF);
        }
    }
}
