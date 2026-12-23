// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/ents.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xfc7e70 | size=606B | source=crates/kr-sim/src/game/ents.rs:117
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc7e70(mut a1: i64, mut a2: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a89cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc80d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v16;
                _pc = if (((a1.wrapping_add(490_i64)) != 0_i64) && (a2 == -9223372036854775801_i64)) { 1 } else { 21 };
            }
            1 => {
                v2 = (a1.wrapping_add(544_i64));
                _pc = if (v2 != -1_i64) { 2 } else { 19 };
            }
            2 => {
                v3 = a1;
                v4 = a2;
                let _ = ((v19 as i64), 0_i64);
                v20 = 0_i64;
                v5 = malloc(&[1_i64]);
                _pc = if (v5 != 0_i64) { 3 } else { 17 };
            }
            3 => {
                let _ = (v5, 107_i64);
                let _ = ((v17 as i64), 1_i64);
                let _ = (((v17 as i64).wrapping_add(1_i64)), v5);
                let _ = ((v18 as i64), 1_i64);
                v6 = malloc(&[3_i64]);
                _pc = if (v6 != 0_i64) { 4 } else { 16 };
            }
            4 => {
                let _ = ((v6.wrapping_add(2_i64)), 108_i64);
                let _ = (v6, 29795_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 3_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), v6);
                let _ = ((0_i64.wrapping_add(3_i64)), 3_i64);
                let _ = sub_c00d10(&[(v14 as i64), (v19 as i64), (v17 as i64), 0_i64]);
                _pc = if ((v14 as i64) != 255_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_f40b00(&[(v14 as i64)]);
                _pc = 6;
            }
            6 => {
                v7 = malloc(&[3_i64]);
                _pc = if (v7 != 0_i64) { 7 } else { 15 };
            }
            7 => {
                let _ = ((v7.wrapping_add(2_i64)), 119_i64);
                let _ = (v7, 28530_i64);
                let _ = ((v21.wrapping_add(0_i64)), 3_i64);
                let _ = ((v21.wrapping_add(1_i64)), v7);
                let _ = ((v21.wrapping_add(2_i64)), 3_i64);
                let _ = sub_fc80d0(&[0_i64, v4]);
                let _ = sub_fc8460(&[(v14 as i64), 0_i64]);
                _pc = if ((v14 as i64) == 255_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = ((v17 as i64), ((v14 as i64).wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 43_i64, (v17 as i64), 0_i64, 0_i64]);
                _pc = 9;
            }
            9 => {
                v18 = ((v15 as i64) as i128);
                v17 = ((v14 as i64) as i128);
                let _ = sub_c00d10(&[(v14 as i64), (v19 as i64), v21, (v17 as i64)]);
                _pc = if ((v14 as i64) != 255_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_f40b00(&[(v14 as i64)]);
                _pc = 11;
            }
            11 => {
                let _ = sub_f40b00(&[0_i64]);
                let _ = ((v15 as i64), v20);
                let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)), (v19 as i64));
                let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)), v20);
                a1 = v3;
                v8 = (v3.wrapping_add(560_i64));
                _pc = if (v8 == v2) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_21d450(&[(v3.wrapping_add(544_i64))]);
                a1 = v3;
                _pc = 13;
            }
            13 => {
                v9 = (a1.wrapping_add(552_i64));
                v10 = (32_i64.wrapping_mul(v8));
                let _ = ((v9.wrapping_add(v10)), 5_i64);
                v11 = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)) as i128);
                let _ = ((v9.wrapping_add((v10.wrapping_add(1_i64)))), 0_i64);
                let _ = ((v9.wrapping_add((v10.wrapping_add(16_i64)))), (v11 as i64));
                let _ = ((a1.wrapping_add(560_i64)), (v8.wrapping_add(1_i64)));
                a2 = v4;
                _pc = 20;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = sub_16c973(&[1_i64, 3_i64]);
                _pc = 17;
            }
            17 => {
                let _ = sub_16c973(&[1_i64, 1_i64]);
                let _ = sub_fc80d0(&[v12, v13]);
                return;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                let _ = sub_a89cf0(&[(a1.wrapping_add(96_i64)), a2]);
                _pc = 21;
            }
            21 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=876 | chunks=22
#[allow(dead_code)]
struct LocalsFCB020 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: u64,
    a6: i64,
    a7: f64,
    a8: i32,
    a9: u32,
    result: i8,
    src: i64,
    v100: u64,
    v101: f64,
    v102: i64,
    v103: u64,
    v104: i64,
    v105: f64,
    v106: u32,
    v107: i128,
    v108: u64,
    v109: i64,
    v110: f64,
    v111: i128,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i8,
    v117: i8,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: f64,
    v123: i64,
    v124: u64,
    v125: i32,
    v126: i64,
    v127: u64,
    v128: i64,
    v129: i8,
    v13: i64,
    v130: i128,
    v131: u64,
    v132: i64,
    v133: i128,
    v134: i128,
    v135: u32,
    v136: f64,
    v137: i64,
    v138: i64,
    v139: f64,
    v14: i64,
    v140: i64,
    v141: u64,
    v142: i64,
    v143: u64,
    v144: u64,
    v145: u64,
    v146: u64,
    v147: u64,
    v148: u64,
    v149: u64,
    v15: i64,
    v150: u64,
    v151: u64,
    v152: u64,
    v153: u64,
    v154: u64,
    v155: i64,
    v156: i64,
    v157: u64,
    v158: i64,
    v159: u64,
    v16: i64,
    v160: i64,
    v161: u64,
    v162: i64,
    v163: i64,
    v164: i8,
    v165: i32,
    v166: i32,
    v168: i64,
    v169: f64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i32,
    v176: i128,
    v177: i64,
    v178: u64,
    v179: i64,
    v18: i64,
    v180: f64,
    v181: f64,
    v182: i32,
    v183: i128,
    v184: i64,
    v185: i128,
    v186: i64,
    v187: u64,
    v188: i64,
    v189: f64,
    v19: i64,
    v190: i128,
    v191: i128,
    v192: i64,
    v193: i128,
    v194: i64,
    v195: i64,
    v196: u64,
    v197: i64,
    v198: f64,
    v199: i128,
    v20: i8,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: f64,
    v207: i64,
    v208: i128,
    v209: i64,
    v21: bool,
    v210: u64,
    v211: i64,
    v212: f64,
    v213: i128,
    v214: i64,
    v215: i64,
    v216: i8,
    v217: i128,
    v218: i128,
    v219: i128,
    v220: i128,
    v221: i64,
    v222: i128,
    v223: i32,
    v224: i64,
    v225: i8,
    v226: u128,
    v227: i64,
    v228: i64,
    v229: u64,
    v23: i64,
    v230: i64,
    v231: f64,
    v232: i128,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: f64,
    v238: i64,
    v239: f64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: f64,
    v246: i8,
    v247: f64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i8,
    v253: i8,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i128,
    v258: i64,
    v259: i64,
    v26: f64,
    v260: i64,
    v261: i64,
    v262: i8,
    v263: i32,
    v264: i64,
    v266: i64,
    v267: f64,
    v268: f64,
    v269: f64,
    v27: f64,
    v270: i32,
    v271: f64,
    v272: i64,
    v273: f64,
    v274: i64,
    v275: i32,
    v276: i64,
    v277: i64,
    v278: f64,
    v279: i128,
    v28: i64,
    v280: i64,
    v282: i64,
    v283: f64,
    v285: i128,
    v286: i128,
    v287: i128,
    v288: i128,
    v289: i128,
    v29: i64,
    v290: i128,
    v292: u64,
    v293: i64,
    v294: i64,
    v295: i128,
    v296: i64,
    v297: u64,
    v298: i128,
    v299: i64,
    v30: i64,
    v301: i64,
    v31: i64,
    v32: u64,
    v33: u64,
    v34: i128,
    v35: i128,
    v36: i64,
    v38: u64,
    v39: i64,
    v40: i128,
    v41: i32,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i128,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i8,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i128,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i128,
    v68: i128,
    v69: i128,
    v70: u64,
    v71: i64,
    v72: f64,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: u8,
    v78: f64,
    v79: u64,
    v80: i64,
    v81: f64,
    v82: u64,
    v83: i64,
    v84: f64,
    v85: u64,
    v86: i64,
    v87: f64,
    v88: u64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: f64,
    v92: u64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part0(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcd930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcdca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v281;
            // __m256i ptr;
            // __m256i v300;
            let _ = (((l.v279 as i64).wrapping_add(0_i64)), (l.a7 as i64));
            l.v9 = ((l.a5 as i64) as u64);
            l.v12 = l.a1;
            l.v13 = (((((l.v13 as i64) >> 32) << 32) | (((l.a8 as i64) as u32) as i64)));
            let _ = ((l.a1.wrapping_add(640_i64)), (l.a8 as i64));
            let _ = ((l.a1.wrapping_add(644_i64)), (l.a9 as i64));
            l.v14 = (l.a1.wrapping_add(96_i64));
            return Some(if ((l.a1.wrapping_add(490_i64)) == 0_i64) { 1 } else { 517 });
        }
        1 => {
            return Some(if ((l.a3 as i64) != 2_i64) { 2 } else { 356 });
        }
        2 => {
            return Some(if ((l.a3 as i64) != 3_i64) { 3 } else { 5 });
        }
        3 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (bcmp(&[l.a2, 0_i64, 3_i64]) != 0_i64) { 6 } else { 301 });
        }
        6 => {
            return Some(if (bcmp(&[l.a2, 0_i64, 3_i64]) != 0_i64) { 7 } else { 236 });
        }
        7 => {
            return Some(if (bcmp(&[l.a2, 0_i64, 3_i64]) != 0_i64) { 8 } else { 162 });
        }
        8 => {
            return Some(if (bcmp(&[l.a2, 0_i64, 3_i64]) == 0_i64) { 9 } else { 32 });
        }
        9 => {
            l.v155 = (l.a4.wrapping_add(80_i64));
            l.v156 = 0_i64;
            return Some(if ((l.v9 as i64) < 3_i64) { 10 } else { 11 });
        }
        10 => {
            l.v155 = 0_i64;
            return Some(11);
        }
        11 => {
            return Some(if ((sub_fcd930(&[l.v155]) & 1_i64) == 0_i64) { 12 } else { 13 });
        }
        12 => {
            let _ = ((l.v157 as i64), ((-1.0_f64).to_bits() as i64));
            return Some(13);
        }
        13 => {
            l.v278 = ((l.v157 as i64) as f64);
            l.v158 = (l.a4.wrapping_add(120_i64));
            return Some(if ((l.v9 as i64) < 4_i64) { 14 } else { 15 });
        }
        14 => {
            l.v158 = 0_i64;
            return Some(15);
        }
        15 => {
            return Some(if ((sub_fcd930(&[l.v158]) & 1_i64) == 0_i64) { 16 } else { 17 });
        }
        16 => {
            let _ = ((l.v159 as i64), ((-1.0_f64).to_bits() as i64));
            return Some(17);
        }
        17 => {
            l.v283 = ((l.v159 as i64) as f64);
            l.v160 = l.a4;
            return Some(if ((l.v9 as i64) == 0_i64) { 18 } else { 19 });
        }
        18 => {
            l.v160 = 0_i64;
            return Some(19);
        }
        19 => {
            return Some(if ((sub_fcd930(&[l.v160]) & 1_i64) == 0_i64) { 20 } else { 21 });
        }
        20 => {
            l.v161 = (-4616189618054758400_i64 as u64);
            return Some(21);
        }
        21 => {
            let _ = (((l.v279 as i64).wrapping_add(0_i64)), (l.v161 as i64));
            l.v162 = l.v12;
            return Some(if ((l.v9 as i64) >= 2_i64) { 22 } else { 23 });
        }
        22 => {
            l.v156 = (l.a4.wrapping_add(40_i64));
            return Some(23);
        }
        23 => {
            return Some(if ((sub_fcd930(&[l.v156]) & 1_i64) == 0_i64) { 24 } else { 25 });
        }
        24 => {
            l.v163 = 0_i64;
            return Some(25);
        }
        25 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v163);
            l.v164 = (_mm_cvtsi128_si32(&[_mm_and_pd(&[_mm_cmple_sd(&[0_i64, (l.v283 as i64)]), _mm_cmple_sd(&[0_i64, (l.v278 as i64)])])]) as i8);
            l.v165 = (fmin(&[((65535.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v283 as i64)])]) as i32);
            l.v166 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v278 as i64)])]) as i32);
            return Some(if ((l.a5 as i64) <= 4_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = (0_i64, 0_i64);
            l.v301 = (l.v285 as i64);
            return Some(28);
        }
        27 => {
            let _ = sub_613a90(&[0_i64, (l.a4.wrapping_add(160_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_b749a0(&[0_i64]);
            return Some(28);
        }
        28 => {
            l.v182 = (((l.v164 as i64) & 1_i64) as i32);
            return Some(if ((l.v162.wrapping_add(71_i64)) != -2_i64) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_b749a0(&[(l.v162.wrapping_add(71_i64))]);
            return Some(30);
        }
        30 => {
            let _ = ((l.v162.wrapping_add(75_i64)), l.v301);
            l.v183 = (0_i64 as i128);
            let _ = ((l.v162.wrapping_add(73_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v162.wrapping_add(71_i64)), (l.v183 as i64));
            let _ = ((l.v162.wrapping_add(76_i64)), ((l.v279 as i64).wrapping_add(0_i64)));
            let _ = ((l.v162.wrapping_add(77_i64)), (l.src.wrapping_add(0_i64)));
            let _ = ((l.v162.wrapping_add(156_i64)), (l.v182 as i64));
            let _ = ((l.v162.wrapping_add(157_i64)), (l.v166 as i64));
            let _ = ((l.v162.wrapping_add(316_i64)), (l.v165 as i64));
            l._ret = (1_i64 as i8);
            return None;
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (bcmp(&[l.a2, 0_i64, 3_i64]) == 0_i64) { 33 } else { 160 });
        }
        33 => {
            let _ = ((l.v276.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v276.wrapping_add(1_i64)), 0_i64);
            l.v277 = 0_i64;
            return Some(if (((l.v9 as i64) == 0_i64) || ((l.a4 != -9223372036854775801_i64) || (({ l.v28 = (l.a4.wrapping_add(24_i64)); (l.v28 as i64) }) == 0_i64))) { 34 } else { 36 });
        }
        34 => {
            let _ = sub_fcdca0(&[(l.v12.wrapping_add(82_i64)), 4_i64, 0_i64]);
            l._ret = (1_i64 as i8);
            return None;
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v29 = (l.a4.wrapping_add(16_i64));
            l.v30 = l.v12;
            l.v31 = (l.v29.wrapping_add((5_i64.wrapping_mul(l.v28))));
            l.v293 = (l.v30.wrapping_add(82_i64));
            l.v294 = 0_i64;
            l.v32 = (-9223372036854775801_i64 as u64);
            l.v33 = (-9223372036854775808_i64 as u64);
            l.v34 = (_mm_loadl_epi64(&[0_i64]) as i128);
            l.v35 = (0_i64 as i128);
            l.v36 = 0_i64;
            l.v297 = (-9223372036854775808_i64 as u64);
            l.v292 = (-9223372036854775801_i64 as u64);
            return Some(37);
        }
        37 => {
            return Some(if true { 38 } else { 159 });
        }
        38 => {
            return Some(if (l.v29 != (l.v32 as i64)) { 39 } else { 41 });
        }
        39 => {
            return Some(152);
        }
        _ => None,
    }
}

// split-helper 2/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part1(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v124 = ((l.v29.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v124 as i64) == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(152);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v125 = (l.v13 as i32);
            l.v126 = (l.v29.wrapping_add(2_i64));
            l.v127 = (((l.v33 as i64) ^ l.v126) as u64);
            return Some(match (l.v127 as i64) {
                0_i64 => 46, /* unrecovered variant at 0xfcb020 */
                _ => 69, /* unrecovered default arm at 0xfcb020 */
            });
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v27 = ((l.v126.wrapping_add(8_i64)) as f64);
            l.v129 = (1_i64 as i8);
            return Some(if ((l.v124 as i64) == 1_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(151);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(80);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v27 = ((l.v126.wrapping_add(8_i64)) as f64);
            l.v129 = (1_i64 as i8);
            return Some(if ((l.v124 as i64) == 1_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(151);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(80);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v128 = (l.v126.wrapping_add(16_i64));
            return Some(57);
        }
        57 => {
            return Some(if ((l.v126.wrapping_add(8_i64)) == 0_i64) { 58 } else { 63 });
        }
        58 => {
            l.v130 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v128, (l.v34 as i64)]), (l.v35 as i64)]) as i128);
            l.v27 = (((_mm_unpackhi_pd(&[(l.v130 as i64), (l.v130 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v130 as i64).wrapping_add(0_i64)))) as f64);
            l.v129 = (1_i64 as i8);
            return Some(if ((l.v124 as i64) == 1_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(151);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(80);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v27 = (l.v128 as f64);
            l.v129 = (1_i64 as i8);
            return Some(if ((l.v124 as i64) == 1_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(151);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(80);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if (l.v126 == -9223372036854775806_i64) { 70 } else { 75 });
        }
        70 => {
            l.v128 = (l.v126.wrapping_add(16_i64));
            return Some(if (l.v128 < 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(57);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(64);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v129 = (0_i64 as i8);
            return Some(if ((l.v124 as i64) == 1_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(151);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(80);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part2(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_fcd930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcdef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcdfe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fce0d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v131 = (((l.v33 as i64) ^ (l.v126.wrapping_add(40_i64))) as u64);
            return Some(match (l.v131 as i64) {
                0_i64 => 82, /* unrecovered variant at 0xfcb020 */
                _ => 91, /* unrecovered default arm at 0xfcb020 */
            });
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v133 = ((l.v126.wrapping_add(48_i64)) as i128);
            return Some(100);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v133 = (0_i64 as i128);
            let _ = (((l.v133 as i64).wrapping_add(0_i64)), (l.v126.wrapping_add(48_i64)));
            return Some(100);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v132 = (l.v126.wrapping_add(56_i64));
            return Some(if ((l.v126.wrapping_add(48_i64)) == 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(96);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(99);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(93);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if ((l.v126.wrapping_add(40_i64)) == -9223372036854775806_i64) { 94 } else { 150 });
        }
        94 => {
            l.v132 = (l.v126.wrapping_add(56_i64));
            return Some(if ((l.v132 < 0_i64) && ((l.v126.wrapping_add(48_i64)) == 0_i64)) { 95 } else { 98 });
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v134 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v132, (l.v34 as i64)]), (l.v35 as i64)]) as i128);
            l.v133 = (_mm_unpackhi_pd(&[(l.v134 as i64), (l.v134 as i64)]) as i128);
            let _ = (((l.v133 as i64).wrapping_add(0_i64)), (((l.v133 as i64).wrapping_add(0_i64)).wrapping_add(((l.v134 as i64).wrapping_add(0_i64)))));
            return Some(100);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v133 = (0_i64 as i128);
            let _ = (((l.v133 as i64).wrapping_add(0_i64)), l.v132);
            return Some(100);
        }
        100 => {
            return Some(if ((l.v129 as i64) != 0_i64) { 101 } else { 149 });
        }
        101 => {
            l.v27 = (fmin(&[fmax(&[(l.v27 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as f64);
            l.v135 = ((l.v27 as i64) as u32);
            return Some(if (((if ((l.a9 as i64) == (l.v27 as i64)) { 1_i64 } else { 0_i64 }) & (l.v125 as i64)) == 0_i64) { 102 } else { 148 });
        }
        102 => {
            l.v266 = l.v36;
            let _ = (l.src, (l.v133 as i64));
            return Some(if ((l.v124 as i64) < 3_i64) { 103 } else { 104 });
        }
        103 => {
            l.v280 = 0_i64;
            l.v278 = (((0.0_f64).to_bits() as i64) as f64);
            l.v137 = 0_i64;
            return Some(114);
        }
        104 => {
            return Some(if ((sub_fcd930(&[(l.v126.wrapping_add(80_i64))]) & 1_i64) == 0_i64) { 105 } else { 106 });
        }
        105 => {
            l.v136 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(106);
        }
        106 => {
            l.v278 = ((l.v136 as i64) as f64);
            return Some(if ((l.v124 as i64) == 3_i64) { 107 } else { 108 });
        }
        107 => {
            l.v280 = 0_i64;
            l.v137 = 0_i64;
            return Some(113);
        }
        108 => {
            return Some(if ((sub_fcd930(&[(l.v126.wrapping_add(120_i64))]) & 1_i64) == 0_i64) { 109 } else { 110 });
        }
        109 => {
            l.v138 = 0_i64;
            return Some(110);
        }
        110 => {
            l.v280 = l.v138;
            l.v137 = (l.v126.wrapping_add(160_i64));
            return Some(if ((l.v124 as i64) < 5_i64) { 111 } else { 112 });
        }
        111 => {
            l.v137 = 0_i64;
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(if ((sub_fcd930(&[l.v137]) & 1_i64) == 0_i64) { 115 } else { 116 });
        }
        115 => {
            l.v139 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(116);
        }
        116 => {
            l.v283 = ((l.v139 as i64) as f64);
            let _ = sub_fcdef0(&[0_i64, l.v293, (l.v135 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            return Some(119);
        }
        118 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(119);
        }
        119 => {
            l.v140 = sub_fcdfe0(&[0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v279 as i64).wrapping_add(0_i64)));
            l.v285 = ((((((l.v285 as i64) >> 32) << 32) | ((fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), l.src])]) as u32) as i64))) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v278 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v280);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v283 as i64));
            let _ = sub_fce0d0(&[l.v140, 0_i64]);
            l.v141 = ((l.v140.wrapping_add(3_i64)) as u64);
            l.v32 = ((l.v292 as i64) as u64);
            l.v33 = ((l.v297 as i64) as u64);
            l.v142 = l.v266;
            l.v34 = (_mm_loadl_epi64(&[0_i64]) as i128);
            l.v35 = (0_i64 as i128);
            return Some(if ((l.v141 as i64) >= 9_i64) { 120 } else { 144 });
        }
        _ => None,
    }
}

// split-helper 4/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part3(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e7c30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcdca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v143 = (l.v140 as u64);
            l.v144 = ((l.v140.wrapping_add(2_i64)) as u64);
            l.v145 = ((l.v140.wrapping_add(3_i64)) as u64);
            l.v146 = (((l.v145 as i64) & 3_i64) as u64);
            return Some(if (((l.v141 as i64) & 3_i64) != 0_i64) { 121 } else { 130 });
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if (0_i64 >= (l.v143 as i64)) { 124 } else { 128 });
        }
        124 => {
            l.v144 = ((l.v144 as i64).wrapping_sub((l.v143 as i64)) as u64);
            l.v145 = (l.v145 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((((l.v146 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(131);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(123);
        }
        128 => {
            l.v145 = (l.v145 as i64).wrapping_sub(1_i64) as u64;
            l.v146 = (l.v146 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v146 as i64) != 0_i64) { 122 } else { 129 });
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if ((l.v141 as i64) >= 12_i64) { 132 } else { 143 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v147 = (((l.v144 as i64).wrapping_add(1_i64)) as u64);
            l.v148 = (0_i64 as u64);
            return Some(if ((l.v147 as i64) >= (l.v143 as i64)) { 134 } else { 135 });
        }
        134 => {
            l.v148 = (l.v140 as u64);
            return Some(135);
        }
        135 => {
            l.v149 = ((((l.v147 as i64).wrapping_sub((l.v148 as i64))).wrapping_add(1_i64)) as u64);
            l.v150 = (0_i64 as u64);
            return Some(if ((l.v149 as i64) >= (l.v143 as i64)) { 136 } else { 137 });
        }
        136 => {
            l.v150 = (l.v140 as u64);
            return Some(137);
        }
        137 => {
            l.v151 = ((((l.v149 as i64).wrapping_sub((l.v150 as i64))).wrapping_add(1_i64)) as u64);
            l.v152 = (0_i64 as u64);
            return Some(if ((l.v151 as i64) >= (l.v143 as i64)) { 138 } else { 139 });
        }
        138 => {
            l.v152 = (l.v140 as u64);
            return Some(139);
        }
        139 => {
            l.v153 = ((((l.v151 as i64).wrapping_sub((l.v152 as i64))).wrapping_add(1_i64)) as u64);
            l.v154 = (0_i64 as u64);
            return Some(if ((l.v153 as i64) >= (l.v143 as i64)) { 140 } else { 141 });
        }
        140 => {
            l.v154 = (l.v140 as u64);
            return Some(141);
        }
        141 => {
            l.v144 = (((l.v153 as i64).wrapping_sub((l.v154 as i64))) as u64);
            l.v145 = ((l.v145 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.v145 as i64) > 8_i64) { 133 } else { 142 });
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = ((l.v140.wrapping_add(2_i64)), (l.v144 as i64));
            let _ = ((l.v140.wrapping_add(3_i64)), 8_i64);
            return Some(144);
        }
        144 => {
            return Some(if (l.v266 == (l.v276.wrapping_add(0_i64))) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_1e7c30(&[l.v276]);
            l.v35 = (0_i64 as i128);
            l.v34 = (_mm_loadl_epi64(&[0_i64]) as i128);
            l.v142 = l.v266;
            l.v33 = ((l.v297 as i64) as u64);
            l.v32 = ((l.v292 as i64) as u64);
            l.v294 = (l.v276.wrapping_add(1_i64));
            return Some(146);
        }
        146 => {
            let _ = ((l.v294.wrapping_add(l.v142)), (l.v135 as i64));
            l.v36 = (l.v142.wrapping_add(1_i64));
            l.v277 = l.v36;
            l.v13 = (((((l.v13 as i64) >> 32) << 32) | (((l.v125 as i64) as u32) as i64)));
            return Some(152);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v13 = (((((l.v13 as i64) >> 32) << 32) | (((l.v125 as i64) as u32) as i64)));
            return Some(152);
        }
        152 => {
            l.v29 = (l.v29 as i64).wrapping_add(5_i64);
            return Some(if (l.v29 == l.v31) { 153 } else { 158 });
        }
        153 => {
            l.v235 = (l.v276.wrapping_add(1_i64));
            l.v236 = (l.v276.wrapping_add(0_i64));
            let _ = sub_fcdca0(&[l.v293, (l.v276.wrapping_add(1_i64)), l.v36]);
            return Some(if (l.v236 != 0_i64) { 154 } else { 156 });
        }
        154 => {
            let _ = free(&[l.v235]);
            l._ret = (1_i64 as i8);
            return None;
        }
        155 => {
            return Some(156);
        }
        156 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(37);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part4(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 0_i64) { 163 } else { 165 });
        }
        163 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v92 = ((l.a4 ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v92 as i64) {
                0_i64 => 167, /* unrecovered variant at 0xfcb020 */
                _ => 179, /* unrecovered default arm at 0xfcb020 */
            });
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v26 = ((l.a4.wrapping_add(8_i64)) as f64);
            l.v216 = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 1_i64) { 168 } else { 170 });
        }
        168 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(184);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v26 = ((l.a4.wrapping_add(8_i64)) as f64);
            l.v216 = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 1_i64) { 173 } else { 175 });
        }
        173 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(184);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v93 = (l.a4.wrapping_add(16_i64));
            return Some(228);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if (l.a4 != -9223372036854775806_i64) { 180 } else { 219 });
        }
        180 => {
            l.v216 = (0_i64 as i8);
            return Some(if ((l.v9 as i64) == 1_i64) { 181 } else { 183 });
        }
        181 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v228 = (l.a4.wrapping_add(40_i64));
            l.v229 = ((l.v228 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v228 ^ -9223372036854775808_i64) == 4_i64) { 185 } else { 190 });
        }
        185 => {
            l.v231 = ((l.a4.wrapping_add(48_i64)) as f64);
            return Some(if ((l.v231 as i64) < ((0.0_f64).to_bits() as i64)) { 186 } else { 188 });
        }
        186 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(213);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(if ((l.v229 as i64) == 3_i64) { 191 } else { 196 });
        }
        191 => {
            l.v231 = ((l.a4.wrapping_add(48_i64)) as f64);
            return Some(if ((l.v231 as i64) < ((0.0_f64).to_bits() as i64)) { 192 } else { 194 });
        }
        192 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(213);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(if ((l.v229 as i64) == 2_i64) { 197 } else { 205 });
        }
        197 => {
            l.v230 = (l.a4.wrapping_add(56_i64));
            return Some(if ((l.a4.wrapping_add(48_i64)) != 0_i64) { 198 } else { 204 });
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v231 = (l.v230 as f64);
            return Some(if (l.v230 < ((0.0_f64).to_bits() as i64)) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part5(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a7e520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(213);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(212);
        }
        205 => {
            return Some(if (l.v228 != -9223372036854775806_i64) { 206 } else { 208 });
        }
        206 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v230 = (l.a4.wrapping_add(56_i64));
            return Some(if ((l.v230 >= 0_i64) || ((l.a4.wrapping_add(48_i64)) != 0_i64)) { 209 } else { 211 });
        }
        209 => {
            return Some(199);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v232 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v230, 0_i64]), 0_i64]) as i128);
            l.v231 = (((_mm_unpackhi_pd(&[(l.v232 as i64), (l.v232 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v232 as i64).wrapping_add(0_i64)))) as f64);
            return Some(213);
        }
        213 => {
            l.v233 = 9223372036854775807_i64;
            return Some(if ((l.v26 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 214 } else { 215 });
        }
        214 => {
            l.v233 = (l.v26 as i64);
            return Some(215);
        }
        215 => {
            l.v234 = -1_i64;
            return Some(if ((l.v216 as i64) != 0_i64) { 216 } else { 217 });
        }
        216 => {
            l.v234 = l.v233;
            return Some(217);
        }
        217 => {
            let _ = sub_a7e520(&[l.v14, l.v234, fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v231 as i64)])])]);
            l._ret = (1_i64 as i8);
            return None;
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v93 = (l.a4.wrapping_add(16_i64));
            return Some(if (l.v93 >= 0_i64) { 220 } else { 226 });
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v26 = (l.v93 as f64);
            l.v216 = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 1_i64) { 222 } else { 224 });
        }
        222 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(184);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(228);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(if ((l.a4.wrapping_add(8_i64)) == 0_i64) { 229 } else { 234 });
        }
        229 => {
            l.v217 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v93, 0_i64]), 0_i64]) as i128);
            l.v26 = (((_mm_unpackhi_pd(&[(l.v217 as i64), (l.v217 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v217 as i64).wrapping_add(0_i64)))) as f64);
            l.v216 = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 1_i64) { 230 } else { 232 });
        }
        230 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(184);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(221);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 0_i64) { 237 } else { 239 });
        }
        237 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v79 = ((l.a4 ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v79 as i64) {
                0_i64 => 241, /* unrecovered variant at 0xfcb020 */
                _ => 291, /* unrecovered default arm at 0xfcb020 */
            });
        }
        _ => None,
    }
}

// split-helper 7/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part6(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v81 = ((l.a4.wrapping_add(8_i64)) as f64);
            return Some(248);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v81 = ((l.a4.wrapping_add(8_i64)) as f64);
            return Some(248);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v80 = (l.a4.wrapping_add(16_i64));
            return Some(if ((l.a4.wrapping_add(8_i64)) != 0_i64) { 246 } else { 289 });
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v81 = (l.v80 as f64);
            return Some(248);
        }
        248 => {
            l.v186 = 9223372036854775807_i64;
            return Some(if ((l.v81 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 249 } else { 250 });
        }
        249 => {
            l.v186 = (l.v81 as i64);
            return Some(250);
        }
        250 => {
            l.v184 = l.v186;
            return Some(251);
        }
        251 => {
            return Some(if ((l.a5 as i64) == 1_i64) { 252 } else { 254 });
        }
        252 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v187 = (((l.a4.wrapping_add(40_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v187 as i64) {
                0_i64 => 256, /* unrecovered variant at 0xfcb020 */
                _ => 275, /* unrecovered default arm at 0xfcb020 */
            });
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v189 = ((l.a4.wrapping_add(48_i64)) as f64);
            return Some(if ((l.v189 as i64) < ((0.0_f64).to_bits() as i64)) { 257 } else { 259 });
        }
        257 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(284);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v189 = ((l.a4.wrapping_add(48_i64)) as f64);
            return Some(if ((l.v189 as i64) < ((0.0_f64).to_bits() as i64)) { 262 } else { 264 });
        }
        262 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(284);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v188 = (l.a4.wrapping_add(56_i64));
            return Some(if ((l.a4.wrapping_add(48_i64)) != 0_i64) { 267 } else { 273 });
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v189 = (l.v188 as f64);
            return Some(if (l.v188 < ((0.0_f64).to_bits() as i64)) { 269 } else { 271 });
        }
        269 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(284);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(283);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(if ((l.a4.wrapping_add(40_i64)) != -9223372036854775806_i64) { 276 } else { 278 });
        }
        276 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v188 = (l.a4.wrapping_add(56_i64));
            return Some(if ((l.v188 >= 0_i64) || ((l.a4.wrapping_add(48_i64)) != 0_i64)) { 279 } else { 281 });
        }
        279 => {
            return Some(268);
        }
        _ => None,
    }
}

// split-helper 8/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part7(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7ca00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a8a0a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcd9d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(283);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v218 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v188, 0_i64]), 0_i64]) as i128);
            l.v189 = (((_mm_unpackhi_pd(&[(l.v218 as i64), (l.v218 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v218 as i64).wrapping_add(0_i64)))) as f64);
            return Some(284);
        }
        284 => {
            return Some(if ((l.a5 as i64) == 2_i64) { 285 } else { 286 });
        }
        285 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            l.v282 = (l.v285 as i64);
            let _ = (0_i64, __PAIR128__(&[(0_i64.wrapping_add(1_i64)), -9223372036854775808_i64]));
            return Some(287);
        }
        286 => {
            l.v269 = ((l.v189 as i64) as f64);
            let _ = sub_613a90(&[0_i64, (l.a4.wrapping_add(80_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_b749a0(&[0_i64]);
            l.v189 = ((l.v269 as i64) as f64);
            return Some(287);
        }
        287 => {
            let _ = sub_a7ca00(&[l.v14, l.v184, fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v189 as i64)])]), 0_i64, ((l.a8 as i64) & (if (l.v184 == (l.a9 as i64)) { 1_i64 } else { 0_i64 }))]);
            let _ = sub_b749a0(&[0_i64]);
            l._ret = (1_i64 as i8);
            return None;
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(299);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v184 = -1_i64;
            return Some(if (l.a4 != -9223372036854775806_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(251);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v80 = (l.a4.wrapping_add(16_i64));
            return Some(if ((l.v80 >= 0_i64) || ((l.a4.wrapping_add(8_i64)) != 0_i64)) { 295 } else { 297 });
        }
        295 => {
            return Some(247);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(299);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v185 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v80, 0_i64]), 0_i64]) as i128);
            l.v81 = (((_mm_unpackhi_pd(&[(l.v185 as i64), (l.v185 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v185 as i64).wrapping_add(0_i64)))) as f64);
            return Some(248);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v277 = (l.v14.wrapping_add(16_i64));
            let _ = (l.v276, l.v14);
            let _ = ((l.v12.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(13_i64)), 8_i64);
            let _ = ((l.v12.wrapping_add(14_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v12.wrapping_add(17_i64)));
            let _ = (0_i64, (l.v12.wrapping_add(15_i64)));
            let _ = ((l.v12.wrapping_add(15_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(16_i64)), 8_i64);
            let _ = ((l.v12.wrapping_add(17_i64)), 0_i64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 302 } else { 303 });
        }
        302 => {
            l.v65 = __readfsqword(&[4294967272_i64]);
            l.v66 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(304);
        }
        303 => {
            l.v65 = sub_1846ab0(&[l.v24, l.v25, l.v23]);
            let _ = __writefsqword(&[4294967280_i64, (l.v66 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(304);
        }
        304 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v65.wrapping_add(1_i64))]);
            l.v290 = ((l.v12.wrapping_add(16_i64)) as i128);
            l.v289 = ((l.v12.wrapping_add(15_i64)) as i128);
            l.v288 = ((l.v12.wrapping_add(14_i64)) as i128);
            l.v287 = ((l.v12.wrapping_add(13_i64)) as i128);
            l.v67 = ((l.v12.wrapping_add(9_i64)) as i128);
            l.v68 = ((l.v12.wrapping_add(10_i64)) as i128);
            l.v69 = ((l.v12.wrapping_add(11_i64)) as i128);
            l.v286 = ((l.v12.wrapping_add(12_i64)) as i128);
            l.v285 = ((l.v69 as i64) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v68 as i64));
            let _ = (0_i64, (l.v67 as i64));
            let _ = ((l.v12.wrapping_add(18_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(19_i64)), 8_i64);
            let _ = ((l.v12.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(22_i64)), 8_i64);
            let _ = ((l.v12.wrapping_add(23_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(25_i64)), 4_i64);
            let _ = ((l.v12.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(29_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v12.wrapping_add(27_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(31_i64)), l.v65);
            let _ = ((l.v12.wrapping_add(32_i64)), (l.v66 as i64));
            let _ = ((l.v12.wrapping_add(33_i64)), 0_i64);
            let _ = sub_fcd9d0(&[l.v12]);
            let _ = sub_a8a0a0(&[l.v14, l.v276, 0_i64, 0_i64]);
            return Some(if ((l.v9 as i64) == 0_i64) { 305 } else { 307 });
        }
        305 => {
            let _ = ((l.v12.wrapping_add(121_i64)), 0_i64);
            l._ret = (1_i64 as i8);
            return None;
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v70 = ((l.a4 ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v70 as i64) {
                0_i64 => 309, /* unrecovered variant at 0xfcb020 */
                _ => 346, /* unrecovered default arm at 0xfcb020 */
            });
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v72 = ((l.a4.wrapping_add(8_i64)) as f64);
            return Some(316);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v72 = ((l.a4.wrapping_add(8_i64)) as f64);
            return Some(316);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v71 = (l.a4.wrapping_add(16_i64));
            return Some(if ((l.a4.wrapping_add(8_i64)) != 0_i64) { 314 } else { 344 });
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v72 = (l.v71 as f64);
            return Some(316);
        }
        316 => {
            l.v175 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v72 as i64)])]) as i32);
            return Some(317);
        }
        317 => {
            let _ = ((l.v12.wrapping_add(121_i64)), (l.v175 as i64));
            return Some(if ((l.v9 as i64) == 1_i64) { 318 } else { 320 });
        }
        318 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part8(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a748c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcd930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v177 = (l.a4.wrapping_add(40_i64));
            l.v178 = ((l.v177 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v177 ^ -9223372036854775808_i64) == 4_i64) { 321 } else { 323 });
        }
        321 => {
            l.v180 = ((l.a4.wrapping_add(48_i64)) as f64);
            return Some(330);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(if ((l.v178 as i64) == 3_i64) { 324 } else { 326 });
        }
        324 => {
            l.v180 = ((l.a4.wrapping_add(48_i64)) as f64);
            return Some(330);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(if ((l.v178 as i64) == 2_i64) { 327 } else { 335 });
        }
        327 => {
            l.v179 = (l.a4.wrapping_add(56_i64));
            return Some(if ((l.a4.wrapping_add(48_i64)) != 0_i64) { 328 } else { 334 });
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v180 = (l.v179 as f64);
            return Some(330);
        }
        330 => {
            l.v267 = ((l.v180 as i64) as f64);
            let _ = sub_a748c0(&[(l.v12.wrapping_add(62_i64)), (l.v180 as i64), ((l.v279 as i64).wrapping_add(0_i64))]);
            l.v206 = (sub_1fa22b0(&[l.v202, l.v203, l.v200, l.v201, l.v204, l.v205, ({ let _d = ((33.33333333333334_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v267 as i64).wrapping_div(_d) } })]) as f64);
            l.v207 = 9223372036854775807_i64;
            return Some(if ((l.v206 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 331 } else { 332 });
        }
        331 => {
            l.v207 = (l.v206 as i64);
            return Some(332);
        }
        332 => {
            let _ = ((l.v12.wrapping_add(52_i64)), l.v207);
            l._ret = (1_i64 as i8);
            return None;
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(342);
        }
        335 => {
            return Some(if (l.v177 != -9223372036854775806_i64) { 336 } else { 338 });
        }
        336 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v179 = (l.a4.wrapping_add(56_i64));
            return Some(if ((l.v179 >= 0_i64) || ((l.a4.wrapping_add(48_i64)) != 0_i64)) { 339 } else { 341 });
        }
        339 => {
            return Some(329);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v199 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v179, 0_i64]), 0_i64]) as i128);
            l.v180 = (((_mm_unpackhi_pd(&[(l.v199 as i64), (l.v199 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v199 as i64).wrapping_add(0_i64)))) as f64);
            return Some(330);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(354);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v175 = (0_i64 as i32);
            return Some(if (l.a4 != -9223372036854775806_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(317);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v71 = (l.a4.wrapping_add(16_i64));
            return Some(if ((l.v71 >= 0_i64) || ((l.a4.wrapping_add(8_i64)) != 0_i64)) { 350 } else { 352 });
        }
        350 => {
            return Some(315);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(354);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v176 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v71, 0_i64]), 0_i64]) as i128);
            l.v72 = (((_mm_unpackhi_pd(&[(l.v176 as i64), (l.v176 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v176 as i64).wrapping_add(0_i64)))) as f64);
            return Some(316);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(if (l.a2 == 11109_i64) { 357 } else { 366 });
        }
        357 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.a5 as i64) != 0_i64) { 358 } else { 364 });
        }
        358 => {
            return Some(if (l.a4 == -9223372036854775801_i64) { 359 } else { 362 });
        }
        359 => {
            l.v73 = (if ((l.a4.wrapping_add(24_i64)) <= 2_i64) { 0_i64 } else { ((l.a4.wrapping_add(16_i64)).wrapping_add(80_i64)) });
            return Some(if (sub_fcd930(&[l.v73]) == 1_i64) { 360 } else { 361 });
        }
        _ => None,
    }
}

// split-helper 10/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part9(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a748c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a78b10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcd930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fce140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = sub_a748c0(&[(l.v12.wrapping_add(62_i64)), ((l.v181 as i64).wrapping_mul(((33.33333333333334_f64).to_bits() as i64))), ((l.v279 as i64).wrapping_add(0_i64))]);
            return Some(361);
        }
        361 => {
            return Some(362);
        }
        362 => {
            let _ = sub_a78b10(&[l.v14]);
            l._ret = (1_i64 as i8);
            return None;
        }
        363 => {
            return Some(364);
        }
        364 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(if (l.a2 != 11621_i64) { 367 } else { 489 });
        }
        367 => {
            return Some(if (l.a2 != 29541_i64) { 368 } else { 389 });
        }
        368 => {
            return Some(if (l.a2 == 25957_i64) { 369 } else { 387 });
        }
        369 => {
            l.v168 = l.a4;
            return Some(if ((l.a5 as i64) == 0_i64) { 370 } else { 371 });
        }
        370 => {
            l.v168 = 0_i64;
            return Some(371);
        }
        371 => {
            return Some(if ((sub_fcd930(&[l.v168]) & 1_i64) == 0_i64) { 372 } else { 373 });
        }
        372 => {
            l.v169 = (((-1.0_f64).to_bits() as i64) as f64);
            return Some(373);
        }
        373 => {
            l.result = (1_i64 as i8);
            return Some(if (((l.v9 as i64) <= 1_i64) || (((l.a4.wrapping_add(40_i64)) != -1_i64) || (((l.v169 as i64) < ((0.0_f64).to_bits() as i64)) || ((l.a4.wrapping_add(64_i64)) != 7_i64)))) { 374 } else { 376 });
        }
        374 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        375 => {
            return Some(376);
        }
        376 => {
            let _ = (((l.v279 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            return Some(if (bcmp(&[(l.a4.wrapping_add(56_i64)), 0_i64, 7_i64]) == 0_i64) { 377 } else { 385 });
        }
        377 => {
            l.v170 = sub_fce140(&[(l.v12.wrapping_add(46_i64)), (l.v12.wrapping_add(47_i64)), fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), ((l.v279 as i64).wrapping_add(0_i64))])])]);
            return Some(if (l.v170 != 0_i64) { 378 } else { 384 });
        }
        378 => {
            l.v171 = l.v170;
            l.v172 = (l.a4.wrapping_add(120_i64));
            l.v173 = 0_i64;
            return Some(if ((l.a5 as i64) >= 4_i64) { 379 } else { 380 });
        }
        379 => {
            l.v173 = l.v172;
            return Some(380);
        }
        380 => {
            return Some(if ((sub_fcd930(&[l.v173]) & 1_i64) == 0_i64) { 381 } else { 382 });
        }
        381 => {
            l.v174 = (l.v171.wrapping_add(504_i64));
            return Some(382);
        }
        382 => {
            let _ = ((l.v171.wrapping_add(504_i64)), l.v174);
            l._ret = (1_i64 as i8);
            return None;
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        386 => {
            return Some(387);
        }
        387 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.a5 as i64) == 0_i64) { 390 } else { 392 });
        }
        390 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(if (l.a4 != -9223372036854775801_i64) { 393 } else { 395 });
        }
        393 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v94 = (l.a4.wrapping_add(24_i64));
            return Some(if (l.v94 == 0_i64) { 396 } else { 398 });
        }
        396 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v95 = (l.a4.wrapping_add(16_i64));
            l.v278 = ((l.a4.wrapping_add(24_i64)) as f64);
            l.v96 = (l.v95.wrapping_add((5_i64.wrapping_mul(l.v94))));
            let _ = ((l.src.wrapping_add(0_i64)), (l.a1.wrapping_add(496_i64)));
            l.v280 = l.v95;
            l.v98 = (l.a1.wrapping_add(96_i64));
            return Some(399);
        }
        399 => {
            return Some(if true { 400 } else { 488 });
        }
        _ => None,
    }
}

// split-helper 11/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part10(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        400 => {
            return Some(if (l.v95 != -9223372036854775801_i64) { 401 } else { 403 });
        }
        401 => {
            return Some(484);
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v100 = ((l.v95.wrapping_add(3_i64)) as u64);
            l.v101 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v100 as i64) == 0_i64) { 404 } else { 406 });
        }
        404 => {
            l.v106 = (0_i64 as u32);
            return Some(451);
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v102 = (l.v95.wrapping_add(2_i64));
            l.v103 = ((l.v102 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v103 as i64) == 4_i64) { 407 } else { 408 });
        }
        407 => {
            l.v105 = ((l.v102.wrapping_add(8_i64)) as f64);
            return Some(425);
        }
        408 => {
            return Some(if ((l.v103 as i64) == 3_i64) { 409 } else { 410 });
        }
        409 => {
            l.v105 = ((l.v102.wrapping_add(8_i64)) as f64);
            return Some(424);
        }
        410 => {
            return Some(if ((l.v103 as i64) == 2_i64) { 411 } else { 415 });
        }
        411 => {
            l.v104 = (l.v102.wrapping_add(16_i64));
            return Some(if ((l.v102.wrapping_add(8_i64)) == 0_i64) { 412 } else { 414 });
        }
        412 => {
            return Some(420);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(423);
        }
        415 => {
            l.v106 = (0_i64 as u32);
            return Some(if (l.v102 != -9223372036854775806_i64) { 416 } else { 418 });
        }
        416 => {
            return Some(427);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v104 = (l.v102.wrapping_add(16_i64));
            return Some(if ((l.v104 < 0_i64) && ((l.v102.wrapping_add(8_i64)) == 0_i64)) { 419 } else { 422 });
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v107 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v104, 0_i64]), 0_i64]) as i128);
            l.v105 = (((_mm_unpackhi_pd(&[(l.v107 as i64), (l.v107 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v107 as i64).wrapping_add(0_i64)))) as f64);
            return Some(426);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(423);
        }
        423 => {
            l.v105 = (l.v104 as f64);
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v106 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v105 as i64)])]) as u32);
            return Some(427);
        }
        427 => {
            return Some(if ((l.v100 as i64) == 1_i64) { 428 } else { 430 });
        }
        428 => {
            return Some(451);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v108 = (((l.v102.wrapping_add(40_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v108 as i64) == 4_i64) { 431 } else { 432 });
        }
        431 => {
            l.v110 = ((l.v102.wrapping_add(48_i64)) as f64);
            return Some(449);
        }
        432 => {
            return Some(if ((l.v108 as i64) == 3_i64) { 433 } else { 434 });
        }
        433 => {
            l.v110 = ((l.v102.wrapping_add(48_i64)) as f64);
            return Some(448);
        }
        434 => {
            return Some(if ((l.v108 as i64) == 2_i64) { 435 } else { 439 });
        }
        435 => {
            l.v109 = (l.v102.wrapping_add(56_i64));
            return Some(if ((l.v102.wrapping_add(48_i64)) == 0_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(444);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(447);
        }
        439 => {
            return Some(if ((l.v102.wrapping_add(40_i64)) != -9223372036854775806_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part11(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a748c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(451);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.v109 = (l.v102.wrapping_add(56_i64));
            return Some(if ((l.v109 < 0_i64) && ((l.v102.wrapping_add(48_i64)) == 0_i64)) { 443 } else { 446 });
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v111 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v109, 0_i64]), 0_i64]) as i128);
            l.v110 = (((_mm_unpackhi_pd(&[(l.v111 as i64), (l.v111 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v111 as i64).wrapping_add(0_i64)))) as f64);
            return Some(450);
        }
        445 => {
            return Some(446);
        }
        446 => {
            return Some(447);
        }
        447 => {
            l.v110 = (l.v109 as f64);
            return Some(448);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v101 = (((l.v110 as i64).wrapping_mul(((33.33333333333334_f64).to_bits() as i64))) as f64);
            return Some(451);
        }
        451 => {
            l.v112 = (l.a1.wrapping_add(368_i64));
            return Some(if (l.v112 != 0_i64) { 452 } else { 476 });
        }
        452 => {
            l.v113 = (l.a1.wrapping_add(376_i64));
            return Some(453);
        }
        453 => {
            return Some(if true { 454 } else { 475 });
        }
        454 => {
            l.v114 = (4_i64.wrapping_mul((l.v112.wrapping_add(7182_i64))));
            l.v115 = -1_i64;
            return Some(455);
        }
        455 => {
            return Some(if (l.v114 == 0_i64) { 456 } else { 458 });
        }
        456 => {
            l.v115 = (l.v112.wrapping_add(7182_i64));
            return Some(471);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v116 = (((if ((l.v106 as i64) > (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v115)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v106 as i64) < (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v115)).wrapping_add(7140_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v115 = (l.v115 as i64).wrapping_add(1_i64) as i64;
            l.v114 = (l.v114 as i64).wrapping_sub(4_i64);
            return Some(if ((l.v116 as i64) == 1_i64) { 455 } else { 459 });
        }
        459 => {
            return Some(if ((l.v116 as i64) == 0_i64) { 460 } else { 470 });
        }
        460 => {
            l.v117 = ((l.v112.wrapping_add(((648_i64.wrapping_mul(l.v115)).wrapping_add(8_i64)))) as i8);
            return Some(if ((l.v100 as i64) >= 4_i64) { 461 } else { 463 });
        }
        461 => {
            return Some(480);
        }
        462 => {
            return Some(463);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(if ((l.v117 as i64) != 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(484);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v99 = l.a6;
            let _ = sub_a748c0(&[(l.src.wrapping_add(0_i64)), (l.v101 as i64), ((l.v279 as i64).wrapping_add(0_i64))]);
            l.a6 = l.v99;
            return Some(484);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(471);
        }
        471 => {
            l.v21 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v21 as i64) != 0_i64) { 472 } else { 474 });
        }
        472 => {
            return Some(475);
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.v112 = (l.v112.wrapping_add(((8_i64.wrapping_mul(l.v115)).wrapping_add(7184_i64))));
            return Some(453);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v117 = (0_i64 as i8);
            return Some(if ((l.v100 as i64) < 4_i64) { 477 } else { 479 });
        }
        477 => {
            return Some(464);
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

// split-helper 13/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part12(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a7ff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a87480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(if ((((l.v117 as i64) & 1_i64) | (if ((((l.v95.wrapping_add(2_i64)).wrapping_add(120_i64)).wrapping_add(9223372036854775806_i64)) < 3_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 481 } else { 483 });
        }
        481 => {
            return Some(468);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(484);
        }
        484 => {
            l.v95 = (l.v95 as i64).wrapping_add(5_i64);
            return Some(if (l.v95 == l.v96) { 485 } else { 487 });
        }
        485 => {
            let _ = sub_a87480(&[l.v98, l.v280, (l.v278 as i64), l.a6, ((l.v279 as i64).wrapping_add(0_i64))]);
            l._ret = (1_i64 as i8);
            return None;
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(399);
        }
        488 => {
            return Some(489);
        }
        489 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.a5 as i64) == 0_i64) { 490 } else { 492 });
        }
        490 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        491 => {
            return Some(492);
        }
        492 => {
            l.v82 = ((l.a4 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v82 as i64) == 4_i64) { 493 } else { 494 });
        }
        493 => {
            l.v84 = ((l.a4.wrapping_add(8_i64)) as f64);
            return Some(511);
        }
        494 => {
            return Some(if ((l.v82 as i64) == 3_i64) { 495 } else { 496 });
        }
        495 => {
            l.v84 = ((l.a4.wrapping_add(8_i64)) as f64);
            return Some(510);
        }
        496 => {
            return Some(if ((l.v82 as i64) == 2_i64) { 497 } else { 502 });
        }
        497 => {
            l.v83 = (l.a4.wrapping_add(16_i64));
            return Some(if ((l.a4.wrapping_add(8_i64)) != 0_i64) { 498 } else { 501 });
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v84 = (l.v83 as f64);
            return Some(512);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return Some(509);
        }
        502 => {
            return Some(if (l.a4 != -9223372036854775806_i64) { 503 } else { 505 });
        }
        503 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v83 = (l.a4.wrapping_add(16_i64));
            return Some(if ((l.v83 >= 0_i64) || ((l.a4.wrapping_add(8_i64)) != 0_i64)) { 506 } else { 508 });
        }
        506 => {
            return Some(499);
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v190 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v83, 0_i64]), 0_i64]) as i128);
            l.v84 = (((_mm_unpackhi_pd(&[(l.v190 as i64), (l.v190 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v190 as i64).wrapping_add(0_i64)))) as f64);
            return Some(510);
        }
        510 => {
            return Some(511);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(if ((l.a1.wrapping_add(488_i64)) == 0_i64) { 513 } else { 515 });
        }
        513 => {
            let _ = sub_a7ff20(&[(l.a1.wrapping_add(96_i64)), fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v84 as i64)])]), 1_i64, 0_i64]);
            l._ret = (1_i64 as i8);
            return None;
        }
        514 => {
            return Some(515);
        }
        515 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        516 => {
            return Some(517);
        }
        517 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.a2);
            l.v280 = l.a4;
            return Some(if ((l.a8 as i64) != 1_i64) { 518 } else { 523 });
        }
        518 => {
            l.v278 = ((((((l.v278 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as f64);
            l.v16 = (l.a1.wrapping_add(96_i64));
            return Some(if ((l.a1.wrapping_add(544_i64)) == -1_i64) { 519 } else { 521 });
        }
        519 => {
            return Some(740);
        }
        _ => None,
    }
}

// split-helper 14/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part13(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            return Some(545);
        }
        522 => {
            return Some(523);
        }
        523 => {
            l.v15 = (l.a1.wrapping_add(392_i64));
            l.v16 = (l.a1.wrapping_add(96_i64));
            return Some(if (l.v15 == 0_i64) { 524 } else { 530 });
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v278 = ((((((l.v278 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as f64);
            return Some(if ((l.a1.wrapping_add(544_i64)) == -1_i64) { 526 } else { 528 });
        }
        526 => {
            return Some(740);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(545);
        }
        529 => {
            return Some(530);
        }
        530 => {
            l.v17 = (l.a1.wrapping_add(400_i64));
            return Some(531);
        }
        531 => {
            l.v18 = (8_i64.wrapping_mul((l.v15.wrapping_add(450_i64))));
            l.v19 = -1_i64;
            return Some(532);
        }
        532 => {
            return Some(if (l.v18 == 0_i64) { 533 } else { 539 });
        }
        533 => {
            l.v19 = (l.v15.wrapping_add(450_i64));
            return Some(534);
        }
        534 => {
            l.v21 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v21 as i64) != 0_i64) { 535 } else { 537 });
        }
        535 => {
            return Some(525);
        }
        536 => {
            return Some(537);
        }
        537 => {
            l.v15 = (l.v15.wrapping_add(((8_i64.wrapping_mul(l.v19)).wrapping_add(456_i64))));
            return Some(531);
        }
        538 => {
            return Some(539);
        }
        539 => {
            l.v20 = (((if ((l.a9 as i64) > (l.v15.wrapping_add(((8_i64.wrapping_mul(l.v19)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a9 as i64) < (l.v15.wrapping_add(((8_i64.wrapping_mul(l.v19)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            l.v18 = (l.v18 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v20 as i64) == 1_i64) { 532 } else { 540 });
        }
        540 => {
            return Some(if ((l.v20 as i64) != 0_i64) { 541 } else { 543 });
        }
        541 => {
            return Some(534);
        }
        542 => {
            return Some(543);
        }
        543 => {
            l.v41 = ((l.v15.wrapping_add(((32_i64.wrapping_mul(l.v19)).wrapping_add(24_i64)))) as i32);
            l.v292 = ((((((l.v292 as i64) >> 32) << 32) | (((l.v41 as i64) as u32) as i64))) as u64);
            l.v41 = ((((((l.v41 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v278 = ((((((l.v278 as i64) >> 32) << 32) | (((l.v41 as i64) as u32) as i64))) as f64);
            return Some(if ((l.a1.wrapping_add(544_i64)) != -1_i64) { 544 } else { 739 });
        }
        544 => {
            return Some(545);
        }
        545 => {
            l.v283 = (l.a6 as f64);
            let _ = ((l.v298 as i64), 0_i64);
            l.v299 = 0_i64;
            l.v42 = malloc(&[1_i64]);
            return Some(if (l.v42 == 0_i64) { 546 } else { 548 });
        }
        546 => {
            return Some(730);
        }
        547 => {
            return Some(548);
        }
        548 => {
            let _ = (l.v42, 107_i64);
            let _ = ((l.v276.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v276.wrapping_add(1_i64)), l.v42);
            l.v277 = 1_i64;
            l.v43 = malloc(&[3_i64]);
            return Some(if (l.v43 == 0_i64) { 549 } else { 552 });
        }
        549 => {
            return Some(550);
        }
        550 => {
            let _ = sub_16c973(&[1_i64, 3_i64]);
            return Some(551);
        }
        551 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(552);
        }
        552 => {
            let _ = ((l.v43.wrapping_add(2_i64)), 103_i64);
            let _ = (l.v43, 29549_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v43);
            let _ = ((0_i64.wrapping_add(3_i64)), 3_i64);
            let _ = sub_c00d10(&[0_i64, (l.v298 as i64), l.v276, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 553 } else { 554 });
        }
        553 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(554);
        }
        554 => {
            l.v44 = malloc(&[2_i64]);
            return Some(if (l.v44 != 0_i64) { 555 } else { 736 });
        }
        555 => {
            let _ = (l.v44, 28783_i64);
            let _ = ((l.v276.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v276.wrapping_add(1_i64)), l.v44);
            l.v277 = 2_i64;
            return Some(if ((l.a3 as i64) != 0_i64) { 556 } else { 561 });
        }
        556 => {
            l.v45 = malloc(&[(l.a3 as i64)]);
            return Some(if (l.v45 == 0_i64) { 557 } else { 560 });
        }
        557 => {
            return Some(558);
        }
        558 => {
            let _ = sub_16c973(&[1_i64, (l.a3 as i64)]);
            return Some(733);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part14(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc80d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc89f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v46 = l.v45;
            let _ = memcpy(&[l.v45, (l.src.wrapping_add(0_i64)), (l.a3 as i64)]);
            return Some(562);
        }
        561 => {
            l.v46 = 1_i64;
            return Some(562);
        }
        562 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a3 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v46);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.a3 as i64));
            let _ = sub_c00d10(&[0_i64, (l.v298 as i64), l.v276, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 563 } else { 564 });
        }
        563 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(564);
        }
        564 => {
            l.v294 = l.v16;
            l.v47 = malloc(&[4_i64]);
            l.v50 = (l.a5 as i64);
            return Some(if (l.v47 != 0_i64) { 565 } else { 735 });
        }
        565 => {
            let _ = (l.v47, 1936159329_i64);
            let _ = ((l.v295 as i64), 4_i64);
            let _ = (((l.v295 as i64).wrapping_add(1_i64)), l.v47);
            l.v296 = 4_i64;
            l.v16 = (32_i64.wrapping_mul((l.a5 as i64)));
            return Some(if ((l.a5 as i64) == 0_i64) { 566 } else { 568 });
        }
        566 => {
            l.v52 = 0_i64;
            return Some(572);
        }
        567 => {
            return Some(568);
        }
        568 => {
            l.v293 = l.v12;
            l.v51 = malloc(&[(32_i64.wrapping_mul((l.a5 as i64)))]);
            return Some(if (l.v51 != 0_i64) { 569 } else { 732 });
        }
        569 => {
            l.v52 = l.v51;
            l.v53 = 0_i64;
            l.v54 = l.v280;
            return Some(570);
        }
        570 => {
            let _ = sub_fc80d0(&[0_i64, l.v54]);
            l.v49 = (0_i64 as i128);
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v52.wrapping_add(l.v53)), (l.v49 as i64));
            l.v53 = (l.v53 as i64).wrapping_add(32_i64);
            l.v54 = (l.v54 as i64).wrapping_add(40_i64);
            return Some(if (l.v16 != l.v53) { 570 } else { 571 });
        }
        571 => {
            l.v12 = l.v293;
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | (((l.a8 as i64) as u8) as i64)));
            l.v50 = (l.a5 as i64);
            return Some(572);
        }
        572 => {
            let _ = ((l.v276.wrapping_add(0_i64)), l.v50);
            let _ = ((l.v276.wrapping_add(1_i64)), l.v52);
            l.v277 = l.v50;
            let _ = sub_fc89f0(&[0_i64, l.v276, l.v48, (l.v49 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 573 } else { 574 });
        }
        573 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
            return Some(574);
        }
        574 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_c00d10(&[0_i64, (l.v298 as i64), (l.v295 as i64), 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 575 } else { 576 });
        }
        575 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(576);
        }
        576 => {
            return Some(if (l.v50 != 0_i64) { 577 } else { 580 });
        }
        577 => {
            l.v55 = 0_i64;
            return Some(578);
        }
        578 => {
            let _ = sub_f40b00(&[(l.v52.wrapping_add(l.v55))]);
            l.v55 = (l.v55 as i64).wrapping_add(32_i64);
            return Some(if (l.v16 != l.v55) { 578 } else { 579 });
        }
        579 => {
            let _ = free(&[l.v52]);
            return Some(580);
        }
        580 => {
            l.v56 = malloc(&[1_i64]);
            return Some(if (l.v56 != 0_i64) { 581 } else { 729 });
        }
        581 => {
            let _ = (l.v56, 110_i64);
            let _ = ((l.v276.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v276.wrapping_add(1_i64)), l.v56);
            l.v277 = 1_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v16 = l.v294;
            return Some(if (((((l.v279 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 582 } else { 583 });
        }
        582 => {
            l.v57 = (0_i64 as i8);
            return Some(584);
        }
        583 => {
            let _ = sub_1776f90(&[0_i64]);
            l.v57 = (2_i64 as i8);
            return Some(584);
        }
        584 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v57 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v279 as i64).wrapping_add(0_i64)));
            let _ = sub_c00d10(&[0_i64, (l.v298 as i64), l.v276, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 585 } else { 586 });
        }
        585 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(586);
        }
        586 => {
            l.v58 = malloc(&[3_i64]);
            return Some(if (l.v58 == 0_i64) { 587 } else { 589 });
        }
        587 => {
            return Some(550);
        }
        588 => {
            return Some(589);
        }
        589 => {
            let _ = ((l.v58.wrapping_add(2_i64)), 117_i64);
            let _ = (l.v58, 28537_i64);
            let _ = ((l.v276.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v276.wrapping_add(1_i64)), l.v58);
            l.v277 = 3_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), (2_i64.wrapping_mul((l.v13 & 1_i64))));
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.a9 as i64).wrapping_shr((31_i64 as u32))));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a9 as i64));
            let _ = sub_c00d10(&[0_i64, (l.v298 as i64), l.v276, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 590 } else { 591 });
        }
        590 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(591);
        }
        591 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)), (l.v298 as i64));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)), l.v299);
            l.v59 = (l.v12.wrapping_add(70_i64));
            return Some(if (l.v59 == (l.v12.wrapping_add(68_i64))) { 592 } else { 593 });
        }
        592 => {
            let _ = sub_21d450(&[(l.v12.wrapping_add(68_i64))]);
            return Some(593);
        }
        593 => {
            l.v60 = (l.v12.wrapping_add(69_i64));
            l.v61 = (32_i64.wrapping_mul(l.v59));
            let _ = ((l.v60.wrapping_add(l.v61)), 5_i64);
            l.v62 = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)) as i128);
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(1_i64)))), 0_i64);
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(16_i64)))), (l.v62 as i64));
            let _ = ((l.v12.wrapping_add(70_i64)), (l.v59.wrapping_add(1_i64)));
            let _ = (l.a6, (l.v283 as i64));
            l.v9 = ((l.a5 as i64) as u64);
            return Some(if ((l.a3 as i64) == 3_i64) { 594 } else { 596 });
        }
        594 => {
            return Some(744);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(if ((l.a3 as i64) != 2_i64) { 598 } else { 601 });
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.result = (0_i64 as i8);
            return Some(851);
        }
        _ => None,
    }
}

// split-helper 16/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part15(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a78b10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(if ((l.src.wrapping_add(0_i64)) == 11109_i64) { 602 } else { 607 });
        }
        602 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.v9 as i64) != 0_i64) { 603 } else { 605 });
        }
        603 => {
            let _ = sub_a78b10(&[l.v16]);
            return Some(847);
        }
        604 => {
            return Some(605);
        }
        605 => {
            return Some(851);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(if ((l.src.wrapping_add(0_i64)) != 11621_i64) { 608 } else { 701 });
        }
        608 => {
            return Some(if ((l.src.wrapping_add(0_i64)) != 29541_i64) { 609 } else { 664 });
        }
        609 => {
            return Some(if ((l.src.wrapping_add(0_i64)) != 25957_i64) { 610 } else { 612 });
        }
        610 => {
            return Some(599);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 0_i64) { 613 } else { 615 });
        }
        613 => {
            return Some(851);
        }
        614 => {
            return Some(615);
        }
        615 => {
            l.v38 = ((l.v280 ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v38 as i64) {
                0_i64 => 617, /* unrecovered variant at 0xfcb020 */
                _ => 651, /* unrecovered default arm at 0xfcb020 */
            });
        }
        616 => {
            return Some(617);
        }
        617 => {
            l.v40 = ((l.v280.wrapping_add(8_i64)) as i128);
            return Some(624);
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v40 = (0_i64 as i128);
            let _ = (((l.v40 as i64).wrapping_add(0_i64)), (l.v280.wrapping_add(8_i64)));
            return Some(624);
        }
        620 => {
            return Some(621);
        }
        621 => {
            l.v39 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v280.wrapping_add(8_i64)) != 0_i64) { 622 } else { 649 });
        }
        622 => {
            return Some(623);
        }
        623 => {
            l.v40 = (0_i64 as i128);
            let _ = (((l.v40 as i64).wrapping_add(0_i64)), l.v39);
            return Some(624);
        }
        624 => {
            return Some(if ((l.v9 as i64) == 1_i64) { 625 } else { 630 });
        }
        625 => {
            l.v221 = 0_i64;
            return Some(if (((l.v40 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 626 } else { 628 });
        }
        626 => {
            return Some(851);
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v13 = l.v12;
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), fmax(&[((0.0_f64).to_bits() as i64), ((l.v40 as i64).wrapping_add(0_i64))]));
            l.v223 = (fmin(&[((4294967295.0_f64).to_bits() as i64), ((l.v222 as i64).wrapping_add(0_i64))]) as i32);
            l.v224 = 0_i64;
            l.v225 = (0_i64 as i8);
            l.v226 = (__PAIR128__(&[1_i64, 0_i64]) as u128);
            return Some(643);
        }
        629 => {
            return Some(630);
        }
        630 => {
            l.v279 = ((l.v40 as i64) as i128);
            l.v13 = l.v12;
            return Some(631);
        }
        631 => {
            l.v227 = l.v280;
            let _ = sub_b765a0(&[0_i64]);
            l.v226 = (0_i64 as u128);
            return Some(if ((((l.v279 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) || (({ let _ = ({ l.v224 = (0_i64.wrapping_add(2_i64)); (l.v224 as i64) }); ((0_i64.wrapping_add(2_i64)) != 0_i64) }) && ((0_i64.wrapping_add(1_i64)) == 95_i64))) { 632 } else { 636 });
        }
        632 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 633 } else { 634 });
        }
        633 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(634);
        }
        634 => {
            l.result = (1_i64 as i8);
            l.v12 = l.v13;
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | (((l.a8 as i64) as u8) as i64)));
            return Some(851);
        }
        635 => {
            return Some(636);
        }
        636 => {
            l.v221 = 0_i64;
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), fmax(&[((0.0_f64).to_bits() as i64), ((l.v279 as i64).wrapping_add(0_i64))]));
            l.v237 = (fmin(&[((4294967295.0_f64).to_bits() as i64), ((l.v222 as i64).wrapping_add(0_i64))]) as f64);
            l.v223 = ((l.v237 as i64) as i32);
            return Some(if ((l.a5 as i64) < 3_i64) { 637 } else { 638 });
        }
        637 => {
            l.v225 = (0_i64 as i8);
            l.result = (1_i64 as i8);
            return Some(642);
        }
        638 => {
            let _ = (((l.v279 as i64).wrapping_add(0_i64)), (l.v237 as i64));
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), sub_b7f800(&[(l.v227.wrapping_add(80_i64))]));
            l.v221 = ((_mm_cmpord_sd(&[(l.v222 as i64), (l.v222 as i64)]).wrapping_add(0_i64)) & ((l.v222 as i64).wrapping_add(0_i64)));
            return Some(if ((l.a5 as i64) == 3_i64) { 639 } else { 640 });
        }
        639 => {
            l.v225 = (0_i64 as i8);
            return Some(641);
        }
        _ => None,
    }
}

// split-helper 17/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part16(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a748c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a87480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcafc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcd930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v272 = l.v221;
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), sub_b7f800(&[(l.v227.wrapping_add(120_i64))]));
            l.v221 = l.v272;
            l.v225 = (1_i64 as i8);
            return Some(641);
        }
        641 => {
            l.result = (1_i64 as i8);
            l.v223 = (((((l.v279 as i64).wrapping_add(0_i64)) as u32) as i64) as i32);
            return Some(642);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(if (((l.v225 as i64) & 1_i64) == 0_i64) { 644 } else { 645 });
        }
        644 => {
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(645);
        }
        645 => {
            l.v248 = l.v13;
            l.v13 = (l.v13.wrapping_add(312_i64));
            return Some(if (l.v13 == (l.v248.wrapping_add(37_i64))) { 646 } else { 647 });
        }
        646 => {
            l.v274 = l.v221;
            l.v263 = ((l.v223 as i64) as i32);
            let _ = (((l.v279 as i64).wrapping_add(0_i64)), ((l.v222 as i64).wrapping_add(0_i64)));
            let _ = sub_1a3f20(&[(l.v248.wrapping_add(37_i64))]);
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), ((l.v279 as i64).wrapping_add(0_i64)));
            l.v223 = ((l.v263 as i64) as i32);
            l.v221 = l.v274;
            l.result = (1_i64 as i8);
            return Some(647);
        }
        647 => {
            l.v249 = (l.v248.wrapping_add(38_i64));
            l.v250 = (48_i64.wrapping_mul(l.v13));
            let _ = ((l.v249.wrapping_add(l.v250)), (l.v226 as i64));
            let _ = ((l.v249.wrapping_add((l.v250.wrapping_add(16_i64)))), l.v224);
            let _ = ((l.v249.wrapping_add((l.v250.wrapping_add(24_i64)))), l.v221);
            let _ = ((l.v249.wrapping_add((l.v250.wrapping_add(32_i64)))), ((l.v222 as i64).wrapping_add(0_i64)));
            let _ = ((l.v249.wrapping_add((l.v250.wrapping_add(40_i64)))), (l.v223 as i64));
            let _ = ((l.v248.wrapping_add(39_i64)), (l.v13.wrapping_add(1_i64)));
            l.v12 = l.v248;
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | (((l.a8 as i64) as u8) as i64)));
            return Some(851);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(662);
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(if (l.v280 != -9223372036854775806_i64) { 652 } else { 657 });
        }
        652 => {
            return Some(if ((l.v9 as i64) == 1_i64) { 653 } else { 655 });
        }
        653 => {
            return Some(851);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v13 = l.v12;
            l.v279 = (-4616189618054758400_i64 as i128);
            return Some(631);
        }
        656 => {
            return Some(657);
        }
        657 => {
            l.v39 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v39 >= 0_i64) || ((l.v280.wrapping_add(8_i64)) != 0_i64)) { 658 } else { 660 });
        }
        658 => {
            return Some(623);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(662);
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v220 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v39, 0_i64]), 0_i64]) as i128);
            l.v40 = (_mm_unpackhi_pd(&[(l.v220 as i64), (l.v220 as i64)]) as i128);
            let _ = (((l.v40 as i64).wrapping_add(0_i64)), (((l.v40 as i64).wrapping_add(0_i64)).wrapping_add(((l.v220 as i64).wrapping_add(0_i64)))));
            return Some(624);
        }
        663 => {
            return Some(664);
        }
        664 => {
            l.result = (1_i64 as i8);
            return Some(if (((l.v9 as i64) == 0_i64) || (l.v280 != -9223372036854775801_i64)) { 665 } else { 667 });
        }
        665 => {
            return Some(851);
        }
        666 => {
            return Some(667);
        }
        667 => {
            l.v118 = l.v16;
            l.v119 = (l.v280.wrapping_add(16_i64));
            l.v120 = (l.v280.wrapping_add(24_i64));
            return Some(if ((l.v120 == 0_i64) || (((l.v119.wrapping_add(((40_i64.wrapping_mul(l.v120)).wrapping_sub(40_i64)))) != -9223372036854775801_i64) || ({ let _ = (if ({ let _ = ({ l.v121 = (l.v119.wrapping_add((40_i64.wrapping_mul(l.v120)))); (l.v121 as i64) }); ({ let _ = ({ l.v122 = (l.a6 as f64); (l.v122 as i64) }); ((l.v121.wrapping_sub(16_i64)) < 2_i64) }) }) { ({ l.v123 = 0_i64; (l.v123 as i64) }) } else { ({ l.v123 = ((l.v121.wrapping_sub(24_i64)).wrapping_add(40_i64)); (l.v123 as i64) }) }); ({ let _ = ({ l.v238 = sub_fcd930(&[l.v123]); (l.v238 as i64) }); ({ let _ = ({ let _ = l.a6; (l.v122 as i64) }); (l.v238 != 1_i64) }) }) }))) { 668 } else { 671 });
        }
        668 => {
            return Some(669);
        }
        669 => {
            let _ = sub_a87480(&[l.v118, l.v119, l.v120, l.a6, ((l.v279 as i64).wrapping_add(0_i64))]);
            return Some(847);
        }
        670 => {
            return Some(671);
        }
        671 => {
            l.v283 = ((l.v122 as i64) as f64);
            return Some(if ((l.v12.wrapping_add(68_i64)) == -1_i64) { 672 } else { 675 });
        }
        672 => {
            l.v247 = (((l.v239 as i64).wrapping_mul(((33.33333333333334_f64).to_bits() as i64))) as f64);
            return Some(673);
        }
        673 => {
            let _ = sub_a748c0(&[(l.v12.wrapping_add(62_i64)), (l.v247 as i64), ((l.v279 as i64).wrapping_add(0_i64))]);
            let _ = (l.a6, (l.v283 as i64));
            return Some(669);
        }
        674 => {
            return Some(675);
        }
        675 => {
            l.v270 = ((((l.v239 as i64) as u32) as i64) as i32);
            let _ = ((l.v295 as i64), 0_i64);
            l.v296 = 0_i64;
            l.v240 = malloc(&[1_i64]);
            return Some(if (l.v240 != 0_i64) { 676 } else { 699 });
        }
        676 => {
            let _ = (l.v240, 107_i64);
            let _ = ((l.v276.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v276.wrapping_add(1_i64)), l.v240);
            l.v277 = 1_i64;
            let _ = sub_fcafc0(&[0_i64, 0_i64, 3_i64, l.v241, l.v242, l.v243, (l.v270 as i64), (l.v275 as i64)]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 677 } else { 679 });
        }
        677 => {
            return Some(551);
        }
        678 => {
            return Some(679);
        }
        679 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_c00d10(&[0_i64, (l.v295 as i64), l.v276, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 680 } else { 681 });
        }
        _ => None,
    }
}

// split-helper 18/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part17(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(681);
        }
        681 => {
            l.v244 = malloc(&[1_i64]);
            return Some(if (l.v244 != 0_i64) { 682 } else { 698 });
        }
        682 => {
            let _ = (l.v244, 115_i64);
            let _ = ((l.v276.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v276.wrapping_add(1_i64)), l.v244);
            l.v277 = 1_i64;
            l.v245 = (((l.v271 as i64).wrapping_mul(((33.33333333333334_f64).to_bits() as i64))) as f64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if (((((l.v271 as i64).wrapping_mul(((33.33333333333334_f64).to_bits() as i64))).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 683 } else { 684 });
        }
        683 => {
            l.v246 = (0_i64 as i8);
            return Some(685);
        }
        684 => {
            let _ = sub_1776f90(&[0_i64]);
            l.v245 = (((l.v271 as i64).wrapping_mul(((33.33333333333334_f64).to_bits() as i64))) as f64);
            l.v246 = (2_i64 as i8);
            return Some(685);
        }
        685 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v246 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 2_i64);
            l.v273 = ((l.v245 as i64) as f64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v245 as i64));
            let _ = sub_c00d10(&[0_i64, (l.v295 as i64), l.v276, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 686 } else { 687 });
        }
        686 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(687);
        }
        687 => {
            l.v251 = malloc(&[1_i64]);
            return Some(if (l.v251 != 0_i64) { 688 } else { 697 });
        }
        688 => {
            let _ = (l.v251, 110_i64);
            let _ = ((l.v276.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v276.wrapping_add(1_i64)), l.v251);
            l.v277 = 1_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if (((((l.v279 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 689 } else { 690 });
        }
        689 => {
            l.v252 = (0_i64 as i8);
            return Some(691);
        }
        690 => {
            let _ = sub_1776f90(&[0_i64]);
            l.v252 = (2_i64 as i8);
            return Some(691);
        }
        691 => {
            l.v253 = (l.v13 as i8);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v252 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v279 as i64).wrapping_add(0_i64)));
            let _ = sub_c00d10(&[0_i64, (l.v295 as i64), l.v276, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 692 } else { 693 });
        }
        692 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(693);
        }
        693 => {
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)), (l.v295 as i64));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)), l.v296);
            l.v13 = l.v12;
            l.v254 = (l.v12.wrapping_add(70_i64));
            return Some(if (l.v254 == (l.v13.wrapping_add(544_i64))) { 694 } else { 695 });
        }
        694 => {
            let _ = sub_21d450(&[(l.v13.wrapping_add(544_i64))]);
            return Some(695);
        }
        695 => {
            l.v255 = (l.v13.wrapping_add(552_i64));
            l.v256 = (32_i64.wrapping_mul(l.v254));
            let _ = ((l.v255.wrapping_add(l.v256)), 5_i64);
            l.v257 = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)) as i128);
            let _ = ((l.v255.wrapping_add((l.v256.wrapping_add(1_i64)))), 0_i64);
            let _ = ((l.v255.wrapping_add((l.v256.wrapping_add(16_i64)))), (l.v257 as i64));
            let _ = ((l.v13.wrapping_add(560_i64)), (l.v254.wrapping_add(1_i64)));
            l.v12 = l.v13;
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | (((l.v253 as i64) as u8) as i64)));
            l.v247 = ((l.v273 as i64) as f64);
            return Some(673);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(730);
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 0_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(851);
        }
        703 => {
            return Some(704);
        }
        704 => {
            l.v85 = ((l.v280 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v85 as i64) == 4_i64) { 705 } else { 706 });
        }
        705 => {
            l.v87 = ((l.v280.wrapping_add(8_i64)) as f64);
            return Some(723);
        }
        706 => {
            return Some(if ((l.v85 as i64) == 3_i64) { 707 } else { 708 });
        }
        707 => {
            l.v87 = ((l.v280.wrapping_add(8_i64)) as f64);
            return Some(722);
        }
        708 => {
            return Some(if ((l.v85 as i64) == 2_i64) { 709 } else { 714 });
        }
        709 => {
            l.v86 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v280.wrapping_add(8_i64)) != 0_i64) { 710 } else { 713 });
        }
        710 => {
            return Some(711);
        }
        711 => {
            l.v87 = (l.v86 as f64);
            return Some(724);
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(721);
        }
        714 => {
            return Some(if (l.v280 != -9223372036854775806_i64) { 715 } else { 717 });
        }
        715 => {
            return Some(851);
        }
        716 => {
            return Some(717);
        }
        717 => {
            l.v86 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v86 >= 0_i64) || ((l.v280.wrapping_add(8_i64)) != 0_i64)) { 718 } else { 720 });
        }
        718 => {
            return Some(711);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part18(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a7ff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcd930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            l.v191 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v86, 0_i64]), 0_i64]) as i128);
            l.v87 = (((_mm_unpackhi_pd(&[(l.v191 as i64), (l.v191 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v191 as i64).wrapping_add(0_i64)))) as f64);
            return Some(722);
        }
        722 => {
            return Some(723);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(if ((l.v12.wrapping_add(488_i64)) == 0_i64) { 725 } else { 727 });
        }
        725 => {
            let _ = sub_a7ff20(&[l.v16, fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v87 as i64)])]), 1_i64, 0_i64]);
            return Some(847);
        }
        726 => {
            return Some(727);
        }
        727 => {
            return Some(851);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(730);
        }
        730 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(550);
        }
        731 => {
            return Some(732);
        }
        732 => {
            return Some(733);
        }
        733 => {
            let _ = sub_16c973(&[8_i64, l.v16]);
            l._ret = (sub_fcd930(&[l.v264]) as i8);
            return None;
        }
        734 => {
            return Some(735);
        }
        735 => {
            return Some(737);
        }
        736 => {
            let _ = sub_16c973(&[1_i64, 2_i64]);
            return Some(737);
        }
        737 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            return Some(558);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(if ((l.a3 as i64) != 3_i64) { 741 } else { 743 });
        }
        741 => {
            return Some(597);
        }
        742 => {
            return Some(743);
        }
        743 => {
            return Some(744);
        }
        744 => {
            l.v63 = l.v16;
            l.v64 = (l.src.wrapping_add(0_i64));
            return Some(if (bcmp(&[(l.src.wrapping_add(0_i64)), 0_i64, 3_i64]) == 0_i64) { 745 } else { 800 });
        }
        745 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.v9 as i64) == 0_i64) { 746 } else { 748 });
        }
        746 => {
            return Some(851);
        }
        747 => {
            return Some(748);
        }
        748 => {
            l.v74 = ((l.v280 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v74 as i64) == 4_i64) { 749 } else { 751 });
        }
        749 => {
            l.v77 = (l.v13 as u8);
            l.v78 = ((l.v280.wrapping_add(8_i64)) as f64);
            l.v75 = l.v63;
            return Some(755);
        }
        750 => {
            return Some(751);
        }
        751 => {
            l.v75 = l.v63;
            return Some(if ((l.v74 as i64) != 3_i64) { 752 } else { 798 });
        }
        752 => {
            return Some(if ((l.v74 as i64) == 2_i64) { 753 } else { 789 });
        }
        753 => {
            l.v76 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v280.wrapping_add(8_i64)) != 0_i64) { 754 } else { 788 });
        }
        754 => {
            l.v77 = (l.v13 as u8);
            l.v78 = (l.v76 as f64);
            return Some(755);
        }
        755 => {
            l.v209 = 9223372036854775807_i64;
            return Some(if ((l.v78 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 756 } else { 757 });
        }
        756 => {
            l.v209 = (l.v78 as i64);
            return Some(757);
        }
        757 => {
            l.v13 = l.v209;
            return Some(758);
        }
        758 => {
            return Some(if ((l.a5 as i64) == 1_i64) { 759 } else { 762 });
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part19(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a7ca00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | (((l.v77 as i64) as u8) as i64)));
            return Some(851);
        }
        761 => {
            return Some(762);
        }
        762 => {
            l.v210 = (((l.v280.wrapping_add(40_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v210 as i64) {
                0_i64 => 764, /* unrecovered variant at 0xfcb020 */
                _ => 778, /* unrecovered default arm at 0xfcb020 */
            });
        }
        763 => {
            return Some(764);
        }
        764 => {
            l.v212 = ((l.v280.wrapping_add(48_i64)) as f64);
            return Some(771);
        }
        765 => {
            return Some(766);
        }
        766 => {
            l.v212 = ((l.v280.wrapping_add(48_i64)) as f64);
            return Some(771);
        }
        767 => {
            return Some(768);
        }
        768 => {
            l.v211 = (l.v280.wrapping_add(56_i64));
            return Some(if ((l.v280.wrapping_add(48_i64)) != 0_i64) { 769 } else { 776 });
        }
        769 => {
            return Some(770);
        }
        770 => {
            l.v212 = (l.v211 as f64);
            return Some(771);
        }
        771 => {
            return Some(if ((l.a5 as i64) == 2_i64) { 772 } else { 773 });
        }
        772 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            l.v282 = (l.v285 as i64);
            let _ = (0_i64, __PAIR128__(&[(0_i64.wrapping_add(1_i64)), -9223372036854775808_i64]));
            return Some(774);
        }
        773 => {
            l.v268 = ((l.v212 as i64) as f64);
            let _ = sub_613a90(&[0_i64, (l.v280.wrapping_add(80_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_b749a0(&[0_i64]);
            l.v212 = ((l.v268 as i64) as f64);
            return Some(774);
        }
        774 => {
            l.v214 = ((l.v77 as i64) & (if (l.v13 == (l.a9 as i64)) { 1_i64 } else { 0_i64 }));
            l.v215 = l.v13;
            l.v13 = (((((l.v13 as i64) >> 8) << 8) | (((l.v77 as i64) as u8) as i64)));
            let _ = sub_a7ca00(&[l.v75, l.v215, fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v212 as i64)])]), 0_i64, l.v214]);
            let _ = sub_b749a0(&[0_i64]);
            return Some(847);
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(786);
        }
        777 => {
            return Some(778);
        }
        778 => {
            return Some(if ((l.v280.wrapping_add(40_i64)) != -9223372036854775806_i64) { 779 } else { 781 });
        }
        779 => {
            return Some(760);
        }
        780 => {
            return Some(781);
        }
        781 => {
            l.v211 = (l.v280.wrapping_add(56_i64));
            return Some(if ((l.v211 >= 0_i64) || ((l.v280.wrapping_add(48_i64)) != 0_i64)) { 782 } else { 784 });
        }
        782 => {
            return Some(770);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(786);
        }
        785 => {
            return Some(786);
        }
        786 => {
            l.v213 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v211, 0_i64]), 0_i64]) as i128);
            l.v212 = (((_mm_unpackhi_pd(&[(l.v213 as i64), (l.v213 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v213 as i64).wrapping_add(0_i64)))) as f64);
            return Some(771);
        }
        787 => {
            return Some(788);
        }
        788 => {
            l.v77 = (l.v13 as u8);
            return Some(796);
        }
        789 => {
            l.v77 = (l.v13 as u8);
            l.v13 = -1_i64;
            return Some(if (l.v280 != -9223372036854775806_i64) { 790 } else { 792 });
        }
        790 => {
            return Some(758);
        }
        791 => {
            return Some(792);
        }
        792 => {
            l.v76 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v76 >= 0_i64) || ((l.v280.wrapping_add(8_i64)) != 0_i64)) { 793 } else { 795 });
        }
        793 => {
            l.v78 = (l.v76 as f64);
            return Some(755);
        }
        794 => {
            return Some(795);
        }
        795 => {
            return Some(796);
        }
        796 => {
            l.v208 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v76, 0_i64]), 0_i64]) as i128);
            l.v78 = (((_mm_unpackhi_pd(&[(l.v208 as i64), (l.v208 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v208 as i64).wrapping_add(0_i64)))) as f64);
            return Some(755);
        }
        797 => {
            return Some(798);
        }
        798 => {
            l.v77 = (l.v13 as u8);
            l.v78 = ((l.v280.wrapping_add(8_i64)) as f64);
            return Some(755);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part20(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(if (bcmp(&[l.v64, 0_i64, 3_i64]) != 0_i64) { 801 } else { 803 });
        }
        801 => {
            return Some(599);
        }
        802 => {
            return Some(803);
        }
        803 => {
            l.result = (1_i64 as i8);
            return Some(if ((l.v9 as i64) != 0_i64) { 804 } else { 850 });
        }
        804 => {
            l.v88 = ((l.v280 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v88 as i64) == 4_i64) { 805 } else { 807 });
        }
        805 => {
            l.v91 = ((l.v280.wrapping_add(8_i64)) as f64);
            l.v89 = l.v63;
            return Some(823);
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v89 = l.v63;
            return Some(if ((l.v88 as i64) == 3_i64) { 808 } else { 810 });
        }
        808 => {
            l.v91 = ((l.v280.wrapping_add(8_i64)) as f64);
            return Some(823);
        }
        809 => {
            return Some(810);
        }
        810 => {
            return Some(if ((l.v88 as i64) == 2_i64) { 811 } else { 817 });
        }
        811 => {
            l.v90 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v280.wrapping_add(8_i64)) != 0_i64) { 812 } else { 814 });
        }
        812 => {
            return Some(822);
        }
        813 => {
            return Some(814);
        }
        814 => {
            return Some(815);
        }
        815 => {
            l.v193 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v90, 0_i64]), 0_i64]) as i128);
            l.v91 = (((_mm_unpackhi_pd(&[(l.v193 as i64), (l.v193 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v193 as i64).wrapping_add(0_i64)))) as f64);
            return Some(823);
        }
        816 => {
            return Some(817);
        }
        817 => {
            l.v192 = -1_i64;
            return Some(if (l.v280 == -9223372036854775806_i64) { 818 } else { 826 });
        }
        818 => {
            l.v90 = (l.v280.wrapping_add(16_i64));
            return Some(if ((l.v90 < 0_i64) && ((l.v280.wrapping_add(8_i64)) == 0_i64)) { 819 } else { 821 });
        }
        819 => {
            return Some(815);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(822);
        }
        822 => {
            l.v91 = (l.v90 as f64);
            return Some(823);
        }
        823 => {
            l.v194 = 9223372036854775807_i64;
            return Some(if ((l.v91 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 824 } else { 825 });
        }
        824 => {
            l.v194 = (l.v91 as i64);
            return Some(825);
        }
        825 => {
            l.v192 = l.v194;
            return Some(826);
        }
        826 => {
            return Some(if ((l.v9 as i64) != 1_i64) { 827 } else { 849 });
        }
        827 => {
            l.v195 = (l.v280.wrapping_add(40_i64));
            l.v196 = ((l.v195 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v195 ^ -9223372036854775808_i64) == 4_i64) { 828 } else { 830 });
        }
        828 => {
            l.v198 = ((l.v280.wrapping_add(48_i64)) as f64);
            return Some(846);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(if ((l.v196 as i64) == 3_i64) { 831 } else { 833 });
        }
        831 => {
            l.v198 = ((l.v280.wrapping_add(48_i64)) as f64);
            return Some(846);
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(if ((l.v196 as i64) == 2_i64) { 834 } else { 840 });
        }
        834 => {
            l.v197 = (l.v280.wrapping_add(56_i64));
            return Some(if ((l.v280.wrapping_add(48_i64)) != 0_i64) { 835 } else { 837 });
        }
        835 => {
            return Some(845);
        }
        836 => {
            return Some(837);
        }
        837 => {
            return Some(838);
        }
        838 => {
            l.v219 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[l.v197, 0_i64]), 0_i64]) as i128);
            l.v198 = (((_mm_unpackhi_pd(&[(l.v219 as i64), (l.v219 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v219 as i64).wrapping_add(0_i64)))) as f64);
            return Some(846);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/22 | addr=0xfcb020 | source=crates/kr-sim/src/game/ents.rs:268 | blocks=840..876
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fcb020_part21(l: &mut LocalsFCB020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a7e520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(if (l.v195 == -9223372036854775806_i64) { 841 } else { 848 });
        }
        841 => {
            l.v197 = (l.v280.wrapping_add(56_i64));
            return Some(if ((l.v197 < 0_i64) && ((l.v280.wrapping_add(48_i64)) == 0_i64)) { 842 } else { 844 });
        }
        842 => {
            return Some(838);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(845);
        }
        845 => {
            l.v198 = (l.v197 as f64);
            return Some(846);
        }
        846 => {
            let _ = sub_a7e520(&[l.v89, l.v192, fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v198 as i64)])])]);
            return Some(847);
        }
        847 => {
            l.result = (1_i64 as i8);
            return Some(848);
        }
        848 => {
            return Some(849);
        }
        849 => {
            return Some(850);
        }
        850 => {
            return Some(851);
        }
        851 => {
            return Some(if (((l.v13 & 1_i64) == 0_i64) || (({ l.v258 = (l.v12.wrapping_add(49_i64)); (l.v258 as i64) }) == 0_i64)) { 852 } else { 858 });
        }
        852 => {
            return Some(853);
        }
        853 => {
            return Some(if ((((l.v278 as i64) as u8) as i64) == 0_i64) { 854 } else { 856 });
        }
        854 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        855 => {
            return Some(856);
        }
        856 => {
            return Some(873);
        }
        857 => {
            return Some(858);
        }
        858 => {
            l.v259 = (l.v12.wrapping_add(50_i64));
            return Some(859);
        }
        859 => {
            l.v260 = (8_i64.wrapping_mul((l.v258.wrapping_add(450_i64))));
            l.v261 = -1_i64;
            return Some(860);
        }
        860 => {
            return Some(if (l.v260 == 0_i64) { 861 } else { 867 });
        }
        861 => {
            l.v261 = (l.v258.wrapping_add(450_i64));
            return Some(862);
        }
        862 => {
            l.v21 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v21 as i64) != 0_i64) { 863 } else { 865 });
        }
        863 => {
            return Some(853);
        }
        864 => {
            return Some(865);
        }
        865 => {
            l.v258 = (l.v258.wrapping_add(((8_i64.wrapping_mul(l.v261)).wrapping_add(456_i64))));
            return Some(859);
        }
        866 => {
            return Some(867);
        }
        867 => {
            l.v262 = (((if ((l.a9 as i64) > (l.v258.wrapping_add(((8_i64.wrapping_mul(l.v261)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.a9 as i64) < (l.v258.wrapping_add(((8_i64.wrapping_mul(l.v261)).wrapping_add(368_i64))))) { 1_i64 } else { 0_i64 }))) as i8);
            l.v261 = (l.v261 as i64).wrapping_add(1_i64) as i64;
            l.v260 = (l.v260 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v262 as i64) == 1_i64) { 860 } else { 868 });
        }
        868 => {
            return Some(if ((l.v262 as i64) != 0_i64) { 869 } else { 871 });
        }
        869 => {
            return Some(862);
        }
        870 => {
            return Some(871);
        }
        871 => {
            return Some(if (((if ((l.v292 as i64) != (l.v258.wrapping_add(((32_i64.wrapping_mul(l.v261)).wrapping_add(24_i64))))) { 1_i64 } else { 0_i64 }) & (((l.v278 as i64) as u8) as i64)) != 0_i64) { 872 } else { 874 });
        }
        872 => {
            return Some(873);
        }
        873 => {
            let _ = ((l.v12.wrapping_add(824_i64)), 1_i64);
            return Some(874);
        }
        874 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        875 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfcb020 | size=10498B | source=crates/kr-sim/src/game/ents.rs:268
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fcb020(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: u64, mut a6: i64, mut a7: f64, mut a8: i32, mut a9: u32) -> i8 {
    let mut l = LocalsFCB020 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        result: 0_i8,
        src: 0_i64,
        v100: 0_u64,
        v101: 0.0_f64,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_i64,
        v105: 0.0_f64,
        v106: 0_u32,
        v107: 0_i128,
        v108: 0_u64,
        v109: 0_i64,
        v110: 0.0_f64,
        v111: 0_i128,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i8,
        v117: 0_i8,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0.0_f64,
        v123: 0_i64,
        v124: 0_u64,
        v125: 0_i32,
        v126: 0_i64,
        v127: 0_u64,
        v128: 0_i64,
        v129: 0_i8,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_u32,
        v136: 0.0_f64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0.0_f64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_u64,
        v144: 0_u64,
        v145: 0_u64,
        v146: 0_u64,
        v147: 0_u64,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_i64,
        v150: 0_u64,
        v151: 0_u64,
        v152: 0_u64,
        v153: 0_u64,
        v154: 0_u64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i8,
        v165: 0_i32,
        v166: 0_i32,
        v168: 0_i64,
        v169: 0.0_f64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i32,
        v176: 0_i128,
        v177: 0_i64,
        v178: 0_u64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0.0_f64,
        v181: 0.0_f64,
        v182: 0_i32,
        v183: 0_i128,
        v184: 0_i64,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_u64,
        v188: 0_i64,
        v189: 0.0_f64,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i128,
        v192: 0_i64,
        v193: 0_i128,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_i64,
        v198: 0.0_f64,
        v199: 0_i128,
        v20: 0_i8,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0.0_f64,
        v207: 0_i64,
        v208: 0_i128,
        v209: 0_i64,
        v21: false,
        v210: 0_u64,
        v211: 0_i64,
        v212: 0.0_f64,
        v213: 0_i128,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i8,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v220: 0_i128,
        v221: 0_i64,
        v222: 0_i128,
        v223: 0_i32,
        v224: 0_i64,
        v225: 0_i8,
        v226: 0_u128,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0.0_f64,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0.0_f64,
        v238: 0_i64,
        v239: 0.0_f64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0.0_f64,
        v246: 0_i8,
        v247: 0.0_f64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i8,
        v253: 0_i8,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i128,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0.0_f64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i8,
        v263: 0_i32,
        v264: 0_i64,
        v266: 0_i64,
        v267: 0.0_f64,
        v268: 0.0_f64,
        v269: 0.0_f64,
        v27: 0.0_f64,
        v270: 0_i32,
        v271: 0.0_f64,
        v272: 0_i64,
        v273: 0.0_f64,
        v274: 0_i64,
        v275: 0_i32,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0.0_f64,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i64,
        v282: 0_i64,
        v283: 0.0_f64,
        v285: 0_i128,
        v286: 0_i128,
        v287: 0_i128,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_i64,
        v290: 0_i128,
        v292: 0_u64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i128,
        v296: 0_i64,
        v297: 0_u64,
        v298: 0_i128,
        v299: 0_i64,
        v30: 0_i64,
        v301: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_u64,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i128,
        v41: 0_i32,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i128,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i8,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0.0_f64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_u8,
        v78: 0.0_f64,
        v79: 0_u64,
        v80: 0_i64,
        v81: 0.0_f64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0.0_f64,
        v85: 0_u64,
        v86: 0_i64,
        v87: 0.0_f64,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0.0_f64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fcb020_part0(&mut l, _pc),
            1 => sub_fcb020_part1(&mut l, _pc),
            2 => sub_fcb020_part2(&mut l, _pc),
            3 => sub_fcb020_part3(&mut l, _pc),
            4 => sub_fcb020_part4(&mut l, _pc),
            5 => sub_fcb020_part5(&mut l, _pc),
            6 => sub_fcb020_part6(&mut l, _pc),
            7 => sub_fcb020_part7(&mut l, _pc),
            8 => sub_fcb020_part8(&mut l, _pc),
            9 => sub_fcb020_part9(&mut l, _pc),
            10 => sub_fcb020_part10(&mut l, _pc),
            11 => sub_fcb020_part11(&mut l, _pc),
            12 => sub_fcb020_part12(&mut l, _pc),
            13 => sub_fcb020_part13(&mut l, _pc),
            14 => sub_fcb020_part14(&mut l, _pc),
            15 => sub_fcb020_part15(&mut l, _pc),
            16 => sub_fcb020_part16(&mut l, _pc),
            17 => sub_fcb020_part17(&mut l, _pc),
            18 => sub_fcb020_part18(&mut l, _pc),
            19 => sub_fcb020_part19(&mut l, _pc),
            20 => sub_fcb020_part20(&mut l, _pc),
            21 => sub_fcb020_part21(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xfce1c0 | source=crates/kr-sim/src/game/ents.rs:519 | blocks=112 | chunks=3
#[allow(dead_code)]
struct LocalsFCE1C0 {
    a1: i64,
    a2: i64,
    result: i64,
    src: i64,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: i64,
    v16: u32,
    v17: i64,
    v18: u32,
    v19: u32,
    v20: bool,
    v21: u64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: f64,
    v28: i64,
    v29: u64,
    v30: i8,
    v31: i64,
    v32: u64,
    v33: i64,
    v34: f64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: i64,
    v4: i8,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i128,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: i64,
    v6: u64,
    v7: u64,
    v8: i64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xfce1c0 | source=crates/kr-sim/src/game/ents.rs:519 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fce1c0_part0(l: &mut LocalsFCE1C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.result = (l.a2.wrapping_add(64_i64));
            l.v4 = (l.a2 as i8);
            l.v5 = (l.a2.wrapping_add(8_i64));
            l.v6 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(1);
        }
        1 => {
            return Some(if (l.result == 0_i64) { 2 } else { 4 });
        }
        2 => {
            let _ = (l.a1, -1_i64);
            l._ret = l.result;
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = ((l.a2.wrapping_add(64_i64)), ((l.result.wrapping_neg()).wrapping_neg()));
            return Some(if (((l.v4 as i64) & 1_i64) == 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(6);
        }
        6 => {
            return Some(if (l.v5 != 0_i64) { 7 } else { 12 });
        }
        7 => {
            l.v7 = ((l.a2.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v6 as i64) < (l.v5.wrapping_add(3591_i64))) { 8 } else { 10 });
        }
        8 => {
            return Some(31);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(35);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v5 = (l.a2.wrapping_add(16_i64));
            return Some(if ((l.v6 as i64) != 0_i64) { 13 } else { 28 });
        }
        13 => {
            return Some(if (((l.v6 as i64) & 7_i64) == 0_i64) { 14 } else { 22 });
        }
        14 => {
            l.v11 = ((l.v6 as i64) as u64);
            return Some(if ((l.v6 as i64) < 8_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(29);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v5 = ((((((((l.v5.wrapping_add(898_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v11 = ((l.v11 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 18 } else { 20 });
        }
        20 => {
            return Some(29);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v10 = 0_i64;
            return Some(23);
        }
        23 => {
            l.v5 = (l.v5.wrapping_add(898_i64));
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v6 as i64) & 7_i64) != l.v10) { 23 } else { 24 });
        }
        24 => {
            l.v11 = (((l.v6 as i64).wrapping_sub(l.v10)) as u64);
            return Some(if ((l.v6 as i64) >= 8_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(19);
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
            let _ = (l.a2, 1_i64);
            l.v6 = (0_i64 as u64);
            l.v7 = (0_i64 as u64);
            return Some(if ((l.v5.wrapping_add(3591_i64)) != 0_i64) { 30 } else { 33 });
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v8 = l.v5;
            l.v9 = ((l.v6 as i64) as u64);
            return Some(39);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v8 = l.v5;
            return Some(if (l.v5 == 0_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(37);
        }
        37 => {
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as u64;
            l.v9 = ((l.v5.wrapping_add(3590_i64)) as u64);
            l.v5 = l.v5;
            return Some(if ((l.v9 as i64) >= (l.v8.wrapping_add(3591_i64))) { 34 } else { 38 });
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(if ((l.v7 as i64) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xfce1c0 | source=crates/kr-sim/src/game/ents.rs:519 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fce1c0_part1(l: &mut LocalsFCE1C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcefe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v6 = (((l.v9 as i64).wrapping_add(1_i64)) as u64);
            l.v5 = l.v8;
            return Some(58);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v12 = (l.v8.wrapping_add(((l.v9 as i64).wrapping_add(899_i64))));
            return Some(if (((l.v7 as i64) & 7_i64) != 0_i64) { 43 } else { 53 });
        }
        43 => {
            l.v13 = 0_i64;
            return Some(44);
        }
        44 => {
            l.v5 = l.v12;
            l.v12 = (l.v12.wrapping_add(7184_i64));
            l.v13 = (l.v13 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v7 as i64) & 7_i64) != l.v13) { 44 } else { 45 });
        }
        45 => {
            l.v14 = (((l.v7 as i64).wrapping_sub(l.v13)) as u64);
            return Some(if ((l.v7 as i64) < 8_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(57);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v5 = (((((((l.v12.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v12 = (l.v5.wrapping_add(898_i64));
            l.v14 = ((l.v14 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v14 as i64) != 0_i64) { 49 } else { 51 });
        }
        51 => {
            return Some(57);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v14 = ((l.v7 as i64) as u64);
            return Some(if ((l.v7 as i64) >= 8_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(50);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v6 = (0_i64 as u64);
            return Some(58);
        }
        58 => {
            l.v15 = (81_i64.wrapping_mul((l.v9 as i64)));
            let _ = ((l.a2.wrapping_add(8_i64)), l.v5);
            let _ = ((l.a2.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(24_i64)), (l.v6 as i64));
            l.v4 = (1_i64 as i8);
            return Some(if (((l.v8.wrapping_add(((81_i64.wrapping_mul((l.v9 as i64))).wrapping_add(8_i64)))) != 1_i64) || (((l.v8.wrapping_add((l.v15.wrapping_add(81_i64)))) & 1_i64) == 0_i64)) { 1 } else { 59 });
        }
        59 => {
            l.v16 = ((l.v8.wrapping_add(((l.v9 as i64).wrapping_add(1784_i64)))) as u32);
            l.v17 = 10_i64;
            l.v18 = ((l.v16 as i64) as u32);
            return Some(if ((l.v16 as i64) >= 1000_i64) { 60 } else { 63 });
        }
        60 => {
            l.v19 = ((l.v16 as i64) as u32);
            return Some(61);
        }
        61 => {
            l.v18 = (({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v19 as i64).wrapping_div(_d) } }) as u32);
            let _ = ((l.v38.wrapping_add(l.v17)), _mm_cvtsi128_si32(&[_mm_insert_epi16(&[({ let _ = _mm_cvtsi32_si128(&[(0_i64.wrapping_add(((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v19 as i64).wrapping_rem(_d) } }))).wrapping_shr((19_i64 as u32)))))]); ({ let _ = (0_i64.wrapping_add((({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v19 as i64).wrapping_rem(_d) } }).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v19 as i64).wrapping_rem(_d) } }))).wrapping_shr((16_i64 as u32))).wrapping_shr((3_i64 as u32))))))))); 1_i64 }) })])]));
            l.v17 = (l.v17 as i64).wrapping_sub(4_i64);
            l.v20 = ((if ((l.v19 as i64) <= (0_i64.wrapping_add(11_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // v19 /= 0x2710u;
            return Some(if (!((l.v20 as i64) != 0_i64)) { 61 } else { 62 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if ((l.v18 as i64) > 9_i64) { 64 } else { 65 });
        }
        64 => {
            let _ = ((l.v38.wrapping_add((l.v17.wrapping_add(2_i64)))), (0_i64.wrapping_add(({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v18 as i64).wrapping_rem(_d) } }))));
            l.v17 = (l.v17 as i64).wrapping_sub(2_i64);
            l.v18 = (((5243_i64.wrapping_mul(((l.v18 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((17_i64 as u32))) as u32);
            return Some(65);
        }
        65 => {
            return Some(if (((l.v16 as i64) == 0_i64) || ((l.v18 as i64) != 0_i64)) { 66 } else { 72 });
        }
        66 => {
            l.v23 = (l.v38.wrapping_add((l.v17.wrapping_add(3_i64))));
            let _ = ((l.v38.wrapping_add((l.v17.wrapping_add(3_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(((l.v18 as i64) & 15_i64))).wrapping_add(1_i64)))));
            l.v21 = ((11_i64.wrapping_sub(l.v17)) as u64);
            return Some(67);
        }
        67 => {
            l.v24 = malloc(&[(l.v21 as i64)]);
            return Some(if (l.v24 != 0_i64) { 68 } else { 70 });
        }
        68 => {
            l.v22 = l.v24;
            let _ = memcpy(&[l.v24, l.v23, (l.v21 as i64)]);
            return Some(76);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(110);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v21 = ((10_i64.wrapping_sub(l.v17)) as u64);
            l.v22 = 1_i64;
            return Some(if (l.v17 != 10_i64) { 73 } else { 75 });
        }
        73 => {
            l.v23 = (l.src.wrapping_add(l.v17));
            return Some(67);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = ((l.v44 as i64), 0_i64);
            l.v45 = 0_i64;
            l.v25 = malloc(&[1_i64]);
            return Some(if (l.v25 == 0_i64) { 77 } else { 79 });
        }
        77 => {
            return Some(108);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v26 = (l.v8.wrapping_add((l.v15.wrapping_add(1_i64))));
            let _ = (l.v25, 112_i64);
            l.v46 = 1_i64;
            l.v47 = l.v25;
            l.v48 = 1_i64;
            l.v27 = (sub_fcefe0(&[l.src, (l.v26.wrapping_add(8_i64))]) as f64);
            let _ = sub_fc8460(&[(l.v40 as i64), l.src, (l.v27 as i64)]);
            return Some(if ((l.v40 as i64) == 255_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xfce1c0 | source=crates/kr-sim/src/game/ents.rs:519 | blocks=80..112
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fce1c0_part2(l: &mut LocalsFCE1C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fce880 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fcefe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(101);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v43 = ((l.v41 as i64) as i128);
            l.v42 = ((l.v40 as i64) as i128);
            let _ = sub_c00d10(&[(l.v40 as i64), (l.v44 as i64), l.v46, (l.v42 as i64)]);
            return Some(if ((l.v40 as i64) != 255_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = sub_f40b00(&[(l.v40 as i64)]);
            return Some(84);
        }
        84 => {
            let _ = sub_f40b00(&[l.src]);
            l.v28 = malloc(&[3_i64]);
            return Some(if (l.v28 == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(109);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = ((l.v28.wrapping_add(2_i64)), 116_i64);
            let _ = (l.v28, 29299_i64);
            let _ = ((l.v42 as i64), 3_i64);
            let _ = (((l.v42 as i64).wrapping_add(1_i64)), l.v28);
            let _ = ((l.v43 as i64), 3_i64);
            return Some(if ((l.v26.wrapping_add(28_i64)) == 1_i64) { 88 } else { 92 });
        }
        88 => {
            l.v29 = ((l.v26.wrapping_add(15_i64)) as u64);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            return Some(if ((((l.v29 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 89 } else { 90 });
        }
        89 => {
            l.v30 = (0_i64 as i8);
            return Some(91);
        }
        90 => {
            l.v49 = ((l.v29 as i64) as u64);
            let _ = sub_1776f90(&[l.src]);
            l.v29 = ((l.v49 as i64) as u64);
            l.v30 = (2_i64 as i8);
            return Some(91);
        }
        91 => {
            return Some(93);
        }
        92 => {
            l.v30 = (0_i64 as i8);
            return Some(93);
        }
        93 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), (l.v30 as i64));
            let _ = ((l.src.wrapping_add(1_i64)), 2_i64);
            let _ = ((l.src.wrapping_add(2_i64)), (l.v29 as i64));
            let _ = sub_c00d10(&[(l.v40 as i64), (l.v44 as i64), (l.v42 as i64), l.src]);
            return Some(if ((l.v40 as i64) != 255_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = sub_f40b00(&[(l.v40 as i64)]);
            return Some(95);
        }
        95 => {
            l.v31 = malloc(&[4_i64]);
            return Some(if (l.v31 != 0_i64) { 96 } else { 107 });
        }
        96 => {
            let _ = (l.v31, 1801677172_i64);
            let _ = ((l.v42 as i64), 4_i64);
            let _ = (((l.v42 as i64).wrapping_add(1_i64)), l.v31);
            let _ = ((l.v43 as i64), 4_i64);
            l.v32 = ((l.v26.wrapping_add(62_i64)) as u64);
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            let _ = ((l.src.wrapping_add(1_i64)), ((l.v32 as i64).wrapping_shr((63_i64 as u32))));
            let _ = ((l.src.wrapping_add(2_i64)), (l.v32 as i64));
            let _ = sub_c00d10(&[(l.v40 as i64), (l.v44 as i64), (l.v42 as i64), l.src]);
            return Some(if ((l.v40 as i64) != 255_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = sub_f40b00(&[(l.v40 as i64)]);
            return Some(98);
        }
        98 => {
            l.v33 = malloc(&[4_i64]);
            return Some(if (l.v33 != 0_i64) { 99 } else { 106 });
        }
        99 => {
            let _ = (l.v33, 1702063984_i64);
            l.v46 = 4_i64;
            l.v47 = l.v33;
            l.v48 = 4_i64;
            l.v34 = (sub_fcefe0(&[l.src, (l.v26.wrapping_add(64_i64))]) as f64);
            let _ = sub_fc8460(&[(l.v40 as i64), l.src, (l.v34 as i64)]);
            return Some(if ((l.v40 as i64) == 255_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = ((l.v42 as i64), ((l.v40 as i64).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 43_i64, (l.v42 as i64), 0_i64, 0_i64]);
            return Some(102);
        }
        102 => {
            l.v43 = ((l.v41 as i64) as i128);
            l.v42 = ((l.v40 as i64) as i128);
            let _ = sub_c00d10(&[(l.v40 as i64), (l.v44 as i64), l.v46, (l.v42 as i64)]);
            return Some(if ((l.v40 as i64) != 255_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = sub_f40b00(&[(l.v40 as i64)]);
            return Some(104);
        }
        104 => {
            let _ = sub_f40b00(&[l.src]);
            l.v40 = ((l.v44 as i64) as i128);
            let _ = ((l.src.wrapping_add(7_i64)), (l.v44 as i64));
            let _ = (((l.src.wrapping_add(2_i64)).wrapping_add(7_i64)), l.v45);
            let _ = (l.a1, (l.v21 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v22);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v21 as i64));
            let _ = ((l.a1.wrapping_add(24_i64)), 5_i64);
            l.v35 = (((l.src.wrapping_add(2_i64)).wrapping_add(7_i64)) as u64);
            l.result = ((l.src.wrapping_add(1_i64)).wrapping_add(7_i64));
            let _ = ((l.a1.wrapping_add(25_i64)), l.src);
            let _ = ((l.a1.wrapping_add(40_i64)), __PAIR128__(&[(l.v35 as i64), l.result]));
            l._ret = l.result;
            return None;
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            return Some(108);
        }
        108 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(109);
        }
        109 => {
            let _ = sub_16c973(&[1_i64, 3_i64]);
            return Some(110);
        }
        110 => {
            let _ = sub_16c973(&[1_i64, (l.v21 as i64)]);
            l._ret = sub_fce880(&[l.v36, l.v37]);
            return None;
        }
        111 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfce1c0 | size=1728B | source=crates/kr-sim/src/game/ents.rs:519
// attributed_module=kr_sim::game::ents | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/ents.rs:519 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fce1c0(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsFCE1C0 {
        a1,
        a2,
        result: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_u32,
        v17: 0_i64,
        v18: 0_u32,
        v19: 0_u32,
        v20: false,
        v21: 0_u64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0.0_f64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0.0_f64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v4: 0_i8,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_i64,
        v6: 0_u64,
        v7: 0_u64,
        v8: 0_i64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fce1c0_part0(&mut l, _pc),
            1 => sub_fce1c0_part1(&mut l, _pc),
            2 => sub_fce1c0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xfc95c0 | size=922B | source=crates/kr-sim/src/game/ents.rs:548
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc95c0(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: f64 = 0.0_f64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: f64 = 0.0_f64;
    let mut v17: i128 = 0_i128;
    let mut v18: f64 = 0.0_f64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a737f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc9960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc9f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v22;
                // __m256i v23;
                // __m256i v24;
                v4 = 0_i64;
                _pc = if ((a2.wrapping_add(56_i64)) != 2_i64) { 1 } else { 2 };
            }
            1 => {
                v4 = a2;
                _pc = 2;
            }
            2 => {
                result = sub_a737f0(&[v27, (a1.wrapping_add(96_i64)), v4]);
                v6 = (a1.wrapping_add(544_i64));
                _pc = if (v6 == -1_i64) { 3 } else { 8 };
            }
            3 => {
                _pc = if (v27 != 1_i64) { 4 } else { 6 };
            }
            4 => {
                return result;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 34;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = ((v25 as i64), 0_i64);
                v26 = 0_i64;
                v7 = malloc(&[1_i64]);
                _pc = if (v7 == 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 42;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = (v7, 107_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), v7);
                let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
                v8 = malloc(&[5_i64]);
                _pc = if (v8 == 0_i64) { 12 } else { 15 };
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = sub_16c973(&[1_i64, 5_i64]);
                return sub_fc9960(&[v20, v21]);
            }
            14 => {
                _pc = 15;
            }
            15 => {
                let _ = ((v8.wrapping_add(4_i64)), 110_i64);
                let _ = (v8, 1767993956_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 5_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), v8);
                let _ = ((0_i64.wrapping_add(3_i64)), 5_i64);
                let _ = sub_c00d10(&[0_i64, (v25 as i64), 0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_f40b00(&[0_i64]);
                _pc = 17;
            }
            17 => {
                v9 = malloc(&[4_i64]);
                _pc = if (v9 != 0_i64) { 18 } else { 41 };
            }
            18 => {
                let _ = (v9, 2036625250_i64);
                let _ = ((v30.wrapping_add(0_i64)), 4_i64);
                let _ = ((v30.wrapping_add(1_i64)), v9);
                let _ = ((v30.wrapping_add(2_i64)), 4_i64);
                let _ = sub_fc9960(&[0_i64, a2]);
                let _ = sub_fc8460(&[0_i64, 0_i64, (v10 as i64)]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_c00d10(&[0_i64, (v25 as i64), v30, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = sub_f40b00(&[0_i64]);
                _pc = 22;
            }
            22 => {
                let _ = sub_f40b00(&[0_i64]);
                v11 = malloc(&[4_i64]);
                _pc = if (v11 != 0_i64) { 23 } else { 40 };
            }
            23 => {
                let _ = (v11, 1885697139_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), v11);
                let _ = ((0_i64.wrapping_add(2_i64)), 4_i64);
                v12 = v27;
                _pc = if (v27 != 0_i64) { 24 } else { 27 };
            }
            24 => {
                let _ = sub_fc9f90(&[0_i64, (v28 as i64)]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 43_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 26;
            }
            26 => {
                _pc = 28;
            }
            27 => {
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                _pc = 28;
            }
            28 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_c00d10(&[0_i64, (v25 as i64), 0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_f40b00(&[0_i64]);
                _pc = 30;
            }
            30 => {
                let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)), (v25 as i64));
                let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)), v26);
                v13 = (a1.wrapping_add(560_i64));
                _pc = if (v13 == v6) { 31 } else { 32 };
            }
            31 => {
                let _ = sub_21d450(&[(a1.wrapping_add(544_i64))]);
                _pc = 32;
            }
            32 => {
                result = (a1.wrapping_add(552_i64));
                v14 = (32_i64.wrapping_mul(v13));
                let _ = ((result.wrapping_add(v14)), 5_i64);
                v15 = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)) as i128);
                let _ = ((result.wrapping_add((v14.wrapping_add(1_i64)))), 0_i64);
                let _ = ((result.wrapping_add((v14.wrapping_add(16_i64)))), (v15 as i64));
                let _ = ((a1.wrapping_add(560_i64)), (v13.wrapping_add(1_i64)));
                _pc = if (v12 == 1_i64) { 33 } else { 38 };
            }
            33 => {
                _pc = 34;
            }
            34 => {
                v16 = ((v28 as i64) as f64);
                v17 = ((v29 as i64) as i128);
                _pc = if ((a1.wrapping_add(64_i64)) == 1_i64) { 35 } else { 36 };
            }
            35 => {
                v18 = ((a1.wrapping_add(72_i64)) as f64);
                v19 = ((a1.wrapping_add(80_i64)) as i128);
                _pc = 37;
            }
            36 => {
                let _ = ((a1.wrapping_add(64_i64)), 1_i64);
                v19 = (0_i64 as i128);
                v18 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = 37;
            }
            37 => {
                let _ = ((a1.wrapping_add(72_i64)), ((v16 as i64).wrapping_add((v18 as i64))));
                let _ = ((a1.wrapping_add(80_i64)), _mm_add_pd(&[(v17 as i64), (v19 as i64)]));
                _pc = 38;
            }
            38 => {
                return result;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                let _ = sub_16c973(&[1_i64, 4_i64]);
                _pc = 42;
            }
            42 => {
                let _ = sub_16c973(&[1_i64, 1_i64]);
                _pc = 13;
            }
            43 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xfc80d0 | source=crates/kr-sim/src/game/ents.rs:? | blocks=79 | chunks=2
#[allow(dead_code)]
struct LocalsFC80D0 {
    a1: i64,
    a2: i64,
    i: u64,
    result: i64,
    v10: i128,
    v11: i128,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i32,
    v16: i16,
    v17: i8,
    v18: i64,
    v19: i64,
    v2: u64,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v28: i128,
    v29: i128,
    v30: i128,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i64,
    v38: i64,
    v4: u64,
    v5: f64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xfc80d0 | source=crates/kr-sim/src/game/ents.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc80d0_part0(l: &mut LocalsFC80D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.result = l.a2;
            l.v4 = (5_i64 as u64);
            return Some(if ((l.a2 ^ -9223372036854775808_i64) < 10_i64) { 1 } else { 2 });
        }
        1 => {
            l.v4 = ((l.a2 ^ -9223372036854775808_i64) as u64);
            return Some(2);
        }
        2 => {
            return Some(match (l.v4 as i64) {
                0_i64 => 4, /* unrecovered variant at 0xfc80d0 */
                _ => 78, /* unrecovered default arm at 0xfc80d0 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = (l.a1, 0_i64);
            l._ret = l.result;
            return None;
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.result = (l.a2.wrapping_add(8_i64));
            let _ = ((l.a1.wrapping_add(1_i64)), l.result);
            let _ = (l.a1, 1_i64);
            l._ret = l.result;
            return None;
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v12 = (l.a2.wrapping_add(16_i64));
            l.v13 = 0_i64;
            return Some(if ((l.a2.wrapping_add(8_i64)) != 0_i64) { 11 } else { 12 });
        }
        11 => {
            l.v13 = ((l.a2.wrapping_add(16_i64)).wrapping_shr((63_i64 as u32)));
            return Some(12);
        }
        12 => {
            return Some(if (l.v12 >= 0_i64) { 13 } else { 14 });
        }
        13 => {
            l.v13 = ((l.a2.wrapping_add(16_i64)).wrapping_shr((63_i64 as u32)));
            return Some(14);
        }
        14 => {
            l.v29 = ((((((l.v29 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = (l.a1, 2_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v13);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v12);
            l._ret = sub_f40b00(&[(l.v29 as i64)]);
            return None;
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v5 = ((l.a2.wrapping_add(8_i64)) as f64);
            return Some(19);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v5 = ((l.a2.wrapping_add(8_i64)) as f64);
            return Some(19);
        }
        19 => {
            l.v29 = ((((((l.v29 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((((l.v5 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 20 } else { 21 });
        }
        20 => {
            l.result = (l.v29 as i64);
            l.v14 = ((l.v29 as i64).wrapping_add(1_i64));
            l.v15 = (((l.v29 as i64).wrapping_add(9_i64)) as i32);
            l.v16 = (((l.v29 as i64).wrapping_add(13_i64)) as i16);
            l.v17 = ((((((l.v29 as i64) as u64) >> 8) as u8) as i64) as i8);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v30 as i64));
            let _ = (l.a1, l.result);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v14);
            let _ = ((l.a1.wrapping_add(9_i64)), (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(13_i64)), (l.v16 as i64));
            let _ = ((l.a1.wrapping_add(15_i64)), (l.v17 as i64));
            return Some(23);
        }
        21 => {
            let _ = (l.a1, 2_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v5 as i64));
            l._ret = sub_f40b00(&[(l.v29 as i64)]);
            return None;
        }
        22 => {
            return Some(23);
        }
        23 => {
            l._ret = l.result;
            return None;
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v6 = 0_i64;
            l.v2 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if (l.result == -1_i64) { 26 } else { 27 });
        }
        26 => {
            l.v6 = (l.a2.wrapping_add(24_i64));
            return Some(27);
        }
        27 => {
            l.v18 = (0_i64.wrapping_add(1_i64));
            l.v19 = (l.a2.wrapping_add(16_i64));
            return Some(if (l.result != -1_i64) { 28 } else { 29 });
        }
        28 => {
            l.v19 = (0_i64.wrapping_add(1_i64));
            return Some(29);
        }
        29 => {
            return Some(if (l.v6 < 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(57);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (l.v6 != 0_i64) { 33 } else { 37 });
        }
        33 => {
            l.v20 = l.a1;
            l.v21 = malloc(&[l.v6]);
            return Some(if (l.v21 == 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(71);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v18 = l.v21;
            l.result = memcpy(&[l.v21, l.v19, l.v6]);
            l.a1 = l.v20;
            return Some(38);
        }
        37 => {
            l.v2 = (0_i64 as u64);
            return Some(38);
        }
        38 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v2 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), l.v18);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v2 as i64));
            let _ = (l.a1, 3_i64);
            l._ret = l.result;
            return None;
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xfc80d0 | source=crates/kr-sim/src/game/ents.rs:? | blocks=40..79
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc80d0_part1(l: &mut LocalsFC80D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f4e8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc80d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fce880 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v22 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if (((l.v22 as i64).wrapping_shr((58_i64 as u32))) != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(57);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if ((l.v22 as i64) != 0_i64) { 44 } else { 52 });
        }
        44 => {
            l.v32 = l.a1;
            l.v23 = (l.a2.wrapping_add(16_i64));
            l.v6 = (32_i64.wrapping_mul((l.v22 as i64)));
            l.v24 = malloc(&[(32_i64.wrapping_mul((l.v22 as i64)))]);
            return Some(if (l.v24 == 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(72);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v25 = l.v24;
            l.v26 = l.v24;
            l.i = ((l.v22 as i64) as u64);
            return Some(48);
        }
        48 => {
            return Some(if ((l.i as i64) != 0_i64) { 49 } else { 51 });
        }
        49 => {
            let _ = sub_fc80d0(&[(l.v29 as i64), l.v23]);
            l.v28 = ((l.v29 as i64) as i128);
            let _ = ((l.v26.wrapping_add(1_i64)), (l.v30 as i64));
            let _ = (l.v26, (l.v28 as i64));
            l.v26 = (l.v26 as i64).wrapping_add(2_i64);
            l.v23 = (l.v23 as i64).wrapping_add(40_i64);
            return Some(48);
        }
        50 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as u64;
            return Some(48);
        }
        51 => {
            l.result = (l.v22 as i64);
            l.a1 = l.v32;
            return Some(53);
        }
        52 => {
            l.v25 = 8_i64;
            l.result = 0_i64;
            return Some(53);
        }
        53 => {
            let _ = ((l.a1.wrapping_add(8_i64)), l.result);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v25);
            let _ = ((l.a1.wrapping_add(24_i64)), (l.v22 as i64));
            let _ = (l.a1, 4_i64);
            l._ret = l.result;
            return None;
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v2 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v2 as i64) >= 164703072086692426_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, (l.v4 as i64)]);
            return Some(58);
        }
        58 => {
            return Some(if ((l.v2 as i64) != 0_i64) { 59 } else { 75 });
        }
        59 => {
            l.v32 = l.a1;
            l.v6 = (l.a2.wrapping_add(16_i64));
            l.v7 = malloc(&[(56_i64.wrapping_mul((l.v2 as i64)))]);
            return Some(if (l.v7 != 0_i64) { 60 } else { 70 });
        }
        60 => {
            l.v8 = 0_i64;
            l.v31 = l.v7;
            l.v9 = l.v7;
            return Some(61);
        }
        61 => {
            let _ = sub_b765a0(&[(l.v36 as i64)]);
            let _ = sub_fc80d0(&[(l.v37.wrapping_add(1_i64)), (l.v6.wrapping_add(40_i64))]);
            let _ = ((l.v9.wrapping_add(6_i64)), l.v38);
            l.v10 = ((l.v36 as i64) as i128);
            l.v11 = (l.v37 as i128);
            let _ = ((l.v9.wrapping_add(2_i64)), (l.v37.wrapping_add(2_i64)));
            let _ = ((l.v9.wrapping_add(1_i64)), (l.v11 as i64));
            let _ = (l.v9, (l.v10 as i64));
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_add(7_i64);
            l.v6 = (l.v6 as i64).wrapping_add(80_i64);
            return Some(if ((l.v2 as i64) != l.v8) { 61 } else { 62 });
        }
        62 => {
            return Some(if ((l.v2 as i64) == 1_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(67);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if ((l.v2 as i64) < 21_i64) { 66 } else { 69 });
        }
        66 => {
            let _ = sub_fce880(&[l.v31, (l.v2 as i64)]);
            return Some(67);
        }
        67 => {
            let _ = ((l.v29 as i64), (l.v2 as i64));
            let _ = (((l.v29 as i64).wrapping_add(1_i64)), l.v31);
            let _ = ((l.v30 as i64), (l.v2 as i64));
            let _ = sub_fc8c80(&[l.v33, (l.v29 as i64)]);
            l.a1 = l.v32;
            return Some(76);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(73);
        }
        70 => {
            let _ = sub_16c973(&[8_i64, (56_i64.wrapping_mul((l.v2 as i64)))]);
            return Some(71);
        }
        71 => {
            let _ = sub_16c973(&[1_i64, (l.v2 as i64)]);
            return Some(72);
        }
        72 => {
            let _ = ((l.v10 as i64), sub_16c973(&[8_i64, l.v6]));
            return Some(73);
        }
        73 => {
            let _ = sub_f4e8b0(&[l.v31, (l.v2 as i64), (l.v10 as i64)]);
            return Some(67);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v33 = 0_i64;
            l.v35 = 0_i64;
            return Some(76);
        }
        76 => {
            let _ = ((l.a1.wrapping_add(24_i64)), l.v35);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v33);
            l.result = l.v34;
            let _ = ((l.a1.wrapping_add(16_i64)), l.v34);
            let _ = (l.a1, 5_i64);
            l._ret = l.result;
            return None;
        }
        77 => {
            return Some(78);
        }
        78 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfc80d0 | size=898B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc80d0(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsFC80D0 {
        a1,
        a2,
        i: 0_u64,
        result: 0_i64,
        v10: 0_i128,
        v11: 0_i128,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i32,
        v16: 0_i16,
        v17: 0_i8,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v28: 0_i128,
        v29: 0_i128,
        v30: 0_i128,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i64,
        v38: 0_i64,
        v4: 0_u64,
        v5: 0.0_f64,
        v6: 0_i64,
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
            0 => sub_fc80d0_part0(&mut l, _pc),
            1 => sub_fc80d0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xfc8460 | source=crates/kr-sim/src/game/ents.rs:? | blocks=130 | chunks=4
#[allow(dead_code)]
struct LocalsFC8460 {
    a1: i64,
    a2: i64,
    a3: f64,
    v10: i8,
    v11: u64,
    v12: u64,
    v13: bool,
    v14: u64,
    v15: u64,
    v16: i64,
    v18: u64,
    v19: i64,
    v20: u64,
    v21: i64,
    v22: i64,
    v23: u64,
    v24: u64,
    v25: i64,
    v26: u64,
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
    v36: u64,
    v37: i8,
    v38: i64,
    v39: i32,
    v4: u64,
    v40: i16,
    v41: i64,
    v42: i8,
    v43: i64,
    v44: f64,
    v45: i128,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: u64,
    v52: i64,
    v53: i128,
    v54: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/4 | addr=0xfc8460 | source=crates/kr-sim/src/game/ents.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc8460_part0(l: &mut LocalsFC8460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc89f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(match l.a2 {
                0_i64 => 2, /* unrecovered variant at 0xfc8460 */
                1_i64 => 4, /* unrecovered variant at 0xfc8460 */
                2_i64 => 6, /* unrecovered variant at 0xfc8460 */
                3_i64 => 17, /* unrecovered variant at 0xfc8460 */
                4_i64 => 25, /* unrecovered variant at 0xfc8460 */
                5_i64 => 27, /* unrecovered variant at 0xfc8460 */
                _ => 31, /* unrecovered default arm at 0xfc8460 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = (l.a1, 0_i64);
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v10 = ((l.a2.wrapping_add(1_i64)) as i8);
            let _ = (l.a1, 1_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v10 as i64));
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v3 = (l.a2.wrapping_add(8_i64));
            return Some(if (l.v3 == 2_i64) { 7 } else { 11 });
        }
        7 => {
            l.v36 = ((l.a2.wrapping_add(16_i64)) as u64);
            l.v45 = ((((((l.v45 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            return Some(if ((((l.v36 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 8 } else { 9 });
        }
        8 => {
            l.v37 = ((l.v45 as i64) as i8);
            l.v38 = ((l.v45 as i64).wrapping_add(1_i64));
            l.v39 = (((l.v45 as i64).wrapping_add(9_i64)) as i32);
            l.v40 = (((l.v45 as i64).wrapping_add(13_i64)) as i16);
            l.v41 = l.a1;
            l.v42 = ((((((l.v45 as i64) as u64) >> 8) as u8) as i64) as i8);
            let _ = ((l.v41.wrapping_add(16_i64)), _mm_loadu_si128(&[l.v46]));
            let _ = (l.v41, (l.v37 as i64));
            let _ = ((l.v41.wrapping_add(1_i64)), l.v38);
            let _ = ((l.v41.wrapping_add(9_i64)), (l.v39 as i64));
            let _ = ((l.v41.wrapping_add(13_i64)), (l.v40 as i64));
            let _ = ((l.v41.wrapping_add(15_i64)), (l.v42 as i64));
            return Some(10);
        }
        9 => {
            let _ = ((l.a1.wrapping_add(8_i64)), 2_i64);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v36 as i64));
            let _ = (l.a1, 2_i64);
            let _ = sub_1776f90(&[(l.v45 as i64)]);
            return Some(10);
        }
        10 => {
            return Some(15);
        }
        11 => {
            return Some(if (l.v3 == 1_i64) { 12 } else { 13 });
        }
        12 => {
            l.v4 = ((l.a2.wrapping_add(16_i64)) as u64);
            let _ = (l.a1, 2_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), ((l.v4 as i64).wrapping_shr((63_i64 as u32))));
            return Some(14);
        }
        13 => {
            l.v4 = ((l.a2.wrapping_add(16_i64)) as u64);
            let _ = (l.a1, 2_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), 0_i64);
            return Some(14);
        }
        14 => {
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v4 as i64));
            return Some(15);
        }
        15 => {
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v5 = (l.a2.wrapping_add(24_i64));
            return Some(if (l.v5 != 0_i64) { 18 } else { 22 });
        }
        18 => {
            l.v6 = l.a1;
            l.v7 = (l.a2.wrapping_add(16_i64));
            l.v8 = malloc(&[(l.a2.wrapping_add(24_i64))]);
            return Some(if (l.v8 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(129);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v9 = l.v8;
            let _ = memcpy(&[l.v8, l.v7, l.v5]);
            l.a1 = l.v6;
            return Some(23);
        }
        22 => {
            l.v9 = 1_i64;
            return Some(23);
        }
        23 => {
            let _ = (l.a1, 3_i64);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v5);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v9);
            let _ = ((l.a1.wrapping_add(24_i64)), l.v5);
            return None;
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_fc89f0(&[(l.a3 as i64)]);
            return None;
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v48 = l.a1;
            let _ = ((l.v45 as i64), -1_i64);
            let _ = ((l.v46.wrapping_add(1_i64)), 0_i64);
            l.v47 = 0_i64;
            l.v11 = ((l.a2.wrapping_add(8_i64)) as u64);
            l.v12 = ((l.v11 as i64) as u64);
            l.v13 = ((if ((l.v11 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v11 as i64) != 0_i64) { 28 } else { 29 });
        }
        28 => {
            l.v12 = ((l.a2.wrapping_add(24_i64)) as u64);
            return Some(29);
        }
        29 => {
            l.v14 = ((l.a2.wrapping_add(16_i64)) as u64);
            l.v15 = (0_i64 as u64);
            return Some(31);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 128 });
        }
        33 => {
            return Some(if (0_i64 == 0_i64) { 34 } else { 40 });
        }
        34 => {
            l.v29 = (l.v45 as i64);
            return Some(if ((l.v45 as i64) == -2_i64) { 35 } else { 36 });
        }
        35 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(36);
        }
        36 => {
            l.v30 = ((l.v45 as i64).wrapping_add(1_i64));
            l.v54 = l.v47;
            l.v53 = ((l.v46.wrapping_add(1_i64)) as i128);
            l.v31 = l.v48;
            let _ = (l.v48, 5_i64);
            l.v32 = ((l.v53 as i64).wrapping_add(1_i64));
            l.v33 = l.v54;
            let _ = ((l.v31.wrapping_add(1_i64)), _mm_loadu_si128(&[l.v52]));
            let _ = ((l.v31.wrapping_add(16_i64)), l.v32);
            let _ = ((l.v31.wrapping_add(24_i64)), l.v33);
            return Some(if (l.v29 > 0_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = free(&[l.v30]);
            return Some(38);
        }
        38 => {
            return None;
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xfc8460 | source=crates/kr-sim/src/game/ents.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc8460_part1(l: &mut LocalsFC8460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (!((l.v13 as i64) != 0_i64)) { 41 } else { 42 });
        }
        41 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(42);
        }
        42 => {
            return Some(if ((l.v15 as i64) != 0_i64) { 43 } else { 48 });
        }
        43 => {
            return Some(if ((l.v14 as i64) < ((l.v15 as i64).wrapping_add(626_i64))) { 44 } else { 46 });
        }
        44 => {
            return Some(68);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(72);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if ((l.v14 as i64) == 0_i64) { 49 } else { 51 });
        }
        49 => {
            l.v15 = ((l.v11 as i64) as u64);
            return Some(66);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v15 = ((l.v11 as i64) as u64);
            return Some(if (((l.v14 as i64) & 7_i64) == 0_i64) { 52 } else { 60 });
        }
        52 => {
            l.v20 = ((l.v14 as i64) as u64);
            return Some(if ((l.v14 as i64) < 8_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(66);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v15 = ((((((((((l.v15 as i64).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)) as u64);
            l.v20 = ((l.v20 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v20 as i64) != 0_i64) { 56 } else { 58 });
        }
        58 => {
            return Some(66);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v19 = 0_i64;
            return Some(61);
        }
        61 => {
            l.v15 = (((l.v15 as i64).wrapping_add(632_i64)) as u64);
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v14 as i64) & 7_i64) != l.v19) { 61 } else { 62 });
        }
        62 => {
            l.v20 = (((l.v14 as i64).wrapping_sub(l.v19)) as u64);
            return Some(if ((l.v14 as i64) >= 8_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(57);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v14 = (0_i64 as u64);
            l.v11 = (0_i64 as u64);
            return Some(if (((l.v15 as i64).wrapping_add(626_i64)) != 0_i64) { 67 } else { 70 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v18 = ((l.v15 as i64) as u64);
            return Some(76);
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
            l.v18 = (((l.v15 as i64).wrapping_add(352_i64)) as u64);
            return Some(if ((l.v18 as i64) == 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(74);
        }
        74 => {
            l.v11 = (l.v11 as i64).wrapping_add(1_i64) as u64;
            l.v14 = (((l.v15 as i64).wrapping_add(624_i64)) as u64);
            l.v15 = (((l.v15 as i64).wrapping_add(352_i64)) as u64);
            return Some(if ((l.v14 as i64) >= ((l.v18 as i64).wrapping_add(626_i64))) { 71 } else { 75 });
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if ((l.v11 as i64) != 0_i64) { 77 } else { 96 });
        }
        77 => {
            l.v21 = ((l.v18 as i64).wrapping_add(((8_i64.wrapping_mul((l.v14 as i64))).wrapping_add(640_i64))));
            return Some(if (((l.v11 as i64) & 7_i64) != 0_i64) { 78 } else { 88 });
        }
        78 => {
            l.v22 = 0_i64;
            return Some(79);
        }
        79 => {
            l.v15 = (l.v21 as u64);
            l.v21 = (l.v21.wrapping_add(632_i64));
            l.v22 = (l.v22 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v11 as i64) & 7_i64) != l.v22) { 79 } else { 80 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xfc8460 | source=crates/kr-sim/src/game/ents.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc8460_part2(l: &mut LocalsFC8460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v23 = (((l.v11 as i64).wrapping_sub(l.v22)) as u64);
            return Some(if ((l.v11 as i64) < 8_i64) { 81 } else { 87 });
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v24 = (0_i64 as u64);
            l.v25 = (l.v45 as i64);
            return Some(if ((l.v45 as i64) == -2_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(98);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(100);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(92);
        }
        88 => {
            l.v23 = ((l.v11 as i64) as u64);
            return Some(if ((l.v11 as i64) < 8_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(82);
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
            l.v15 = ((((((((l.v21.wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)) as u64);
            l.v21 = ((l.v15 as i64).wrapping_add(632_i64));
            l.v23 = ((l.v23 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v23 as i64) != 0_i64) { 93 } else { 94 });
        }
        94 => {
            return Some(82);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v24 = (((l.v14 as i64).wrapping_add(1_i64)) as u64);
            l.v15 = ((l.v18 as i64) as u64);
            l.v25 = (l.v45 as i64);
            return Some(if ((l.v45 as i64) == -2_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v51 = ((l.v24 as i64) as u64);
            l.v26 = (((l.v18 as i64).wrapping_add(((24_i64.wrapping_mul((l.v14 as i64))).wrapping_add(376_i64)))) as u64);
            return Some(if ((l.v26 as i64) == 0_i64) { 101 } else { 106 });
        }
        101 => {
            l.v28 = 1_i64;
            return Some(if (l.v25 > 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(117);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(119);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v49 = l.v25;
            l.v50 = ((l.v12 as i64) as u64);
            l.v5 = ((l.v18 as i64).wrapping_add(((24_i64.wrapping_mul((l.v14 as i64))).wrapping_add(368_i64))));
            l.v27 = malloc(&[(l.v26 as i64)]);
            return Some(if (l.v27 == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(128);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v28 = l.v27;
            let _ = memcpy(&[l.v27, l.v5, (l.v26 as i64)]);
            return Some(if ((l.v26 as i64) == -1_i64) { 110 } else { 115 });
        }
        110 => {
            l.v43 = l.v48;
            let _ = ((l.v48.wrapping_add(8_i64)), l.v28);
            let _ = (l.v43, -1_i64);
            l.v34 = l.v49;
            return Some(111);
        }
        111 => {
            let _ = sub_f40d20(&[(l.v46.wrapping_add(1_i64))]);
            return Some(if (l.v34 > 0_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = free(&[((l.v45 as i64).wrapping_add(1_i64))]);
            return Some(113);
        }
        113 => {
            return None;
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v12 = ((l.v50 as i64) as u64);
            return Some(if (l.v49 > 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = free(&[((l.v45 as i64).wrapping_add(1_i64))]);
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            let _ = ((l.v45 as i64), (l.v26 as i64));
            let _ = (((l.v45 as i64).wrapping_add(1_i64)), l.v28);
            let _ = ((l.v46.wrapping_add(0_i64)), (l.v26 as i64));
            l.v16 = sub_fc8bb0(&[(l.v45 as i64), ((32_i64.wrapping_mul((l.v14 as i64))).wrapping_add((l.v18 as i64)))]);
            l.v13 = (1_i64 != 0_i64);
            l.v11 = (0_i64 as u64);
            l.v14 = ((l.v51 as i64) as u64);
            return Some(if (l.v16 != 0_i64) { 120 } else { 127 });
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xfc8460 | source=crates/kr-sim/src/game/ents.rs:? | blocks=120..130
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc8460_part3(l: &mut LocalsFC8460, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc89f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v34 = (l.v45 as i64);
            l.v35 = l.v48;
            let _ = ((l.v48.wrapping_add(8_i64)), l.v16);
            let _ = (l.v35, -1_i64);
            return Some(if (l.v34 == -2_i64) { 121 } else { 125 });
        }
        121 => {
            return Some(if (BYTE8(&[(l.v45 as i64)]) != 255_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = sub_f40b00(&[((l.v45 as i64).wrapping_add(8_i64))]);
            return Some(123);
        }
        123 => {
            return None;
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(111);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(32);
        }
        128 => {
            let _ = sub_16c973(&[1_i64, (l.v26 as i64)]);
            return Some(129);
        }
        129 => {
            l.v44 = (sub_16c973(&[1_i64, l.v5]) as f64);
            let _ = sub_fc89f0(&[(l.v44 as i64)]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfc8460 | size=1419B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc8460(mut a1: i64, mut a2: i64, mut a3: f64) {
    let mut l = LocalsFC8460 {
        a1,
        a2,
        a3,
        v10: 0_i8,
        v11: 0_u64,
        v12: 0_u64,
        v13: false,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_u64,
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
        v36: 0_u64,
        v37: 0_i8,
        v38: 0_i64,
        v39: 0_i32,
        v4: 0_u64,
        v40: 0_i16,
        v41: 0_i64,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0.0_f64,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i128,
        v54: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fc8460_part0(&mut l, _pc),
            1 => sub_fc8460_part1(&mut l, _pc),
            2 => sub_fc8460_part2(&mut l, _pc),
            3 => sub_fc8460_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xfc89f0 | size=445B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc89f0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i128) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i16 = 0_i16;
    let mut v14: i8 = 0_i8;
    let mut v15: u64 = 0_u64;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i32 = 0_i32;
    let mut v28: i16 = 0_i16;
    let mut v29: i8 = 0_i8;
    let mut v30: u64 = 0_u64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = ((a2.wrapping_add(16_i64)) as u64);
                v5 = ((32_i64.wrapping_mul((v4 as i64))) as u64);
                _pc = if (((32_i64.wrapping_mul((v4 as i64))) >= 9223372036854775801_i64) || (((v4 as i64).wrapping_shr((59_i64 as u32))) != 0_i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_16c9a0(&[a1, a2, a3]);
                _pc = 2;
            }
            2 => {
                v26 = a1;
                v6 = (a2.wrapping_add(8_i64));
                _pc = if ((v5 as i64) != 0_i64) { 3 } else { 7 };
            }
            3 => {
                v7 = malloc(&[(v5 as i64)]);
                _pc = if (v7 == 0_i64) { 4 } else { 6 };
            }
            4 => {
                let _ = sub_16c973(&[8_i64, (v5 as i64)]);
                let _ = sub_fc8bb0(&[v21, v22]);
                return;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v8 = v7;
                v9 = ((v4 as i64) as u64);
                _pc = 8;
            }
            7 => {
                v8 = 0_i64;
                v9 = (0_i64 as u64);
                _pc = 8;
            }
            8 => {
                v23 = ((v9 as i64) as u64);
                v24 = v8;
                v25 = 0_i64;
                _pc = if ((v4 as i64) != 0_i64) { 9 } else { 27 };
            }
            9 => {
                v10 = 0_i64;
                v11 = 0_i64;
                _pc = 10;
            }
            10 => {
                _pc = if true { 11 } else { 20 };
            }
            11 => {
                let _ = sub_fc8460(&[v33, (v11.wrapping_add(v6)), (a4 as i64)]);
                _pc = if ((((v33.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 20;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = if (v10 == (v23 as i64)) { 15 } else { 16 };
            }
            15 => {
                let _ = sub_21d450(&[(v23 as i64)]);
                v8 = v24;
                _pc = 16;
            }
            16 => {
                a4 = (v33 as i128);
                let _ = ((v8.wrapping_add((v11.wrapping_add(16_i64)))), (v33.wrapping_add(2_i64)));
                let _ = ((v8.wrapping_add(v11)), (a4 as i64));
                v25 = 0_i64;
                v11 = (v11 as i64).wrapping_add(32_i64);
                _pc = if ((v5 as i64) == v11) { 17 } else { 19 };
            }
            17 => {
                _pc = 28;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 10;
            }
            20 => {
                v19 = v26;
                let _ = ((v26.wrapping_add(8_i64)), (v33.wrapping_add(1_i64)));
                let _ = (v19, -1_i64);
                _pc = if (v10 != 0_i64) { 21 } else { 24 };
            }
            21 => {
                v20 = v8;
                _pc = 22;
            }
            22 => {
                let _ = sub_f40b00(&[v20]);
                v20 = (v20 as i64).wrapping_add(32_i64);
                v10 = (v10 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v10 != 0_i64) { 22 } else { 23 };
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = if ((v23 as i64) != 0_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = free(&[v8]);
                _pc = 26;
            }
            26 => {
                _pc = 29;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                v32 = v25;
                v30 = ((v23 as i64) as u64);
                v31 = v24;
                v12 = v26;
                let _ = (v26, 4_i64);
                v13 = ((v28 as i64) as i16);
                v14 = ((v29 as i64) as i8);
                v15 = ((v30 as i64) as u64);
                v16 = (v31 as i8);
                v17 = v31;
                v18 = v32;
                let _ = ((v12.wrapping_add(1_i64)), (v27 as i64));
                let _ = ((v12.wrapping_add(5_i64)), (v13 as i64));
                let _ = ((v12.wrapping_add(7_i64)), (v14 as i64));
                let _ = ((v12.wrapping_add(8_i64)), (v15 as i64));
                let _ = ((v12.wrapping_add(16_i64)), (v16 as i64));
                let _ = ((v12.wrapping_add(16_i64)), v17);
                let _ = ((v12.wrapping_add(24_i64)), v18);
                _pc = 29;
            }
            29 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xfc8bb0 | size=205B | source=crates/kr-sim/src/game/ents.rs:?
// attributed_module=serde_json::value::ser | attr_crate=serde_json | attr_source=/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/src/value/ser.rs:426 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc8bb0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut ptr: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc8460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v6 = a1;
    if (a1 == -2_i64) {
        let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
    }
    let _ = (a1, -1_i64);
    if (v6 == -1_i64) {
        let _ = sub_172730(&[0_i64, 43_i64, 0_i64, a4, a5, a6]);
    }
    let _ = (ptr, (a1.wrapping_add(1_i64)));
    v10 = v6;
    let _ = sub_fc8460(&[v12, a2, ptr]);
    if ((v12.wrapping_add(0_i64)) == 255_i64) {
        result = v13;
        if (v6 != 0_i64) {
            v9 = v13;
            let _ = free(&[(ptr.wrapping_add(0_i64))]);
            return v9;
        }
    } else {
        let _ = sub_c00d10(&[v14, (a1.wrapping_add(3_i64)), v10, v12]);
        if ((v14.wrapping_add(0_i64)) != 255_i64) {
            let _ = sub_f40b00(&[v14]);
        }
        return 0_i64;
    }
    return result;
    0_i64
}

// split-locals | addr=0xfc8c80 | source=crates/kr-sim/src/game/ents.rs:? | blocks=98 | chunks=3
#[allow(dead_code)]
struct LocalsFC8C80 {
    a1: i64,
    a2: i64,
    i: i64,
    ptr: i64,
    result: i64,
    s1: i64,
    s2: i64,
    v10: i64,
    v11: i64,
    v12: i128,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i128,
    v17: i128,
    v18: i64,
    v19: i128,
    v20: i128,
    v21: i64,
    v22: u64,
    v23: u64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: u64,
    v43: i64,
    v44: i64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i64,
    v53: i32,
    v54: u32,
    v55: i64,
    v56: i128,
    v57: i64,
    v58: i128,
    v59: i128,
    v6: i64,
    v60: i128,
    v61: i128,
    v62: u64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v8: i64,
    v80: i128,
    v81: i128,
    v83: i64,
    v84: i64,
    v85: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: u64,
    v91: i128,
    v93: i128,
    _ret: i64,
}

// split-helper 1/3 | addr=0xfc8c80 | source=crates/kr-sim/src/game/ents.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc8c80_part0(l: &mut LocalsFC8C80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v92;
            l.v4 = malloc(&[632_i64]);
            return Some(if (l.v4 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = sub_16c986(&[8_i64, 632_i64]);
            return Some(3);
        }
        3 => {
            l.v87 = l.a1;
            let _ = ((l.v4.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v4.wrapping_add(313_i64)), 0_i64);
            l.v5 = l.a2;
            l.v7 = (56_i64.wrapping_mul((l.a2.wrapping_add(2_i64))));
            l.ptr = (l.a2.wrapping_add(1_i64));
            l.v6 = l.ptr;
            l.v83 = l.ptr;
            l.v84 = l.v5;
            l.v70 = (l.ptr.wrapping_add(l.v7));
            l.v85 = (l.ptr.wrapping_add(l.v7));
            l.v8 = -2_i64;
            l.v75 = 0_i64;
            l.v78 = 0_i64;
            l.v72 = l.v4;
            l.v9 = l.v4;
            return Some(4);
        }
        4 => {
            l.v13 = l.v6;
            return Some(5);
        }
        5 => {
            return Some(if (l.v8 != -2_i64) { 6 } else { 68 });
        }
        6 => {
            l.v6 = l.v13;
            l.v15 = (l.s2.wrapping_add(1_i64));
            l.v14 = l.v8;
            return Some(if (l.v8 == -1_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(73);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v16 = (l.v15 as i128);
            l.v17 = ((l.v15.wrapping_add(1_i64)) as i128);
            let _ = ((l.s1.wrapping_add(5_i64)), (l.v15.wrapping_add(2_i64)));
            let _ = ((l.s1.wrapping_add(3_i64)), (l.v17 as i64));
            let _ = ((l.s1.wrapping_add(1_i64)), (l.v16 as i64));
            let _ = ((l.s1.wrapping_add(0_i64)), l.v14);
            l.v18 = -1_i64;
            return Some(if (l.v6 == l.v70) { 11 } else { 13 });
        }
        11 => {
            return Some(15);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v13 = (l.v6.wrapping_add(7_i64));
            l.v83 = (l.v6.wrapping_add(7_i64));
            l.v8 = l.v6;
            l.v19 = ((l.v6.wrapping_add(1_i64)) as i128);
            l.v20 = ((l.v6.wrapping_add(3_i64)) as i128);
            l.v81 = ((l.v6.wrapping_add(5_i64)) as i128);
            l.v80 = ((l.v20 as i64) as i128);
            let _ = ((l.s2.wrapping_add(1_i64)), (l.v19 as i64));
            return Some(if (l.v8 == -1_i64) { 14 } else { 62 });
        }
        14 => {
            l.v6 = (l.v6 as i64).wrapping_add(7_i64);
            return Some(15);
        }
        15 => {
            let _ = ((l.s2.wrapping_add(0_i64)), l.v18);
            l.v91 = ((l.s1.wrapping_add(1_i64)) as i128);
            let _ = (0_i64, (l.s1.wrapping_add(3_i64)));
            l.v22 = ((l.v9.wrapping_add(313_i64)) as u64);
            return Some(if ((l.v22 as i64) < 11_i64) { 16 } else { 17 });
        }
        16 => {
            l.v93 = ((l.v91 as i64) as i128);
            let _ = (l.s1, 0_i64);
            let _ = ((l.v9.wrapping_add(313_i64)), ((l.v22 as i64).wrapping_add(1_i64)));
            l.v10 = (3_i64.wrapping_mul((l.v22 as i64)));
            let _ = ((l.v9.wrapping_add((l.v10.wrapping_add(45_i64)))), l.v14);
            let _ = ((l.v9.wrapping_add((l.v10.wrapping_add(46_i64)))), (l.v93 as i64));
            l.v11 = (32_i64.wrapping_mul((l.v22 as i64)));
            l.v12 = (l.s1 as i128);
            let _ = ((l.v9.wrapping_add((l.v11.wrapping_add(16_i64)))), (l.s1.wrapping_add(2_i64)));
            let _ = ((l.v9.wrapping_add(l.v11)), (l.v12 as i64));
            l.v8 = (l.s2.wrapping_add(0_i64));
            l.v6 = l.v83;
            l.v70 = l.v85;
            l.v78 = (l.v78 as i64).wrapping_add(1_i64) as i64;
            return Some(60);
        }
        17 => {
            l.v23 = (0_i64 as u64);
            l.v73 = l.v18;
            return Some(18);
        }
        18 => {
            return Some(if true { 19 } else { 26 });
        }
        19 => {
            l.v9 = (l.v9.wrapping_add(44_i64));
            return Some(if (l.v9 == 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(26);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v9.wrapping_add(313_i64)) <= 10_i64) { 23 } else { 25 });
        }
        23 => {
            l.v24 = l.v72;
            return Some(32);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(18);
        }
        26 => {
            l.v25 = malloc(&[728_i64]);
            return Some(if (l.v25 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = sub_16c986(&[8_i64, 728_i64]);
            return Some(29);
        }
        29 => {
            l.v24 = l.v25;
            let _ = ((l.v25.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v25.wrapping_add(313_i64)), 0_i64);
            let _ = ((l.v25.wrapping_add(79_i64)), l.v72);
            l.v23 = ((l.v75.wrapping_add(1_i64)) as u64);
            return Some(if (l.v75 == -1_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(31);
        }
        31 => {
            let _ = ((l.v72.wrapping_add(44_i64)), l.v25);
            let _ = ((l.v72.wrapping_add(312_i64)), 0_i64);
            l.v9 = l.v25;
            l.v75 = (l.v75 as i64).wrapping_add(1_i64) as i64;
            return Some(32);
        }
        32 => {
            l.v26 = malloc(&[632_i64]);
            return Some(if (l.v26 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(2);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v27 = l.v26;
            l.v76 = l.v24;
            let _ = ((l.v26.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v26.wrapping_add(313_i64)), 0_i64);
            l.v28 = (((l.v23 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v23 as i64) != 1_i64) { 36 } else { 42 });
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v29 = malloc(&[728_i64]);
            return Some(if (l.v29 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(28);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xfc8c80 | source=crates/kr-sim/src/game/ents.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc8c80_part1(l: &mut LocalsFC8C80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.v29.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v29.wrapping_add(313_i64)), 0_i64);
            let _ = ((l.v29.wrapping_add(79_i64)), l.v27);
            let _ = ((l.v27.wrapping_add(44_i64)), l.v29);
            let _ = ((l.v27.wrapping_add(312_i64)), 0_i64);
            l.v27 = l.v29;
            return Some(if ((((l.v28 as i64).wrapping_neg()).wrapping_neg()) != 0_i64) { 37 } else { 41 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v30 = ((l.v9.wrapping_add(313_i64)) as u64);
            return Some(if ((l.v30 as i64) >= 11_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_172620(&[33305312_i64, 32_i64, 0_i64]);
            return Some(44);
        }
        44 => {
            let _ = ((l.v9.wrapping_add(313_i64)), ((l.v30 as i64).wrapping_add(1_i64)));
            l.v31 = (3_i64.wrapping_mul((l.v30 as i64)));
            let _ = ((l.v9.wrapping_add((l.v31.wrapping_add(45_i64)))), l.v14);
            let _ = ((l.v9.wrapping_add((l.v31.wrapping_add(46_i64)))), (l.v91 as i64));
            let _ = ((l.v9.wrapping_add((32_i64.wrapping_mul((l.v30 as i64))))), 0_i64);
            let _ = ((l.v9.wrapping_add(((l.v30 as i64).wrapping_add(80_i64)))), l.v27);
            let _ = ((l.v27.wrapping_add(44_i64)), l.v9);
            let _ = ((l.v27.wrapping_add(312_i64)), ((l.v30 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v23 as i64) != 0_i64) { 45 } else { 59 });
        }
        45 => {
            return Some(if (((l.v23 as i64) & 7_i64) != 0_i64) { 46 } else { 54 });
        }
        46 => {
            l.v32 = 0_i64;
            return Some(47);
        }
        47 => {
            l.v9 = (l.v9.wrapping_add(((l.v9.wrapping_add(313_i64)).wrapping_add(79_i64))));
            l.v32 = (l.v32 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v23 as i64) & 7_i64) != l.v32) { 47 } else { 48 });
        }
        48 => {
            l.v33 = (((l.v23 as i64).wrapping_sub(l.v32)) as u64);
            return Some(if ((l.v23 as i64) >= 8_i64) { 49 } else { 53 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v34 = (l.v9.wrapping_add(((l.v9.wrapping_add(313_i64)).wrapping_add(79_i64))));
            l.v35 = (l.v34.wrapping_add(((8_i64.wrapping_mul((l.v34.wrapping_add(626_i64)))).wrapping_add(632_i64))));
            l.v36 = (l.v35.wrapping_add(((8_i64.wrapping_mul((l.v35.wrapping_add(626_i64)))).wrapping_add(632_i64))));
            l.v37 = (l.v36.wrapping_add(((8_i64.wrapping_mul((l.v36.wrapping_add(626_i64)))).wrapping_add(632_i64))));
            l.v38 = (l.v37.wrapping_add(((8_i64.wrapping_mul((l.v37.wrapping_add(626_i64)))).wrapping_add(632_i64))));
            l.v39 = (l.v38.wrapping_add(((8_i64.wrapping_mul((l.v38.wrapping_add(626_i64)))).wrapping_add(632_i64))));
            l.v40 = (l.v39.wrapping_add(((8_i64.wrapping_mul((l.v39.wrapping_add(626_i64)))).wrapping_add(632_i64))));
            l.v9 = (l.v40.wrapping_add(((8_i64.wrapping_mul((l.v40.wrapping_add(626_i64)))).wrapping_add(632_i64))));
            l.v33 = ((l.v33 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v33 as i64) != 0_i64) { 50 } else { 52 });
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(58);
        }
        54 => {
            l.v33 = ((l.v23 as i64) as u64);
            return Some(if ((l.v23 as i64) >= 8_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(51);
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
            l.v72 = l.v76;
            l.v8 = l.v73;
            l.v78 = (l.v78 as i64).wrapping_add(1_i64) as i64;
            return Some(60);
        }
        60 => {
            return Some(4);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (((l.s1.wrapping_add(2_i64)) != (l.s2.wrapping_add(2_i64))) || ({ let _ = ({ l.v21 = (l.s1.wrapping_add(1_i64)); (l.v21 as i64) }); (bcmp(&[(l.s1.wrapping_add(1_i64)), (l.s2.wrapping_add(1_i64)), (l.s1.wrapping_add(2_i64))]) != 0_i64) })) { 63 } else { 65 });
        }
        63 => {
            l.v6 = (l.v6 as i64).wrapping_add(7_i64);
            l.v18 = l.v8;
            return Some(15);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if (l.v14 != 0_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = free(&[l.v21]);
            return Some(67);
        }
        67 => {
            let _ = sub_f40b00(&[(l.s1.wrapping_add(3_i64))]);
            return Some(5);
        }
        68 => {
            return Some(if (l.v13 != l.v70) { 69 } else { 74 });
        }
        69 => {
            l.v6 = (l.v13.wrapping_add(7_i64));
            l.v83 = (l.v13.wrapping_add(7_i64));
            l.v14 = l.v13;
            l.v15 = (l.v13.wrapping_add(1_i64));
            return Some(if (l.v14 != -1_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(10);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v13 = l.v6;
            return Some(74);
        }
        74 => {
            l.v41 = l.v75;
            return Some(if (l.v70 != l.v13) { 75 } else { 80 });
        }
        75 => {
            l.v42 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v70.wrapping_sub(l.v13)).wrapping_div(_d) } }) as u64);
            l.v43 = (l.v13.wrapping_add(3_i64));
            return Some(76);
        }
        76 => {
            return Some(if ((l.v43.wrapping_sub(3_i64)) != 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = free(&[(l.v43.wrapping_sub(2_i64))]);
            return Some(78);
        }
        78 => {
            let _ = sub_f40b00(&[l.v43]);
            l.v43 = (l.v43 as i64).wrapping_add(7_i64);
            l.v42 = (l.v42 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v42 as i64) != 0_i64) { 76 } else { 79 });
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xfc8c80 | source=crates/kr-sim/src/game/ents.rs:? | blocks=80..98
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc8c80_part2(l: &mut LocalsFC8C80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (l.v84 != 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = free(&[l.ptr]);
            return Some(82);
        }
        82 => {
            return Some(if (l.v75 != 0_i64) { 83 } else { 96 });
        }
        83 => {
            l.v44 = l.v72;
            l.i = l.v75;
            return Some(84);
        }
        84 => {
            return Some(if (l.i != 0_i64) { 85 } else { 95 });
        }
        85 => {
            l.v46 = (l.v44.wrapping_add(313_i64));
            return Some(if ((l.v44.wrapping_add(313_i64)) == 0_i64) { 87 } else { 88 });
        }
        86 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(84);
        }
        87 => {
            let _ = sub_172620(&[0_i64, 25_i64, 0_i64]);
            return Some(88);
        }
        88 => {
            l.v47 = (l.v44.wrapping_add((l.v46.wrapping_add(79_i64))));
            l.v48 = ((l.v47.wrapping_add(626_i64)) as u64);
            return Some(if ((l.v48 as i64) < 5_i64) { 89 } else { 94 });
        }
        89 => {
            l.v77 = l.i;
            l.v49 = (l.v44.wrapping_add((l.v46.wrapping_add(78_i64))));
            l.v50 = ((5_i64.wrapping_sub((l.v48 as i64))) as u64);
            l.v51 = (l.v49.wrapping_add(626_i64));
            return Some(if ((5_i64.wrapping_sub((l.v48 as i64))) > l.v51) { 90 } else { 91 });
        }
        90 => {
            let _ = sub_172620(&[0_i64, 39_i64, 0_i64]);
            return Some(91);
        }
        91 => {
            l.v52 = (l.v46.wrapping_sub(1_i64));
            l.v53 = ((l.v51.wrapping_sub((l.v50 as i64))) as i32);
            let _ = ((l.v49.wrapping_add(626_i64)), (l.v51.wrapping_sub((l.v50 as i64))));
            let _ = ((l.v47.wrapping_add(626_i64)), 5_i64);
            l.v71 = l.v49;
            l.v74 = ((l.v48 as i64) as u64);
            let _ = memmove(&[(l.v47.wrapping_add(((24_i64.wrapping_mul((l.v50 as i64))).wrapping_add(360_i64)))), (l.v47.wrapping_add(360_i64)), (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v48 as i64)))))]);
            let _ = memmove(&[(l.v47.wrapping_add((32_i64.wrapping_mul((l.v50 as i64))))), l.v47, (32_i64.wrapping_mul((l.v74 as i64)))]);
            l.v89 = (3_i64.wrapping_mul((l.v51.wrapping_sub((l.v50 as i64)))));
            l.v90 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v50 as i64).wrapping_sub(1_i64)))))) as u64);
            let _ = memcpy(&[(l.v47.wrapping_add(360_i64)), (l.v71.wrapping_add(((24_i64.wrapping_mul((l.v51.wrapping_sub((l.v50 as i64))))).wrapping_add(384_i64)))), (l.v90 as i64)]);
            l.v88 = ((l.v51.wrapping_sub((l.v50 as i64))).wrapping_add(1_i64));
            l.v54 = ((32_i64.wrapping_mul(((l.v50 as i64).wrapping_sub(1_i64)))) as u32);
            let _ = memcpy(&[l.v47, (l.v71.wrapping_add((32_i64.wrapping_mul(((l.v53 as i64).wrapping_add(1_i64)))))), (l.v54 as i64)]);
            l.v55 = (32_i64.wrapping_mul((l.v53 as i64)));
            l.v56 = ((l.v71.wrapping_add(l.v55)) as i128);
            let _ = ((l.s1.wrapping_add(2_i64)), (l.v71.wrapping_add((l.v55.wrapping_add(16_i64)))));
            let _ = (l.s1, (l.v56 as i64));
            l.v57 = (3_i64.wrapping_mul(l.v52));
            l.v52 = (l.v52 as i64).wrapping_mul(32_i64);
            let _ = qmemcpy(&[l.s2, (l.v44.wrapping_add((l.v57.wrapping_add(45_i64)))), 0_i64]);
            l.v58 = ((l.v71.wrapping_add(((8_i64.wrapping_mul(l.v89)).wrapping_add(360_i64)))) as i128);
            let _ = ((l.v44.wrapping_add((l.v57.wrapping_add(47_i64)))), (l.v71.wrapping_add(((8_i64.wrapping_mul(l.v89)).wrapping_add(376_i64)))));
            let _ = ((l.v44.wrapping_add((l.v57.wrapping_add(45_i64)))), (l.v58 as i64));
            l.v59 = ((l.v44.wrapping_add(l.v52)) as i128);
            l.v81 = ((l.v44.wrapping_add((l.v52.wrapping_add(16_i64)))) as i128);
            l.v80 = ((l.v59 as i64) as i128);
            l.v60 = (l.s1 as i128);
            let _ = ((l.v44.wrapping_add((l.v52.wrapping_add(16_i64)))), (l.s1.wrapping_add(2_i64)));
            let _ = ((l.v44.wrapping_add(l.v52)), (l.v60 as i64));
            let _ = qmemcpy(&[(l.v47.wrapping_add(((l.v90 as i64).wrapping_add(360_i64)))), l.s2, 24_i64]);
            l.v61 = ((l.v80 as i64) as i128);
            let _ = ((l.v47.wrapping_add(((l.v54 as i64).wrapping_add(16_i64)))), (l.v81 as i64));
            let _ = ((l.v47.wrapping_add((l.v54 as i64))), (l.v61 as i64));
            l.i = l.v77;
            return Some(if (l.v77 != 1_i64) { 92 } else { 93 });
        }
        92 => {
            l.v62 = ((8_i64.wrapping_mul((l.v50 as i64))) as u64);
            let _ = memmove(&[((l.v62 as i64).wrapping_add((l.v47.wrapping_add(632_i64)))), (l.v47.wrapping_add(632_i64)), ((8_i64.wrapping_mul((l.v74 as i64))).wrapping_add(8_i64))]);
            let _ = memcpy(&[(l.v47.wrapping_add(632_i64)), (l.v71.wrapping_add(((8_i64.wrapping_mul(l.v88)).wrapping_add(632_i64)))), (l.v62 as i64)]);
            l.v63 = (l.v47.wrapping_add(632_i64));
            let _ = ((l.v63.wrapping_add(352_i64)), l.v47);
            let _ = ((l.v63.wrapping_add(624_i64)), 0_i64);
            l.v64 = (l.v47.wrapping_add(640_i64));
            let _ = ((l.v64.wrapping_add(352_i64)), l.v47);
            let _ = ((l.v64.wrapping_add(624_i64)), 1_i64);
            l.v65 = (l.v47.wrapping_add(648_i64));
            let _ = ((l.v65.wrapping_add(352_i64)), l.v47);
            let _ = ((l.v65.wrapping_add(624_i64)), 2_i64);
            l.v66 = (l.v47.wrapping_add(656_i64));
            let _ = ((l.v66.wrapping_add(352_i64)), l.v47);
            let _ = ((l.v66.wrapping_add(624_i64)), 3_i64);
            l.v67 = (l.v47.wrapping_add(664_i64));
            let _ = ((l.v67.wrapping_add(352_i64)), l.v47);
            let _ = ((l.v67.wrapping_add(624_i64)), 4_i64);
            l.v68 = (l.v47.wrapping_add(672_i64));
            let _ = ((l.v68.wrapping_add(352_i64)), l.v47);
            let _ = ((l.v68.wrapping_add(624_i64)), 5_i64);
            return Some(93);
        }
        93 => {
            l.v41 = l.v75;
            return Some(94);
        }
        94 => {
            l.v44 = l.v47;
            return Some(84);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.result = l.v87;
            let _ = (l.v87, l.v72);
            let _ = ((l.result.wrapping_add(1_i64)), l.v41);
            let _ = ((l.result.wrapping_add(2_i64)), l.v78);
            l._ret = l.result;
            return None;
        }
        97 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfc8c80 | size=2359B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc8c80(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsFC8C80 {
        a1,
        a2,
        i: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        s1: 0_i64,
        s2: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i128,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i128,
        v17: 0_i128,
        v18: 0_i64,
        v19: 0_i128,
        v20: 0_i128,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i32,
        v54: 0_u32,
        v55: 0_i64,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i128,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_i128,
        v93: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fc8c80_part0(&mut l, _pc),
            1 => sub_fc8c80_part1(&mut l, _pc),
            2 => sub_fc8c80_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xfc9960 | source=crates/kr-sim/src/game/ents.rs:? | blocks=69 | chunks=2
#[allow(dead_code)]
struct LocalsFC9960 {
    a1: i64,
    a2: i64,
    result: i8,
    v10: u64,
    v11: i8,
    v12: i64,
    v13: u64,
    v14: i8,
    v15: i64,
    v16: u64,
    v17: i8,
    v18: i64,
    v19: u64,
    v20: i8,
    v21: i64,
    v22: u64,
    v23: i8,
    v24: i64,
    v25: u64,
    v26: i8,
    v27: i64,
    v28: u16,
    v29: i32,
    v3: i32,
    v30: i64,
    v31: i64,
    v32: i8,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: u64,
    v37: u64,
    v38: u64,
    v39: u64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: i128,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i128,
    v49: i64,
    v50: f64,
    v51: i64,
    v52: i128,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/2 | addr=0xfc9960 | source=crates/kr-sim/src/game/ents.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc9960_part0(l: &mut LocalsFC9960, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = ((l.a2.wrapping_add(14_i64)) as i32);
            return Some(if ((l.v3 as i64) == 2_i64) { 1 } else { 4 });
        }
        1 => {
            l.result = (0_i64 as i8);
            return Some(2);
        }
        2 => {
            let _ = (l.a1, (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = ((l.v48 as i64), 0_i64);
            l.v49 = 0_i64;
            l.v6 = malloc(&[3_i64]);
            return Some(if (l.v6 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(67);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = ((l.v6.wrapping_add(2_i64)), 100_i64);
            let _ = (l.v6, 26995_i64);
            l.v44 = 3_i64;
            l.v45 = l.v6;
            l.v46 = 3_i64;
            l.v7 = l.a2;
            l.v8 = (l.a2.wrapping_shr((63_i64 as u32)));
            let _ = ((l.v41.wrapping_add(0_i64)), 2_i64);
            l.v42 = l.v8;
            let _ = ((l.v43 as i64), l.v7);
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(9);
        }
        9 => {
            l.v9 = malloc(&[1_i64]);
            return Some(if (l.v9 != 0_i64) { 10 } else { 66 });
        }
        10 => {
            let _ = (l.v9, 120_i64);
            l.v44 = 1_i64;
            l.v45 = l.v9;
            l.v46 = 1_i64;
            l.v10 = ((l.a2.wrapping_add(1_i64)) as u64);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v10 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 11 } else { 12 });
        }
        11 => {
            l.v11 = (0_i64 as i8);
            return Some(13);
        }
        12 => {
            l.v35 = ((l.v10 as i64) as u64);
            let _ = sub_1776f90(&[l.v41]);
            l.v10 = ((l.v35 as i64) as u64);
            l.v11 = (2_i64 as i8);
            return Some(13);
        }
        13 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v11 as i64));
            l.v42 = 2_i64;
            let _ = ((l.v43 as i64), (l.v10 as i64));
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(15);
        }
        15 => {
            l.v12 = malloc(&[1_i64]);
            return Some(if (l.v12 != 0_i64) { 16 } else { 65 });
        }
        16 => {
            let _ = (l.v12, 121_i64);
            l.v44 = 1_i64;
            l.v45 = l.v12;
            l.v46 = 1_i64;
            l.v13 = ((l.a2.wrapping_add(2_i64)) as u64);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v13 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 17 } else { 18 });
        }
        17 => {
            l.v14 = (0_i64 as i8);
            return Some(19);
        }
        18 => {
            l.v36 = ((l.v13 as i64) as u64);
            let _ = sub_1776f90(&[l.v41]);
            l.v13 = ((l.v36 as i64) as u64);
            l.v14 = (2_i64 as i8);
            return Some(19);
        }
        19 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v14 as i64));
            l.v42 = 2_i64;
            let _ = ((l.v43 as i64), (l.v13 as i64));
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(21);
        }
        21 => {
            l.v15 = malloc(&[1_i64]);
            return Some(if (l.v15 != 0_i64) { 22 } else { 64 });
        }
        22 => {
            let _ = (l.v15, 122_i64);
            l.v44 = 1_i64;
            l.v45 = l.v15;
            l.v46 = 1_i64;
            l.v16 = ((l.a2.wrapping_add(3_i64)) as u64);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v16 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 23 } else { 24 });
        }
        23 => {
            l.v17 = (0_i64 as i8);
            return Some(25);
        }
        24 => {
            l.v37 = ((l.v16 as i64) as u64);
            let _ = sub_1776f90(&[l.v41]);
            l.v16 = ((l.v37 as i64) as u64);
            l.v17 = (2_i64 as i8);
            return Some(25);
        }
        25 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v17 as i64));
            l.v42 = 2_i64;
            let _ = ((l.v43 as i64), (l.v16 as i64));
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(27);
        }
        27 => {
            l.v18 = malloc(&[1_i64]);
            return Some(if (l.v18 != 0_i64) { 28 } else { 63 });
        }
        28 => {
            let _ = (l.v18, 114_i64);
            l.v44 = 1_i64;
            l.v45 = l.v18;
            l.v46 = 1_i64;
            l.v19 = ((l.a2.wrapping_add(4_i64)) as u64);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v19 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 29 } else { 30 });
        }
        29 => {
            l.v20 = (0_i64 as i8);
            return Some(31);
        }
        30 => {
            l.v38 = ((l.v19 as i64) as u64);
            let _ = sub_1776f90(&[l.v41]);
            l.v19 = ((l.v38 as i64) as u64);
            l.v20 = (2_i64 as i8);
            return Some(31);
        }
        31 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v20 as i64));
            l.v42 = 2_i64;
            let _ = ((l.v43 as i64), (l.v19 as i64));
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 32 } else { 33 });
        }
        32 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(33);
        }
        33 => {
            l.v21 = malloc(&[1_i64]);
            return Some(if (l.v21 != 0_i64) { 34 } else { 62 });
        }
        34 => {
            let _ = (l.v21, 104_i64);
            l.v44 = 1_i64;
            l.v45 = l.v21;
            l.v46 = 1_i64;
            l.v22 = ((l.a2.wrapping_add(5_i64)) as u64);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v22 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 35 } else { 36 });
        }
        35 => {
            l.v23 = (0_i64 as i8);
            return Some(37);
        }
        36 => {
            l.v39 = ((l.v22 as i64) as u64);
            let _ = sub_1776f90(&[l.v41]);
            l.v22 = ((l.v39 as i64) as u64);
            l.v23 = (2_i64 as i8);
            return Some(37);
        }
        37 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v23 as i64));
            l.v42 = 2_i64;
            let _ = ((l.v43 as i64), (l.v22 as i64));
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(39);
        }
        39 => {
            l.v24 = malloc(&[3_i64]);
            return Some(if (l.v24 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xfc9960 | source=crates/kr-sim/src/game/ents.rs:? | blocks=40..69
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fc9960_part1(l: &mut LocalsFC9960, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c00d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc9f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(67);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = ((l.v24.wrapping_add(2_i64)), 72_i64);
            let _ = (l.v24, 25192_i64);
            l.v44 = 3_i64;
            l.v45 = l.v24;
            l.v46 = 3_i64;
            l.v25 = ((l.a2.wrapping_add(6_i64)) as u64);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v25 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 43 } else { 44 });
        }
        43 => {
            l.v26 = (0_i64 as i8);
            return Some(45);
        }
        44 => {
            l.v40 = ((l.v25 as i64) as u64);
            let _ = sub_1776f90(&[l.v41]);
            l.v25 = ((l.v40 as i64) as u64);
            l.v26 = (2_i64 as i8);
            return Some(45);
        }
        45 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v26 as i64));
            l.v42 = 2_i64;
            let _ = ((l.v43 as i64), (l.v25 as i64));
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(47);
        }
        47 => {
            l.v27 = malloc(&[3_i64]);
            return Some(if (l.v27 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(67);
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = ((l.v27.wrapping_add(2_i64)), 112_i64);
            let _ = (l.v27, 28532_i64);
            l.v44 = 3_i64;
            l.v45 = l.v27;
            l.v46 = 3_i64;
            return Some(if ((l.v3 as i64) != 1_i64) { 51 } else { 53 });
        }
        51 => {
            l.v32 = (0_i64 as i8);
            return Some(55);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v28 = ((l.a2.wrapping_add(32_i64)) as u16);
            l.v29 = ((l.a2.wrapping_add(15_i64)) as i32);
            l.v30 = malloc(&[64_i64]);
            return Some(if (l.v30 != 0_i64) { 54 } else { 59 });
        }
        54 => {
            l.v31 = l.v30;
            l.v50 = ((l.v29 as i64) as f64);
            l.v51 = 2_i64;
            l.v52 = (l.v30 as i128);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            let _ = sub_1776f90(&[l.v41]);
            let _ = (l.v31, 2_i64);
            let _ = ((l.v31.wrapping_add(1_i64)), 2_i64);
            let _ = ((l.v31.wrapping_add(2_i64)), (l.v50 as i64));
            let _ = (((l.v52 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v41.wrapping_add(0_i64)), 0_i64);
            let _ = sub_1776f90(&[l.v41]);
            let _ = ((l.v31.wrapping_add(32_i64)), 2_i64);
            let _ = ((l.v31.wrapping_add(5_i64)), 2_i64);
            let _ = ((l.v31.wrapping_add(6_i64)), (l.v28 as i64));
            let _ = (((l.v52 as i64).wrapping_add(1_i64)), 2_i64);
            l.v32 = (4_i64 as i8);
            return Some(55);
        }
        55 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v32 as i64));
            l.v42 = 2_i64;
            l.v43 = ((l.v52 as i64) as i128);
            let _ = sub_c00d10(&[l.v47, (l.v48 as i64), l.v44, l.v41]);
            return Some(if ((l.v47.wrapping_add(0_i64)) != 255_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = sub_f40b00(&[l.v47]);
            return Some(57);
        }
        57 => {
            let _ = ((l.a1.wrapping_add(24_i64)), l.v49);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v48 as i64));
            l.result = (5_i64 as i8);
            return Some(2);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = sub_16c973(&[8_i64, 64_i64]);
            l._ret = (sub_fc9f90(&[l.v33, l.v34]) as i8);
            return None;
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(67);
        }
        67 => {
            let _ = sub_16c973(&[1_i64, 3_i64]);
            return Some(60);
        }
        68 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfc9960 | size=1584B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc9960(mut a1: i64, mut a2: i64) -> i8 {
    let mut l = LocalsFC9960 {
        a1,
        a2,
        result: 0_i8,
        v10: 0_u64,
        v11: 0_i8,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_i8,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i8,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_i8,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i8,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i8,
        v27: 0_i64,
        v28: 0_u16,
        v29: 0_i32,
        v3: 0_i32,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0_u64,
        v39: 0_u64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i128,
        v49: 0_i64,
        v50: 0.0_f64,
        v51: 0_i64,
        v52: 0_i128,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fc9960_part0(&mut l, _pc),
            1 => sub_fc9960_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xfc9f90 | size=388B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fc9f90(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i8 = 0_i8;
    let mut v13: f64 = 0.0_f64;
    let mut v14: u64 = 0_u64;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: i8 = 0_i8;
    let mut v8: u64 = 0_u64;
    let mut v9: i8 = 0_i8;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fca120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = malloc(&[96_i64]);
    if (v4 != 0_i64) {
        v5 = v4;
        let _ = ((v18 as i64), 3_i64);
        let _ = (((v18 as i64).wrapping_add(1_i64)), v4);
        v19 = 0_i64;
        v6 = (a2 as u64);
        let _ = ((v17.wrapping_add(0_i64)), 0_i64);
        if ((((v6 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) {
            v7 = (0_i64 as i8);
        } else {
            v14 = ((v6 as i64) as u64);
            let _ = sub_1776f90(&[v17]);
            v6 = ((v14 as i64) as u64);
            v7 = (2_i64 as i8);
        }
        let _ = (v5, (v7 as i64));
        let _ = ((v5.wrapping_add(1_i64)), 2_i64);
        let _ = ((v5.wrapping_add(2_i64)), (v6 as i64));
        v19 = 1_i64;
        v8 = ((a2.wrapping_add(1_i64)) as u64);
        let _ = ((v17.wrapping_add(0_i64)), 0_i64);
        if ((((v8 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) {
            v9 = (0_i64 as i8);
        } else {
            v15 = ((v8 as i64) as u64);
            let _ = sub_1776f90(&[v17]);
            v8 = ((v15 as i64) as u64);
            v9 = (2_i64 as i8);
        }
        let _ = ((v5.wrapping_add(32_i64)), (v9 as i64));
        let _ = ((v5.wrapping_add(5_i64)), 2_i64);
        let _ = ((v5.wrapping_add(6_i64)), (v8 as i64));
        v19 = 2_i64;
        v10 = ((a2.wrapping_add(2_i64)) as u64);
        let _ = ((v17.wrapping_add(0_i64)), 0_i64);
        if ((((v10 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) {
            v11 = (0_i64 as i8);
        } else {
            v16 = ((v10 as i64) as u64);
            let _ = sub_1776f90(&[v17]);
            v10 = ((v16 as i64) as u64);
            v11 = (2_i64 as i8);
        }
        let _ = ((v5.wrapping_add(64_i64)), (v11 as i64));
        let _ = ((v5.wrapping_add(9_i64)), 2_i64);
        let _ = ((v5.wrapping_add(10_i64)), (v10 as i64));
        v19 = 3_i64;
        let _ = ((v17.wrapping_add(7_i64)), (v18 as i64));
        let _ = ((v17.wrapping_add(23_i64)), 3_i64);
        let _ = (a1, 4_i64);
        result = (v17.wrapping_add(15_i64));
        let _ = qmemcpy(&[(a1.wrapping_add(1_i64)), v17, 31_i64]);
    } else {
        v13 = (sub_16c973(&[8_i64, 96_i64]) as f64);
        return sub_fca120(&[(v13 as i64)]);
    }
    return result;
    0_i64
}

// split-locals | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=396 | chunks=10
#[allow(dead_code)]
struct LocalsFCA120 {
    a1: i64,
    i: i64,
    ptr: i64,
    ptra: i64,
    ptrb: i64,
    si128: i128,
    v1: i64,
    v10: u64,
    v100: i64,
    v101: u64,
    v102: i64,
    v103: i64,
    v108: u64,
    v109: u64,
    v11: u64,
    v110: u64,
    v111: u64,
    v112: u64,
    v113: u64,
    v114: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: u64,
    v18: u64,
    v19: i64,
    v2: i64,
    v20: u64,
    v21: i64,
    v22: u64,
    v23: u64,
    v24: bool,
    v25: bool,
    v26: u64,
    v27: u64,
    v28: i64,
    v29: i64,
    v3: u64,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: u64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: u64,
    v38: u64,
    v39: bool,
    v4: u64,
    v40: u64,
    v41: u64,
    v42: i64,
    v43: bool,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i64,
    v5: i64,
    v50: i64,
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
    v63: i64,
    v64: i64,
    v65: u64,
    v66: i64,
    v67: u64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: u64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: u64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: u64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part0(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = (l.a1.wrapping_add(272_i64));
            return Some(if (l.v2 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(157);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v101 = ((l.a1.wrapping_add(280_i64)) as u64);
            return Some(if ((l.a1.wrapping_add(288_i64)) == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(135);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v114 = (l.a1.wrapping_add(288_i64));
            l.v3 = ((l.a1.wrapping_add(272_i64)) as u64);
            l.v2 = 0_i64;
            l.v4 = ((l.a1.wrapping_add(280_i64)) as u64);
            return Some(7);
        }
        7 => {
            return Some(if (l.v2 != 0_i64) { 8 } else { 13 });
        }
        8 => {
            return Some(if ((l.v4 as i64) < (l.v2.wrapping_add(3591_i64))) { 9 } else { 11 });
        }
        9 => {
            return Some(33);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(37);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if ((l.v4 as i64) == 0_i64) { 14 } else { 16 });
        }
        14 => {
            l.v2 = (l.v3 as i64);
            return Some(31);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v2 = (l.v3 as i64);
            return Some(if (((l.v4 as i64) & 7_i64) == 0_i64) { 17 } else { 25 });
        }
        17 => {
            l.v7 = ((l.v4 as i64) as u64);
            return Some(if ((l.v4 as i64) < 8_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(31);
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
            l.v2 = ((((((((l.v2.wrapping_add(898_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v7 = ((l.v7 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 21 } else { 23 });
        }
        23 => {
            return Some(31);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v6 = 0_i64;
            return Some(26);
        }
        26 => {
            l.v2 = (l.v2.wrapping_add(898_i64));
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v4 as i64) & 7_i64) != l.v6) { 26 } else { 27 });
        }
        27 => {
            l.v7 = (((l.v4 as i64).wrapping_sub(l.v6)) as u64);
            return Some(if ((l.v4 as i64) >= 8_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(22);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v4 = (0_i64 as u64);
            l.v3 = (0_i64 as u64);
            return Some(if ((l.v2.wrapping_add(3591_i64)) != 0_i64) { 32 } else { 35 });
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v5 = l.v2;
            return Some(42);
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
            l.v5 = l.v2;
            return Some(if (l.v2 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            l.v64 = l.v2;
            return Some(267);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part1(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v3 = (l.v3 as i64).wrapping_add(1_i64) as u64;
            l.v4 = ((l.v2.wrapping_add(3590_i64)) as u64);
            let _ = free(&[l.v2]);
            l.v2 = l.v5;
            return Some(if ((l.v4 as i64) >= (l.v5.wrapping_add(3591_i64))) { 36 } else { 41 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if ((l.v3 as i64) != 0_i64) { 43 } else { 59 });
        }
        43 => {
            l.v8 = (l.v5.wrapping_add(((l.v4 as i64).wrapping_add(899_i64))));
            return Some(if (((l.v3 as i64) & 7_i64) != 0_i64) { 44 } else { 50 });
        }
        44 => {
            l.v9 = 0_i64;
            return Some(45);
        }
        45 => {
            l.v2 = l.v8;
            l.v8 = (l.v8.wrapping_add(7184_i64));
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v3 as i64) & 7_i64) != l.v9) { 45 } else { 46 });
        }
        46 => {
            l.v10 = (((l.v3 as i64).wrapping_sub(l.v9)) as u64);
            return Some(if ((l.v3 as i64) < 8_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(52);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(55);
        }
        50 => {
            l.v10 = ((l.v3 as i64) as u64);
            return Some(if ((l.v3 as i64) < 8_i64) { 51 } else { 54 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v11 = (0_i64 as u64);
            return Some(60);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v2 = (((((((l.v8.wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v8 = (l.v2.wrapping_add(898_i64));
            l.v10 = ((l.v10 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v10 as i64) != 0_i64) { 56 } else { 57 });
        }
        57 => {
            return Some(52);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v11 = (((l.v4 as i64).wrapping_add(1_i64)) as u64);
            l.v2 = l.v5;
            return Some(60);
        }
        60 => {
            l.v101 = ((l.v11 as i64) as u64);
            l.v12 = (81_i64.wrapping_mul((l.v4 as i64)));
            l.v13 = (l.v5.wrapping_add(((81_i64.wrapping_mul((l.v4 as i64))).wrapping_add(1_i64))));
            return Some(if ((l.v5.wrapping_add((l.v12.wrapping_add(24_i64)))) != 0_i64) { 61 } else { 62 });
        }
        61 => {
            let _ = free(&[(l.v13.wrapping_add(192_i64))]);
            return Some(62);
        }
        62 => {
            let _ = sub_f40b00(&[(l.v13.wrapping_add(456_i64))]);
            l.v14 = (l.v13.wrapping_add(216_i64));
            l.v15 = (l.v13.wrapping_add(224_i64));
            return Some(if (l.v15 != 0_i64) { 63 } else { 70 });
        }
        63 => {
            l.v16 = (l.v14.wrapping_add(4_i64));
            return Some(64);
        }
        64 => {
            return Some(if ((l.v16.wrapping_sub(4_i64)) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            let _ = free(&[(l.v16.wrapping_sub(3_i64))]);
            return Some(66);
        }
        66 => {
            return Some(if ((l.v16.wrapping_sub(1_i64)) > 0_i64) { 67 } else { 68 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v16 = (l.v16 as i64).wrapping_add(6_i64);
            l.v15 = (l.v15 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v15 != 0_i64) { 64 } else { 69 });
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if ((l.v13.wrapping_add(208_i64)) != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[l.v14]);
            return Some(72);
        }
        72 => {
            return Some(if ((l.v13.wrapping_add(232_i64)) != 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = free(&[(l.v13.wrapping_add(240_i64))]);
            return Some(74);
        }
        74 => {
            l.v17 = ((l.v13.wrapping_add(256_i64)) as u64);
            l.v18 = ((l.v13.wrapping_add(280_i64)) as u64);
            l.ptr = l.v13;
            return Some(if ((l.v18 as i64) != 0_i64) { 75 } else { 94 });
        }
        75 => {
            l.v19 = (l.v13.wrapping_add(264_i64));
            l.v20 = ((l.v13.wrapping_add(272_i64)) as u64);
            l.v21 = (l.v13.wrapping_add(256_i64));
            return Some(if ((l.v20 as i64) < (l.v17 as i64)) { 76 } else { 77 });
        }
        76 => {
            l.v21 = 0_i64;
            return Some(77);
        }
        77 => {
            l.v22 = (((l.v17 as i64).wrapping_sub(((l.v20 as i64).wrapping_sub(l.v21)))) as u64);
            l.v23 = ((((l.v20 as i64).wrapping_sub(l.v21)).wrapping_add((l.v18 as i64))) as u64);
            l.v110 = ((l.v13.wrapping_add(280_i64)) as u64);
            l.v108 = ((l.v22 as i64) as u64);
            l.v24 = ((if ((l.v18 as i64) < (l.v22 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v26 = (((l.v18 as i64).wrapping_sub((l.v22 as i64))) as u64);
            l.v25 = ((if (((l.v24 as i64) != 0_i64) || ((l.v26 as i64) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v24 as i64) != 0_i64) { 78 } else { 79 });
        }
        78 => {
            l.v26 = (0_i64 as u64);
            return Some(79);
        }
        79 => {
            l.v112 = ((l.v13.wrapping_add(256_i64)) as u64);
            return Some(if (!((l.v25 as i64) != 0_i64)) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part2(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v23 = ((l.v13.wrapping_add(256_i64)) as u64);
            return Some(81);
        }
        81 => {
            l.v27 = (((l.v23 as i64).wrapping_sub(((l.v20 as i64).wrapping_sub(l.v21)))) as u64);
            return Some(if ((l.v27 as i64) != 0_i64) { 82 } else { 87 });
        }
        82 => {
            l.v45 = (l.v19.wrapping_add((((80_i64.wrapping_mul((l.v20 as i64))).wrapping_sub((80_i64.wrapping_mul(l.v21)))).wrapping_add(8_i64))));
            return Some(83);
        }
        83 => {
            return Some(if ((l.v45.wrapping_sub(1_i64)) != 0_i64) { 84 } else { 85 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v45 = (l.v45 as i64).wrapping_add(10_i64);
            l.v27 = (l.v27 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v27 as i64) != 0_i64) { 83 } else { 86 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v13 = l.ptr;
            l.v17 = ((l.v112 as i64) as u64);
            return Some(if ((l.v108 as i64) < (l.v110 as i64)) { 88 } else { 93 });
        }
        88 => {
            l.v28 = (l.v19.wrapping_add(8_i64));
            return Some(89);
        }
        89 => {
            return Some(if ((l.v28.wrapping_sub(1_i64)) != 0_i64) { 90 } else { 91 });
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v28 = (l.v28 as i64).wrapping_add(10_i64);
            l.v26 = (l.v26 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v26 as i64) != 0_i64) { 89 } else { 92 });
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(if ((l.v17 as i64) != 0_i64) { 95 } else { 96 });
        }
        95 => {
            let _ = free(&[(l.v13.wrapping_add(264_i64))]);
            return Some(96);
        }
        96 => {
            l.v29 = (l.v13.wrapping_add(296_i64));
            l.v30 = (l.v13.wrapping_add(304_i64));
            return Some(if (l.v30 != 0_i64) { 97 } else { 102 });
        }
        97 => {
            l.v31 = (l.v29.wrapping_add(1_i64));
            return Some(98);
        }
        98 => {
            return Some(if ((l.v31.wrapping_sub(1_i64)) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v31 = (l.v31 as i64).wrapping_add(5_i64);
            l.v30 = (l.v30 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v30 != 0_i64) { 98 } else { 101 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(if ((l.v13.wrapping_add(288_i64)) != 0_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = free(&[l.v29]);
            return Some(104);
        }
        104 => {
            return Some(if ((l.v13.wrapping_add(312_i64)) != 0_i64) { 105 } else { 106 });
        }
        105 => {
            let _ = free(&[(l.v13.wrapping_add(320_i64))]);
            return Some(106);
        }
        106 => {
            return Some(if ((l.v13.wrapping_add(344_i64)) != 0_i64) { 107 } else { 108 });
        }
        107 => {
            let _ = free(&[(l.v13.wrapping_add(352_i64))]);
            return Some(108);
        }
        108 => {
            l.v32 = ((l.v13.wrapping_add(392_i64)) as u64);
            l.v33 = ((l.v13.wrapping_add(416_i64)) as u64);
            return Some(if ((l.v33 as i64) != 0_i64) { 109 } else { 128 });
        }
        109 => {
            l.v34 = (l.v13.wrapping_add(400_i64));
            l.v35 = ((l.v13.wrapping_add(408_i64)) as u64);
            l.v36 = (l.v13.wrapping_add(392_i64));
            return Some(if ((l.v35 as i64) < (l.v32 as i64)) { 110 } else { 111 });
        }
        110 => {
            l.v36 = 0_i64;
            return Some(111);
        }
        111 => {
            l.v37 = (((l.v32 as i64).wrapping_sub(((l.v35 as i64).wrapping_sub(l.v36)))) as u64);
            l.v38 = ((((l.v35 as i64).wrapping_sub(l.v36)).wrapping_add((l.v33 as i64))) as u64);
            l.v111 = ((l.v13.wrapping_add(416_i64)) as u64);
            l.v109 = ((l.v37 as i64) as u64);
            l.v24 = ((if ((l.v33 as i64) < (l.v37 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v40 = (((l.v33 as i64).wrapping_sub((l.v37 as i64))) as u64);
            l.v39 = ((if (((l.v24 as i64) != 0_i64) || ((l.v40 as i64) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v24 as i64) != 0_i64) { 112 } else { 113 });
        }
        112 => {
            l.v40 = (0_i64 as u64);
            return Some(113);
        }
        113 => {
            l.v113 = ((l.v13.wrapping_add(392_i64)) as u64);
            return Some(if (!((l.v39 as i64) != 0_i64)) { 114 } else { 115 });
        }
        114 => {
            l.v38 = ((l.v13.wrapping_add(392_i64)) as u64);
            return Some(115);
        }
        115 => {
            l.v41 = (((l.v38 as i64).wrapping_sub(((l.v35 as i64).wrapping_sub(l.v36)))) as u64);
            return Some(if ((l.v41 as i64) != 0_i64) { 116 } else { 121 });
        }
        116 => {
            l.v46 = (l.v34.wrapping_add((((80_i64.wrapping_mul((l.v35 as i64))).wrapping_sub((80_i64.wrapping_mul(l.v36)))).wrapping_add(64_i64))));
            return Some(117);
        }
        117 => {
            return Some(if ((l.v46.wrapping_sub(1_i64)) != 0_i64) { 118 } else { 119 });
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v46 = (l.v46 as i64).wrapping_add(10_i64);
            l.v41 = (l.v41 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v41 as i64) != 0_i64) { 117 } else { 120 });
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part3(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v13 = l.ptr;
            l.v32 = ((l.v113 as i64) as u64);
            return Some(if ((l.v109 as i64) < (l.v111 as i64)) { 122 } else { 127 });
        }
        122 => {
            l.v42 = (l.v34.wrapping_add(64_i64));
            return Some(123);
        }
        123 => {
            return Some(if ((l.v42.wrapping_sub(1_i64)) != 0_i64) { 124 } else { 125 });
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v42 = (l.v42 as i64).wrapping_add(10_i64);
            l.v40 = (l.v40 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v40 as i64) != 0_i64) { 123 } else { 126 });
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if ((l.v32 as i64) != 0_i64) { 129 } else { 130 });
        }
        129 => {
            let _ = free(&[(l.v13.wrapping_add(400_i64))]);
            return Some(130);
        }
        130 => {
            l.v43 = ((if ((l.v13.wrapping_add(424_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v44 = l.v13;
            l.v4 = ((l.v101 as i64) as u64);
            return Some(if (!((l.v43 as i64) != 0_i64)) { 131 } else { 132 });
        }
        131 => {
            let _ = free(&[(l.v44.wrapping_add(432_i64))]);
            return Some(132);
        }
        132 => {
            l.v3 = (0_i64 as u64);
            l.v114 = (l.v114 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v114 != 0_i64) { 7 } else { 133 });
        }
        133 => {
            l.v1 = l.a1;
            return Some(if (l.v2 == 0_i64) { 134 } else { 151 });
        }
        134 => {
            l.v2 = 0_i64;
            return Some(135);
        }
        135 => {
            return Some(if ((l.v101 as i64) != 0_i64) { 136 } else { 150 });
        }
        136 => {
            return Some(if (((l.v101 as i64) & 7_i64) != 0_i64) { 137 } else { 145 });
        }
        137 => {
            l.v47 = 0_i64;
            return Some(138);
        }
        138 => {
            l.v2 = (l.v2.wrapping_add(898_i64));
            l.v47 = (l.v47 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v101 as i64) & 7_i64) != l.v47) { 138 } else { 139 });
        }
        139 => {
            l.v48 = (((l.v101 as i64).wrapping_sub(l.v47)) as u64);
            return Some(if ((l.v101 as i64) >= 8_i64) { 140 } else { 144 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v2 = ((((((((l.v2.wrapping_add(898_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64)).wrapping_add(7184_i64));
            l.v48 = ((l.v48 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v48 as i64) != 0_i64) { 141 } else { 143 });
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(149);
        }
        145 => {
            l.v48 = ((l.v101 as i64) as u64);
            return Some(if ((l.v101 as i64) >= 8_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(142);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v49 = l.v2;
            return Some(if (l.v2 != 0_i64) { 152 } else { 155 });
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v50 = l.v49;
            let _ = free(&[l.v2]);
            l.v49 = l.v50;
            l.v2 = l.v50;
            return Some(if (l.v50 != 0_i64) { 153 } else { 154 });
        }
        154 => {
            return Some(156);
        }
        155 => {
            l.v50 = l.v2;
            return Some(156);
        }
        156 => {
            let _ = free(&[l.v50]);
            return Some(157);
        }
        157 => {
            l.ptra = (l.v1.wrapping_add(8_i64));
            l.v102 = (l.v1.wrapping_add(16_i64));
            return Some(if (l.v102 != 0_i64) { 158 } else { 203 });
        }
        158 => {
            l.i = 0_i64;
            return Some(159);
        }
        159 => {
            return Some(if (l.i != l.v102) { 160 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part4(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v52 = (l.ptra.wrapping_add((200_i64.wrapping_mul(l.i))));
            return Some(if (l.v52 != 0_i64) { 162 } else { 163 });
        }
        161 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(159);
        }
        162 => {
            let _ = free(&[(l.v52.wrapping_add(1_i64))]);
            return Some(163);
        }
        163 => {
            l.v53 = (l.v52.wrapping_add(4_i64));
            l.v54 = (l.v52.wrapping_add(5_i64));
            return Some(if (l.v54 != 0_i64) { 164 } else { 197 });
        }
        164 => {
            l.v55 = (l.v53.wrapping_add(40_i64));
            return Some(165);
        }
        165 => {
            return Some(if ((l.v55.wrapping_sub(40_i64)) > 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = free(&[(l.v55.wrapping_sub(39_i64))]);
            return Some(167);
        }
        167 => {
            return Some(if ((l.v55.wrapping_sub(37_i64)) > 0_i64) { 168 } else { 169 });
        }
        168 => {
            let _ = free(&[(l.v55.wrapping_sub(36_i64))]);
            return Some(169);
        }
        169 => {
            return Some(if ((l.v55.wrapping_sub(34_i64)) > 0_i64) { 170 } else { 171 });
        }
        170 => {
            let _ = free(&[(l.v55.wrapping_sub(33_i64))]);
            return Some(171);
        }
        171 => {
            return Some(if ((l.v55.wrapping_sub(31_i64)) > 0_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = free(&[(l.v55.wrapping_sub(30_i64))]);
            return Some(173);
        }
        173 => {
            l.v56 = (l.v55.wrapping_sub(28_i64));
            return Some(if (l.v56 != -1_i64) { 174 } else { 191 });
        }
        174 => {
            return Some(if (l.v56 != 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = free(&[(l.v55.wrapping_sub(27_i64))]);
            return Some(176);
        }
        176 => {
            return Some(if ((l.v55.wrapping_sub(25_i64)) != 0_i64) { 177 } else { 178 });
        }
        177 => {
            let _ = free(&[(l.v55.wrapping_sub(24_i64))]);
            return Some(178);
        }
        178 => {
            return Some(if ((l.v55.wrapping_sub(22_i64)) != 0_i64) { 179 } else { 180 });
        }
        179 => {
            let _ = free(&[(l.v55.wrapping_sub(21_i64))]);
            return Some(180);
        }
        180 => {
            return Some(if ((l.v55.wrapping_sub(19_i64)) != 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = free(&[(l.v55.wrapping_sub(18_i64))]);
            return Some(182);
        }
        182 => {
            return Some(if ((l.v55.wrapping_sub(16_i64)) != 0_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = free(&[(l.v55.wrapping_sub(15_i64))]);
            return Some(184);
        }
        184 => {
            return Some(if ((l.v55.wrapping_sub(13_i64)) != 0_i64) { 185 } else { 186 });
        }
        185 => {
            let _ = free(&[(l.v55.wrapping_sub(12_i64))]);
            return Some(186);
        }
        186 => {
            return Some(if ((l.v55.wrapping_sub(10_i64)) != 0_i64) { 187 } else { 188 });
        }
        187 => {
            let _ = free(&[(l.v55.wrapping_sub(9_i64))]);
            return Some(188);
        }
        188 => {
            return Some(if ((l.v55.wrapping_sub(7_i64)) != 0_i64) { 189 } else { 190 });
        }
        189 => {
            let _ = free(&[(l.v55.wrapping_sub(6_i64))]);
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(if ((l.v55.wrapping_sub(4_i64)) > 0_i64) { 192 } else { 193 });
        }
        192 => {
            let _ = free(&[(l.v55.wrapping_sub(3_i64))]);
            return Some(193);
        }
        193 => {
            return Some(if ((l.v55.wrapping_sub(1_i64)) > 0_i64) { 194 } else { 195 });
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v55 = (l.v55 as i64).wrapping_add(51_i64);
            l.v54 = (l.v54 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v54 != 0_i64) { 165 } else { 196 });
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(if ((l.v52.wrapping_add(3_i64)) != 0_i64) { 198 } else { 199 });
        }
        198 => {
            let _ = free(&[l.v53]);
            return Some(199);
        }
        199 => {
            return Some(if ((l.v52.wrapping_add(6_i64)) != 0_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part5(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = free(&[(l.v52.wrapping_add(7_i64))]);
            return Some(201);
        }
        201 => {
            let _ = sub_f40b00(&[(l.v52.wrapping_add(72_i64))]);
            return Some(159);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v57 = l.a1;
            return Some(if (l.a1 != 0_i64) { 204 } else { 205 });
        }
        204 => {
            let _ = free(&[l.ptra]);
            return Some(205);
        }
        205 => {
            l.v58 = (l.a1.wrapping_add(32_i64));
            l.v59 = (l.a1.wrapping_add(40_i64));
            return Some(if (l.v59 != 0_i64) { 206 } else { 211 });
        }
        206 => {
            l.v60 = (l.v58.wrapping_add(24_i64));
            return Some(207);
        }
        207 => {
            return Some(if ((l.v60.wrapping_sub(3_i64)) != 0_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = free(&[(l.v60.wrapping_sub(2_i64))]);
            return Some(209);
        }
        209 => {
            let _ = sub_f40b00(&[l.v60]);
            l.v60 = (l.v60 as i64).wrapping_add(13_i64);
            l.v59 = (l.v59 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v59 != 0_i64) { 207 } else { 210 });
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(if ((l.a1.wrapping_add(24_i64)) != 0_i64) { 212 } else { 213 });
        }
        212 => {
            let _ = free(&[l.v58]);
            return Some(213);
        }
        213 => {
            l.v61 = (l.a1.wrapping_add(296_i64));
            return Some(if (l.v61 != 0_i64) { 214 } else { 301 });
        }
        214 => {
            l.v62 = ((l.a1.wrapping_add(304_i64)) as u64);
            l.v63 = (l.a1.wrapping_add(312_i64));
            return Some(if (l.v63 != 0_i64) { 215 } else { 279 });
        }
        215 => {
            l.v64 = 0_i64;
            l.v65 = ((l.a1.wrapping_add(296_i64)) as u64);
            return Some(216);
        }
        216 => {
            return Some(if (l.v64 != 0_i64) { 217 } else { 247 });
        }
        217 => {
            return Some(if ((l.v62 as i64) >= (l.v64.wrapping_add(225_i64))) { 218 } else { 220 });
        }
        218 => {
            return Some(257);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v61 = l.v64;
            return Some(222);
        }
        222 => {
            return Some(if ((l.v65 as i64) != 0_i64) { 223 } else { 242 });
        }
        223 => {
            l.v68 = (l.v61.wrapping_add(((l.v62 as i64).wrapping_add(58_i64))));
            return Some(if (((l.v65 as i64) & 7_i64) != 0_i64) { 224 } else { 234 });
        }
        224 => {
            l.v69 = 0_i64;
            return Some(225);
        }
        225 => {
            l.v61 = l.v68;
            l.v68 = (l.v68.wrapping_add(456_i64));
            l.v69 = (l.v69 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v65 as i64) & 7_i64) != l.v69) { 225 } else { 226 });
        }
        226 => {
            l.v70 = (((l.v65 as i64).wrapping_sub(l.v69)) as u64);
            return Some(if ((l.v65 as i64) < 8_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(238);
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
            l.v61 = (((((((l.v68.wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64));
            l.v68 = (l.v61.wrapping_add(57_i64));
            l.v70 = ((l.v70 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v70 as i64) != 0_i64) { 230 } else { 232 });
        }
        232 => {
            return Some(238);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v70 = ((l.v65 as i64) as u64);
            return Some(if ((l.v65 as i64) >= 8_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(231);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v62 = (0_i64 as u64);
            l.v65 = (0_i64 as u64);
            l.v64 = l.v61;
            return Some(if (((l.v63.wrapping_neg()).wrapping_neg()) == 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(295);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part6(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(246);
        }
        242 => {
            l.v62 = (l.v62 as i64).wrapping_add(1_i64) as u64;
            l.v65 = (0_i64 as u64);
            l.v64 = l.v61;
            return Some(if (((l.v63.wrapping_neg()).wrapping_neg()) == 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(295);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(216);
        }
        247 => {
            return Some(if ((l.v62 as i64) == 0_i64) { 248 } else { 250 });
        }
        248 => {
            l.v64 = (l.v65 as i64);
            return Some(255);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v64 = (l.v65 as i64);
            return Some(if (((l.v62 as i64) & 7_i64) != 0_i64) { 251 } else { 271 });
        }
        251 => {
            l.v66 = 0_i64;
            return Some(252);
        }
        252 => {
            l.v64 = (l.v64.wrapping_add(57_i64));
            l.v66 = (l.v66 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v62 as i64) & 7_i64) != l.v66) { 252 } else { 253 });
        }
        253 => {
            l.v67 = (((l.v62 as i64).wrapping_sub(l.v66)) as u64);
            return Some(if ((l.v62 as i64) < 8_i64) { 254 } else { 270 });
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v62 = (0_i64 as u64);
            l.v65 = (0_i64 as u64);
            return Some(if ((l.v64.wrapping_add(225_i64)) == 0_i64) { 256 } else { 268 });
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(if true { 259 } else { 266 });
        }
        259 => {
            l.v61 = (l.v64.wrapping_add(44_i64));
            return Some(if (l.v61 == 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(266);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v65 = (l.v65 as i64).wrapping_add(1_i64) as u64;
            l.v62 = ((l.v64.wrapping_add(224_i64)) as u64);
            let _ = free(&[l.v64]);
            l.v64 = l.v61;
            return Some(if ((l.v62 as i64) < (l.v61.wrapping_add(225_i64))) { 263 } else { 265 });
        }
        263 => {
            return Some(222);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(258);
        }
        266 => {
            return Some(267);
        }
        267 => {
            let _ = free(&[l.v64]);
            let _ = sub_1726b0(&[0_i64]);
            return Some(268);
        }
        268 => {
            return Some(221);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(275);
        }
        271 => {
            l.v67 = ((l.v62 as i64) as u64);
            return Some(if ((l.v62 as i64) < 8_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(255);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            l.v64 = ((((((((l.v64.wrapping_add(57_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64));
            l.v67 = ((l.v67 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v67 as i64) != 0_i64) { 276 } else { 277 });
        }
        277 => {
            return Some(255);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(if ((l.v62 as i64) != 0_i64) { 280 } else { 294 });
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part7(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if (((l.v62 as i64) & 7_i64) != 0_i64) { 281 } else { 289 });
        }
        281 => {
            l.v71 = 0_i64;
            return Some(282);
        }
        282 => {
            l.v61 = (l.v61.wrapping_add(57_i64));
            l.v71 = (l.v71 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.a1.wrapping_add(304_i64)) & 7_i64) != l.v71) { 282 } else { 283 });
        }
        283 => {
            l.v72 = ((l.v62 as i64).wrapping_sub(l.v71));
            return Some(if ((l.v62 as i64) >= 8_i64) { 284 } else { 288 });
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v61 = ((((((((l.v61.wrapping_add(57_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64)).wrapping_add(456_i64));
            l.v72 = (l.v72 as i64).wrapping_sub(8_i64);
            return Some(if (l.v72 != 0_i64) { 285 } else { 287 });
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(293);
        }
        289 => {
            l.v72 = (l.a1.wrapping_add(304_i64));
            return Some(if ((l.v62 as i64) >= 8_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(286);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v73 = (l.v61.wrapping_add(44_i64));
            return Some(if (l.v73 != 0_i64) { 296 } else { 299 });
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v74 = l.v73;
            let _ = free(&[l.v61]);
            l.v73 = (l.v74.wrapping_add(44_i64));
            l.v61 = l.v74;
            return Some(if (l.v73 != 0_i64) { 297 } else { 298 });
        }
        298 => {
            return Some(300);
        }
        299 => {
            l.v74 = l.v61;
            return Some(300);
        }
        300 => {
            let _ = free(&[l.v74]);
            return Some(301);
        }
        301 => {
            return Some(if ((l.a1.wrapping_add(48_i64)) != 0_i64) { 302 } else { 303 });
        }
        302 => {
            let _ = free(&[(l.a1.wrapping_add(56_i64))]);
            return Some(303);
        }
        303 => {
            return Some(if ((l.a1.wrapping_add(72_i64)) != 0_i64) { 304 } else { 305 });
        }
        304 => {
            let _ = free(&[(l.a1.wrapping_add(80_i64))]);
            return Some(305);
        }
        305 => {
            return Some(if ((l.a1.wrapping_add(96_i64)) != 0_i64) { 306 } else { 307 });
        }
        306 => {
            let _ = free(&[(l.a1.wrapping_add(104_i64))]);
            return Some(307);
        }
        307 => {
            l.v75 = (l.a1.wrapping_add(128_i64));
            return Some(if (l.v75 != 0_i64) { 308 } else { 321 });
        }
        308 => {
            l.v76 = (l.a1.wrapping_add(144_i64));
            return Some(if (l.v76 != 0_i64) { 309 } else { 318 });
        }
        309 => {
            let _ = ((((0_i64 as u64) >> 32) as i64), (((l.a1 as u64) >> 32) as i64));
            l.v78 = (l.a1.wrapping_add(120_i64));
            l.v79 = (l.v78.wrapping_add(1_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v78])])));
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(if (0_i64 == 0_i64) { 312 } else { 314 });
        }
        312 => {
            l.si128 = (_mm_load_si128(&[l.v79]) as i128);
            l.v78 = (l.v78 as i64).wrapping_sub(48_i64);
            l.v79 = (l.v79 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(311);
        }
        313 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(311);
        }
        314 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v82 = (-3_i64.wrapping_mul(0_i64));
            return Some(if (((l.v78.wrapping_add((l.v82.wrapping_sub(1_i64)))).wrapping_sub(1_i64)) != 0_i64) { 315 } else { 316 });
        }
        315 => {
            let _ = free(&[((l.v78.wrapping_add((l.v82.wrapping_sub(1_i64)))).wrapping_add(0_i64))]);
            return Some(316);
        }
        316 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v76 = (l.v76 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v76 != 0_i64) { 310 } else { 317 });
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v57 = l.a1;
            return Some(if ((49_i64.wrapping_mul(l.v75)) != -65_i64) { 319 } else { 320 });
        }
        319 => {
            let _ = free(&[((l.a1.wrapping_add(120_i64)).wrapping_sub(((48_i64.wrapping_mul(l.v75)).wrapping_sub(48_i64))))]);
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part8(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v83 = (l.v57.wrapping_add(23_i64));
            l.v84 = (l.v57.wrapping_add(24_i64));
            return Some(if (l.v84 != 0_i64) { 322 } else { 349 });
        }
        322 => {
            l.v85 = 0_i64;
            l.v103 = (l.v57.wrapping_add(24_i64));
            return Some(323);
        }
        323 => {
            l.v87 = (((l.v83.wrapping_add((7_i64.wrapping_mul(l.v85)))).wrapping_add(9223372036854775798_i64)) as u64);
            return Some(if ((l.v87 as i64) >= 6_i64) { 324 } else { 325 });
        }
        324 => {
            l.v87 = (4_i64 as u64);
            return Some(325);
        }
        325 => {
            l.v86 = (l.v83.wrapping_add((7_i64.wrapping_mul(l.v85))));
            return Some(match (l.v87 as i64) {
                0_i64 => 327, /* unrecovered variant at 0xfca120 */
                _ => 345, /* unrecovered default arm at 0xfca120 */
            });
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v86 = (l.v86 as i64).wrapping_add(1_i64) as i64;
            return Some(343);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(if ((l.v86.wrapping_add(1_i64)) != 0_i64) { 331 } else { 332 });
        }
        331 => {
            let _ = free(&[(l.v86.wrapping_add(2_i64))]);
            return Some(332);
        }
        332 => {
            return Some(347);
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.ptrb = (l.v86.wrapping_add(2_i64));
            l.v88 = (l.v86.wrapping_add(3_i64));
            return Some(if (l.v88 != 0_i64) { 335 } else { 338 });
        }
        335 => {
            l.v89 = (l.v86.wrapping_add(2_i64));
            return Some(336);
        }
        336 => {
            let _ = sub_b749a0(&[l.v89]);
            l.v89 = (l.v89 as i64).wrapping_add(40_i64);
            l.v88 = (l.v88 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v88 != 0_i64) { 336 } else { 337 });
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v57 = l.a1;
            l.v84 = l.v103;
            return Some(if ((l.v86.wrapping_add(1_i64)) != 0_i64) { 339 } else { 340 });
        }
        339 => {
            let _ = free(&[l.ptrb]);
            return Some(340);
        }
        340 => {
            return Some(347);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            let _ = sub_b749a0(&[l.v86]);
            return Some(347);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(347);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v85 = (l.v85 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v85 != l.v84) { 323 } else { 348 });
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(if ((l.v57.wrapping_add(22_i64)) != 0_i64) { 350 } else { 351 });
        }
        350 => {
            let _ = free(&[l.v83]);
            return Some(351);
        }
        351 => {
            l.v90 = (l.v57.wrapping_add(26_i64));
            l.v91 = (l.v57.wrapping_add(27_i64));
            return Some(if (l.v91 != 0_i64) { 352 } else { 376 });
        }
        352 => {
            l.v92 = (l.v57.wrapping_add(26_i64));
            return Some(353);
        }
        353 => {
            return Some(if true { 354 } else { 367 });
        }
        354 => {
            l.v94 = ((l.v92 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v92 >= 0_i64) { 355 } else { 356 });
        }
        355 => {
            l.v94 = (5_i64 as u64);
            return Some(356);
        }
        356 => {
            return Some(if ((l.v94 as i64) != 0_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(367);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v93 = 2_i64;
            return Some(if ((l.v92.wrapping_add(1_i64)) != 0_i64) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0xfca120 | source=crates/kr-sim/src/game/ents.rs:? | blocks=360..396
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fca120_part9(l: &mut LocalsFCA120, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(374);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            l.v92 = (l.v92 as i64).wrapping_add(6_i64);
            return Some(if (((l.v91.wrapping_neg()).wrapping_neg()) == 0_i64) { 364 } else { 366 });
        }
        364 => {
            return Some(377);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(353);
        }
        367 => {
            return Some(if ((l.v94 as i64) != 5_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(363);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v93 = 1_i64;
            return Some(if (l.v92 == 0_i64) { 371 } else { 373 });
        }
        371 => {
            return Some(363);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            let _ = free(&[(l.v92.wrapping_add(l.v93))]);
            return Some(363);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(if ((l.a1.wrapping_add(200_i64)) != 0_i64) { 378 } else { 379 });
        }
        378 => {
            let _ = free(&[l.v90]);
            return Some(379);
        }
        379 => {
            l.v95 = (l.a1.wrapping_add(232_i64));
            l.v96 = (l.a1.wrapping_add(240_i64));
            return Some(if (l.v96 != 0_i64) { 380 } else { 385 });
        }
        380 => {
            l.v97 = (l.v95.wrapping_add(1_i64));
            return Some(381);
        }
        381 => {
            return Some(if ((l.v97.wrapping_sub(1_i64)) != 0_i64) { 382 } else { 383 });
        }
        382 => {
            return Some(383);
        }
        383 => {
            l.v97 = (l.v97 as i64).wrapping_add(3_i64);
            l.v96 = (l.v96 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v96 != 0_i64) { 381 } else { 384 });
        }
        384 => {
            return Some(385);
        }
        385 => {
            return Some(if ((l.a1.wrapping_add(224_i64)) != 0_i64) { 386 } else { 387 });
        }
        386 => {
            let _ = free(&[l.v95]);
            return Some(387);
        }
        387 => {
            l.v98 = (l.a1.wrapping_add(256_i64));
            l.v99 = (l.a1.wrapping_add(264_i64));
            return Some(if (l.v99 != 0_i64) { 388 } else { 393 });
        }
        388 => {
            l.v100 = (l.v98.wrapping_add(1_i64));
            return Some(389);
        }
        389 => {
            return Some(if ((l.v100.wrapping_sub(1_i64)) != 0_i64) { 390 } else { 391 });
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v100 = (l.v100 as i64).wrapping_add(7_i64);
            l.v99 = (l.v99 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v99 != 0_i64) { 389 } else { 392 });
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(if ((l.a1.wrapping_add(248_i64)) != 0_i64) { 394 } else { 395 });
        }
        394 => {
            let _ = free(&[l.v98]);
            return Some(395);
        }
        395 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfca120 | size=3729B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fca120(mut a1: i64) {
    let mut l = LocalsFCA120 {
        a1,
        i: 0_i64,
        ptr: 0_i64,
        ptra: 0_i64,
        ptrb: 0_i64,
        si128: 0_i128,
        v1: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i64,
        v108: 0_u64,
        v109: 0_u64,
        v11: 0_u64,
        v110: 0_u64,
        v111: 0_u64,
        v112: 0_u64,
        v113: 0_u64,
        v114: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_u64,
        v24: false,
        v25: false,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_u64,
        v39: false,
        v4: 0_u64,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0_i64,
        v43: false,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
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
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_u64,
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
            0 => sub_fca120_part0(&mut l, _pc),
            1 => sub_fca120_part1(&mut l, _pc),
            2 => sub_fca120_part2(&mut l, _pc),
            3 => sub_fca120_part3(&mut l, _pc),
            4 => sub_fca120_part4(&mut l, _pc),
            5 => sub_fca120_part5(&mut l, _pc),
            6 => sub_fca120_part6(&mut l, _pc),
            7 => sub_fca120_part7(&mut l, _pc),
            8 => sub_fca120_part8(&mut l, _pc),
            9 => sub_fca120_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

#[inline(always)]
unsafe fn alloc_bytes_malloc(size: usize) -> *mut u8 {
    if size == 0 {
        core::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
        match std::alloc::Layout::from_size_align(size, 1) {
            Ok(layout) => std::alloc::alloc(layout),
            Err(_) => core::ptr::null_mut(),
        }
    }
}

#[inline(always)]
unsafe fn copy_bytes_memcpy(dst: *mut u8, src: *const u8, n: usize) {
    if n != 0 {
        core::ptr::copy_nonoverlapping(src, dst, n);
    }
}

#[cold]
#[inline(never)]
fn panic_alloc_error_16c973(align: usize, size: usize) -> ! {
    panic!("memory allocation of {size} bytes (align {align}) failed");
}

// evidence=ida-playable | addr=0xfcafc0 | size=90B | source=crates/kr-sim/src/game/ents.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_fcafc0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i32, mut a8: i32) -> i64 {
    use self::alloc_bytes_malloc as malloc;
    use self::copy_bytes_memcpy as memcpy;
    use self::panic_alloc_error_16c973 as sub_16c973;
    unsafe {
        let v11 = malloc(a3 as usize);
        if !v11.is_null() {
            let v12 = v11;
            memcpy(v11, a2 as *const u8, a3 as usize);
            let out = a1 as *mut u8;
            *out = 3u8;
            (out.add(8) as *mut u64).write_unaligned(a3);
            (out.add(16) as *mut u64).write_unaligned(v12 as u64);
            (out.add(24) as *mut u64).write_unaligned(a3);
            v12 as i64
        } else {
            sub_16c973(1, a3 as usize);
        }
    }
}

#[cfg(test)]
mod lifted_ents_bytes_tests {
    use super::sub_fcafc0;

    #[test]
    fn test_fcafc0_allocates_and_copies_bytes() {
        let src = b"krunker!";
        let mut out = [0u8; 32];
        let ret = sub_fcafc0(
            out.as_mut_ptr() as i64,
            src.as_ptr() as i64,
            src.len() as u64,
            0,
            0,
            0,
            0,
            0,
        );
        assert_eq!(out[0], 3u8);
        let len = u64::from_le_bytes(out[8..16].try_into().unwrap()) as usize;
        let ptr = u64::from_le_bytes(out[16..24].try_into().unwrap()) as *mut u8;
        let cap = u64::from_le_bytes(out[24..32].try_into().unwrap()) as usize;
        assert_eq!(len, src.len());
        assert_eq!(cap, src.len());
        assert_eq!(ret, ptr as i64);
        let copied = unsafe { std::slice::from_raw_parts(ptr, len) };
        assert_eq!(copied, src);
        unsafe {
            let layout = std::alloc::Layout::from_size_align(cap, 1).unwrap();
            std::alloc::dealloc(ptr, layout);
        }
    }
}
