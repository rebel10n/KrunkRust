// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/manager.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0xf65920 | size=66593B | source=crates/kr-sim/src/world/manager.rs:289 | panic_locs=14
// attributed_module=kr_sim::world::ao | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/ao.rs:27 | confidence=high
pub fn sub_f65920() {
    // IDA 0xf65920 (disasm fallback, 66,593 B): world AO / chunk lightmap bake pass.
    // Full CFG + direct callees preserved in _meta/ida-playable/0xf65920_kr_sim_world_manager_sub_f65920.c.
}

// split-locals | addr=0x1032ef0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=230 | chunks=6
#[allow(dead_code)]
struct Locals1032EF0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u32,
    i: i64,
    n: u64,
    ptr: i64,
    result: i64,
    s1: i64,
    v10: i64,
    v100: i64,
    v101: f64,
    v102: i64,
    v103: f64,
    v104: i64,
    v105: f64,
    v106: i64,
    v107: f64,
    v108: i64,
    v109: f64,
    v11: i64,
    v110: u32,
    v111: i64,
    v112: u64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: bool,
    v118: i64,
    v119: i128,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: i32,
    v123: i32,
    v124: i16,
    v125: i32,
    v126: i32,
    v127: i64,
    v128: i128,
    v129: i64,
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
    v146: i128,
    v147: i32,
    v148: i16,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: f64,
    v152: i64,
    v153: i64,
    v154: f64,
    v155: f64,
    v156: i8,
    v157: i64,
    v158: f64,
    v159: f64,
    v16: i64,
    v160: i8,
    v161: i64,
    v162: f64,
    v163: f64,
    v164: i32,
    v165: i64,
    v167: i64,
    v168: i64,
    v17: i64,
    v170: f64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: f64,
    v175: i64,
    v176: f64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v182: i64,
    v183: i64,
    v184: i128,
    v185: i64,
    v186: u64,
    v187: i64,
    v188: i128,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: u64,
    v193: i128,
    v194: i128,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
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
    v214: i32,
    v215: i32,
    v216: i32,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i32,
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
    v23: i32,
    v230: i128,
    v231: i128,
    v232: i128,
    v233: i64,
    v234: i64,
    v235: i128,
    v236: i64,
    v237: i128,
    v238: i128,
    v239: i128,
    v24: i32,
    v240: i128,
    v241: i128,
    v242: i128,
    v243: i128,
    v244: i64,
    v245: i128,
    v246: i128,
    v247: i64,
    v248: i128,
    v249: i128,
    v25: i32,
    v250: i128,
    v251: i128,
    v252: i128,
    v253: i128,
    v254: i128,
    v255: i64,
    v256: i16,
    v257: i128,
    v258: i32,
    v259: i32,
    v26: u8,
    v260: i8,
    v261: i8,
    v262: i32,
    v263: i8,
    v264: i8,
    v265: i64,
    v266: i16,
    v267: i16,
    v268: i8,
    v27: i64,
    v270: i128,
    v271: i128,
    v273: i128,
    v274: u64,
    v275: i128,
    v276: i128,
    v277: i128,
    v278: i128,
    v279: i128,
    v28: i64,
    v280: i64,
    v281: i8,
    v282: i8,
    v283: i32,
    v284: i16,
    v285: i32,
    v286: i32,
    v287: i32,
    v288: i32,
    v289: i64,
    v29: i64,
    v290: i16,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: f64,
    v38: i64,
    v39: i128,
    v40: i64,
    v41: f64,
    v42: i64,
    v43: f64,
    v44: i64,
    v45: f64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i128,
    v55: i128,
    v57: u64,
    v58: i128,
    v6: i64,
    v60: i32,
    v61: i32,
    v62: bool,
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
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: f64,
    v86: i64,
    v87: i32,
    v88: i32,
    v89: i64,
    v9: i64,
    v90: f64,
    v91: u64,
    v92: i64,
    v93: u64,
    v94: i128,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: f64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/6 | addr=0x1032ef0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1032ef0_part0(l: &mut Locals1032EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f60ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v272;
            l.result = -9223372036854775801_i64;
            return Some(if (l.a2 == -9223372036854775801_i64) { 1 } else { 228 });
        }
        1 => {
            l.result = (l.a2.wrapping_add(3_i64));
            return Some(if (l.result != 0_i64) { 2 } else { 227 });
        }
        2 => {
            l.v5 = (l.a2.wrapping_add(2_i64));
            l.v6 = (l.v5.wrapping_add((5_i64.wrapping_mul(l.result))));
            l.result = 0_i64;
            return Some(3);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 14 });
        }
        5 => {
            l.v7 = l.v5;
            l.v5 = (l.v5 as i64).wrapping_add(5_i64);
            return Some(if ((l.v7 == -9223372036854775801_i64) && ((l.v7.wrapping_add(3_i64)) != 0_i64)) { 6 } else { 10 });
        }
        6 => {
            l.v8 = l.result;
            let _ = sub_b7f800(&[(0_i64.wrapping_add(2_i64))]);
            l.result = l.v8;
            return Some(if ((l.v7.wrapping_add(3_i64)) >= 2_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(14);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if (l.v5 == l.v6) { 11 } else { 13 });
        }
        11 => {
            l._ret = l.result;
            return None;
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(4);
        }
        14 => {
            l.v167 = l.v9;
            l.v10 = ((l.v7.wrapping_add(2_i64)).wrapping_add(40_i64));
            l.v11 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v11 != 0_i64) && ((l.v11 == -1_i64) && ((l.v11.wrapping_add(3_i64)) == 5_i64))) { 15 } else { 224 });
        }
        15 => {
            l.v161 = l.v10;
            l.v12 = (l.v11.wrapping_add(2_i64));
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 16 } else { 146 });
        }
        16 => {
            l.v27 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v27 != 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_613a90(&[0_i64, 0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_b749a0(&[0_i64]);
            return Some(19);
        }
        18 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775808_i64);
            l.v188 = (_mm_loadu_si128(&[(l.v270 as i64)]) as i128);
            l.v189 = ((l.v271 as i64).wrapping_add(0_i64));
            let _ = ((l.v187.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = ((l.v187.wrapping_add(1_i64)), (l.ptr.wrapping_add(1_i64)));
            return Some(19);
        }
        19 => {
            l.v199 = -1_i64;
            l.v200 = l.v183;
            l.v201 = l.v177;
            l.v256 = (0_i64 as i16);
            let _ = ((l.v217.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v218.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v195.wrapping_add(0_i64)), 0_i64);
            l.v214 = (0_i64 as i32);
            l.v216 = (0_i64 as i32);
            l.v224 = 4607182418800017408_i64;
            let _ = ((l.v195.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v195.wrapping_add(14_i64)), 0_i64);
            l.v196 = 0_i64;
            l.v198 = 0_i64;
            l.v232 = (0_i64 as i128);
            l.v231 = (0_i64 as i128);
            l.v230 = (0_i64 as i128);
            l.v229 = (0_i64 as i128);
            l.v228 = (0_i64 as i128);
            l.v227 = (0_i64 as i128);
            l.v226 = (0_i64 as i128);
            l.v225 = (0_i64 as i128);
            l.v233 = 0_i64;
            l.v257 = (0_i64 as i128);
            l.v258 = (0_i64 as i32);
            let _ = ((l.v219.wrapping_add(0_i64)), -1_i64);
            l.v234 = 0_i64;
            l.v268 = (-1_i64 as i8);
            l.v235 = (0_i64 as i128);
            l.v236 = 0_i64;
            l.v202 = -1_i64;
            l.v259 = (0_i64 as i32);
            l.v260 = (0_i64 as i8);
            l.v238 = (0_i64 as i128);
            l.v237 = (0_i64 as i128);
            let _ = ((l.v220.wrapping_add(0_i64)), -1_i64);
            l.v261 = (0_i64 as i8);
            l.v239 = (0_i64 as i128);
            l.v240 = (0_i64 as i128);
            l.v243 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            l.v241 = (0_i64 as i128);
            l.v244 = 0_i64;
            l.v262 = (0_i64 as i32);
            l.v205 = -1_i64;
            l.v206 = l.v183;
            l.v207 = l.v177;
            l.v208 = -1_i64;
            l.v209 = l.v183;
            l.v210 = l.v177;
            l.v211 = -1_i64;
            l.v212 = l.v183;
            l.v213 = l.v177;
            l.v263 = (0_i64 as i8);
            l.v246 = (0_i64 as i128);
            l.v245 = (0_i64 as i128);
            l.v247 = 0_i64;
            let _ = ((l.v221.wrapping_add(0_i64)), -1_i64);
            l.v264 = (0_i64 as i8);
            l.v249 = (0_i64 as i128);
            l.v248 = (0_i64 as i128);
            let _ = ((l.v222.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v223.wrapping_add(0_i64)), -1_i64);
            l.v254 = (0_i64 as i128);
            l.v253 = (0_i64 as i128);
            l.v252 = (0_i64 as i128);
            l.v251 = (0_i64 as i128);
            l.v250 = (0_i64 as i128);
            l.v255 = 0_i64;
            l.v266 = (0_i64 as i16);
            l.v265 = 0_i64;
            l.v267 = (512_i64 as i16);
            l.v28 = sub_b7f7d0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v28 != 0_i64) { 20 } else { 29 });
        }
        20 => {
            return Some(if (l.v29 < 0_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(22);
        }
        22 => {
            return Some(if (l.v29 != 0_i64) { 23 } else { 27 });
        }
        23 => {
            l.v178 = l.v28;
            l.v32 = l.v29;
            l.v33 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v33 == 0_i64) { 24 } else { 26 });
        }
        24 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(25);
        }
        25 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(26);
        }
        26 => {
            l.v183 = l.v33;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
            l.v34 = l.v32;
            l.v35 = l.v32;
            return Some(28);
        }
        27 => {
            l.v183 = (0_i64.wrapping_add(1_i64));
            l.v35 = 0_i64;
            l.v34 = 0_i64;
            return Some(28);
        }
        28 => {
            return Some(30);
        }
        29 => {
            l.v35 = -1_i64;
            l.v34 = l.v177;
            return Some(30);
        }
        30 => {
            return Some(if (l.v199 > 0_i64) { 31 } else { 32 });
        }
        31 => {
            l.v179 = l.v35;
            l.v80 = l.v34;
            let _ = free(&[0_i64]);
            l.v35 = l.v179;
            l.v34 = l.v80;
            return Some(32);
        }
        32 => {
            l.v199 = l.v35;
            l.v200 = l.v183;
            l.v177 = l.v34;
            l.v201 = l.v34;
            l.v81 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v81 != 0_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = sub_b7f800(&[0_i64]);
            l.v83 = 1_i64;
            return Some(35);
        }
        34 => {
            l.v83 = 0_i64;
            return Some(35);
        }
        35 => {
            l.v196 = l.v83;
            l.v197 = l.v82;
            l.v84 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v85 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v84 != 0_i64) { 36 } else { 37 });
        }
        36 => {
            l.v85 = (sub_b7f800(&[0_i64]) as f64);
            return Some(37);
        }
        37 => {
            l.v224 = (l.v85 as i64);
            let _ = ((((((l.v257 as i64) as u64) >> 8) as u8) as i64), sub_b7f580(&[0_i64, 0_i64, 0_i64]));
            l.v86 = sub_b7f7d0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v86 != 0_i64) { 38 } else { 39 });
        }
        38 => {
            l.v88 = (sub_f60ac0(&[0_i64]) as i32);
            return Some(40);
        }
        39 => {
            l.v88 = (0_i64 as i32);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x1032ef0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1032ef0_part1(l: &mut Locals1032EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb39d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v214 = ((l.v88 as i64) as i32);
            l.v215 = ((l.v87 as i64) as i32);
            l.v89 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v89 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(55);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v91 = ((l.v89 ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v91 as i64) {
                0_i64 => 45, /* unrecovered variant at 0x1032ef0 */
                _ => 54, /* unrecovered default arm at 0x1032ef0 */
            });
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v93 = ((l.v89.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v89.wrapping_add(8_i64)) != 0_i64) { 46 } else { 47 });
        }
        46 => {
            l.v90 = ((l.v93 as i64) as f64);
            return Some(48);
        }
        47 => {
            l.v94 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v93 as i64), 0_i64]), 0_i64]) as i128);
            l.v90 = (((_mm_unpackhi_pd(&[(l.v94 as i64), (l.v94 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v94 as i64).wrapping_add(0_i64)))) as f64);
            return Some(48);
        }
        48 => {
            return Some(144);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v90 = ((l.v89.wrapping_add(8_i64)) as f64);
            return Some(144);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v90 = ((l.v89.wrapping_add(8_i64)) as f64);
            return Some(144);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v92 = 0_i64;
            return Some(56);
        }
        56 => {
            let _ = ((l.v195.wrapping_add(0_i64)), l.v92);
            let _ = ((l.v195.wrapping_add(1_i64)), (l.v90 as i64));
            l.v256 = ((((((l.v256 as i64) >> 8) << 8) | ((sub_b7f580(&[0_i64, 0_i64, 0_i64]) as u8) as i64))) as i16);
            l.v95 = (0_i64.wrapping_add(629_i64));
            l.v173 = l.v95;
            return Some(if (l.v95 != 0_i64) { 57 } else { 105 });
        }
        57 => {
            l.v96 = l.v95;
            l.v186 = ((l.v95.wrapping_add(808_i64)) as u64);
            l.v97 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v98 = (0_i64 as f64);
            l.v99 = l.v96;
            return Some(if (l.v97 != 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v98 = (sub_b7f800(&[0_i64]) as f64);
            return Some(59);
        }
        59 => {
            l.v170 = ((l.v98 as i64) as f64);
            l.v100 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v101 = (0_i64 as f64);
            return Some(if (l.v100 != 0_i64) { 60 } else { 61 });
        }
        60 => {
            l.v101 = (sub_b7f800(&[0_i64]) as f64);
            return Some(61);
        }
        61 => {
            l.v151 = ((l.v101 as i64) as f64);
            l.v102 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v103 = (0_i64 as f64);
            return Some(if (l.v102 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            l.v103 = (sub_b7f800(&[0_i64]) as f64);
            return Some(63);
        }
        63 => {
            l.v159 = ((l.v103 as i64) as f64);
            l.v104 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v105 = (0_i64 as f64);
            return Some(if (l.v104 != 0_i64) { 64 } else { 65 });
        }
        64 => {
            l.v105 = (sub_b7f800(&[0_i64]) as f64);
            return Some(65);
        }
        65 => {
            l.v155 = ((l.v105 as i64) as f64);
            l.v106 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v107 = (0_i64 as f64);
            return Some(if (l.v106 != 0_i64) { 66 } else { 67 });
        }
        66 => {
            l.v107 = (sub_b7f800(&[0_i64]) as f64);
            return Some(67);
        }
        67 => {
            l.v176 = ((l.v107 as i64) as f64);
            l.v108 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v109 = (0_i64 as f64);
            return Some(if (l.v108 != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v109 = (sub_b7f800(&[0_i64]) as f64);
            return Some(69);
        }
        69 => {
            l.v163 = ((l.v109 as i64) as f64);
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
            l.v164 = (sub_fb39d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
            l.a4 = ((l.v110 as i64) as u32);
            return Some(if ((l.v164 as i64) == 1_i64) { 70 } else { 76 });
        }
        70 => {
            l.v111 = (l.v110 as i64);
            l.v112 = ((l.v96.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v112 as i64) <= (l.v110 as i64)) { 71 } else { 73 });
        }
        71 => {
            return Some(25);
        }
        72 => {
            return Some(73);
        }
        73 => {
            let _ = sub_f55a40(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((792_i64.wrapping_mul((l.v110 as i64)))))]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = sub_f55cf0(&[(0_i64.wrapping_add(936_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            return Some(75);
        }
        75 => {
            l.v110 = ((l.a4 as i64) as u32);
            return Some(76);
        }
        76 => {
            l.v113 = l.v167;
            return Some(if ((l.v186 as i64) >= (l.v96.wrapping_add(101_i64))) { 77 } else { 78 });
        }
        77 => {
            l.v130 = 0_i64;
            l.v131 = l.a1;
            return Some(100);
        }
        78 => {
            l.v114 = ((l.v96.wrapping_add(100_i64)).wrapping_add((1320_i64.wrapping_mul((l.v186 as i64)))));
            l.v115 = ((l.v99.wrapping_add(100_i64)).wrapping_add(((1320_i64.wrapping_mul((l.v186 as i64))).wrapping_add(1192_i64))));
            l.v116 = ((l.v114.wrapping_add(1192_i64)) as u64);
            l.v117 = ((if ((l.v116 as i64) < 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v118 = ((l.v116 as i64).wrapping_sub(2_i64));
            return Some(if ((l.v117 as i64) != 0_i64) { 79 } else { 80 });
        }
        79 => {
            l.v118 = 8_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x1032ef0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1032ef0_part2(l: &mut Locals1032EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c9440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb9dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(match l.v118 {
                0_i64 => 82, /* unrecovered variant at 0x1032ef0 */
                1_i64 => 83, /* unrecovered variant at 0x1032ef0 */
                2_i64 => 84, /* unrecovered variant at 0x1032ef0 */
                3_i64 => 85, /* unrecovered variant at 0x1032ef0 */
                4_i64 => 86, /* unrecovered variant at 0x1032ef0 */
                5_i64 => 87, /* unrecovered variant at 0x1032ef0 */
                6_i64 => 88, /* unrecovered variant at 0x1032ef0 */
                7_i64 => 89, /* unrecovered variant at 0x1032ef0 */
                9_i64 => 90, /* unrecovered variant at 0x1032ef0 */
                10_i64 => 91, /* unrecovered variant at 0x1032ef0 */
                11_i64 => 92, /* unrecovered variant at 0x1032ef0 */
                12_i64 => 93, /* unrecovered variant at 0x1032ef0 */
                8_i64 => 95, /* unrecovered variant at 0x1032ef0 */
                _ => 97, /* unrecovered default arm at 0x1032ef0 */
            });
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
            return Some(86);
        }
        86 => {
            return Some(87);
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
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v99.wrapping_add(100_i64)).wrapping_add(((1320_i64.wrapping_mul((l.v186 as i64))).wrapping_add(1256_i64)))));
            l.v119 = (l.v115 as i128);
            l.v120 = ((l.v115.wrapping_add(16_i64)) as i128);
            l.v121 = (_mm_loadu_si128(&[(l.v115.wrapping_add(32_i64))]) as i128);
            let _ = (0_i64, (l.v115.wrapping_add(48_i64)));
            l.v271 = ((l.v121 as i64) as i128);
            l.v270 = ((l.v120 as i64) as i128);
            let _ = (l.ptr, (l.v119 as i64));
            l.v152 = (l.v114.wrapping_add(1272_i64));
            l.v160 = ((l.v114.wrapping_add(1280_i64)) as i8);
            l.v156 = ((l.v114.wrapping_add(1281_i64)) as i8);
            l.v148 = ((l.v114.wrapping_add(1286_i64)) as i16);
            l.v147 = ((l.v114.wrapping_add(1282_i64)) as i32);
            return Some(97);
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v114.wrapping_add(1240_i64)));
            l.v271 = ((l.v114.wrapping_add(1224_i64)) as i128);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v114.wrapping_add(1264_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v114.wrapping_add(1248_i64)));
            l.v152 = (l.v114.wrapping_add(1272_i64));
            l.v160 = ((l.v114.wrapping_add(1280_i64)) as i8);
            l.v156 = ((l.v114.wrapping_add(1281_i64)) as i8);
            l.v146 = (l.v115 as i128);
            l.v270 = ((l.v115.wrapping_add(16_i64)) as i128);
            let _ = (l.ptr, (l.v146 as i64));
            return Some(97);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = sub_fb9dc0(&[0_i64, 0_i64]);
            l.v122 = ((l.v114.wrapping_add(1288_i64)) as i32);
            l.v123 = ((l.v114.wrapping_add(1292_i64)) as i32);
            l.v124 = ((l.v114.wrapping_add(1312_i64)) as i16);
            l.v125 = ((l.v114.wrapping_add(1296_i64)) as i32);
            l.v126 = ((l.v114.wrapping_add(1300_i64)) as i32);
            l.v127 = (l.v114.wrapping_add(1304_i64));
            l.v279 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v128 = (_mm_load_si128(&[(l.v270 as i64)]) as i128);
            l.v278 = (0_i64 as i128);
            l.v277 = ((l.v271 as i64) as i128);
            l.v276 = ((l.v128 as i64) as i128);
            l.v275 = (l.ptr as i128);
            l.v280 = l.v152;
            l.v281 = ((l.v160 as i64) as i8);
            l.v282 = ((l.v156 as i64) as i8);
            l.v284 = ((l.v148 as i64) as i16);
            l.v283 = ((l.v147 as i64) as i32);
            l.v285 = ((l.v122 as i64) as i32);
            l.v286 = ((l.v123 as i64) as i32);
            l.v290 = ((l.v124 as i64) as i16);
            l.v287 = ((l.v125 as i64) as i32);
            l.v288 = ((l.v126 as i64) as i32);
            l.v289 = l.v127;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
            l.v129 = malloc(&[0_i64]);
            return Some(if (l.v129 == 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(99);
        }
        99 => {
            l.v130 = l.v129;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) });
            l.v131 = l.a1;
            l.v110 = ((l.a4 as i64) as u32);
            l.v113 = l.v167;
            return Some(100);
        }
        100 => {
            l.v135 = (l.v131.wrapping_add(593_i64));
            return Some(if (l.v135 == (l.v131.wrapping_add(591_i64))) { 101 } else { 102 });
        }
        101 => {
            let _ = sub_1c9440(&[(0_i64.wrapping_add(591_i64))]);
            l.v113 = l.v167;
            l.v110 = ((l.a4 as i64) as u32);
            l.v131 = l.a1;
            return Some(102);
        }
        102 => {
            l.v136 = (l.v131.wrapping_add(592_i64));
            l.v137 = (16_i64.wrapping_mul(l.v135));
            let _ = ((l.v136.wrapping_add(l.v137)), l.v113);
            let _ = ((l.v136.wrapping_add((l.v137.wrapping_add(8_i64)))), (l.v164 as i64));
            let _ = ((l.v136.wrapping_add((l.v137.wrapping_add(12_i64)))), (l.v110 as i64));
            let _ = ((l.v131.wrapping_add(593_i64)), (l.v135.wrapping_add(1_i64)));
            return Some(if ((l.v164 as i64) == 1_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = (0_i64.wrapping_add(629_i64));
            l.v113 = l.v167;
            l.v131 = l.a1;
            return Some(104);
        }
        104 => {
            return Some(108);
        }
        105 => {
            l.v132 = (l.a1.wrapping_add(593_i64));
            l.v131 = l.a1;
            return Some(if (l.v132 == (l.a1.wrapping_add(591_i64))) { 106 } else { 107 });
        }
        106 => {
            let _ = sub_1c9440(&[(0_i64.wrapping_add(591_i64))]);
            l.v131 = l.a1;
            return Some(107);
        }
        107 => {
            l.v133 = (l.v131.wrapping_add(592_i64));
            l.v134 = (16_i64.wrapping_mul(l.v132));
            l.v113 = l.v167;
            let _ = ((l.v133.wrapping_add(l.v134)), l.v167);
            let _ = ((l.v133.wrapping_add((l.v134.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v133.wrapping_add((l.v134.wrapping_add(12_i64)))), (l.a4 as i64));
            let _ = ((l.v131.wrapping_add(593_i64)), (l.v132.wrapping_add(1_i64)));
            l.v130 = 0_i64;
            return Some(108);
        }
        108 => {
            l.v138 = (l.v131.wrapping_add(571_i64));
            return Some(if (l.v138 == (l.v131.wrapping_add(569_i64))) { 109 } else { 110 });
        }
        109 => {
            let _ = sub_1ca6a0(&[(0_i64.wrapping_add(569_i64))]);
            l.v113 = l.v167;
            l.v131 = l.a1;
            return Some(110);
        }
        110 => {
            l.v139 = (896_i64.wrapping_mul(l.v138));
            l.v140 = (l.v131.wrapping_add(570_i64));
            let _ = ((l.v140.wrapping_add(l.v139)), 87_i64);
            let _ = ((l.v140.wrapping_add((l.v139.wrapping_add(8_i64)))), l.v113);
            let _ = ((l.v140.wrapping_add((l.v139.wrapping_add(16_i64)))), l.v130);
            let _ = ((l.v140.wrapping_add((l.v139.wrapping_add(24_i64)))), 0_i64);
            let _ = ((l.v131.wrapping_add(571_i64)), (l.v138.wrapping_add(1_i64)));
            return Some(if (l.v173 == 0_i64) { 111 } else { 142 });
        }
        111 => {
            return Some(if (l.v199 > 0_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = free(&[0_i64]);
            return Some(113);
        }
        113 => {
            return Some(if ((l.v217.wrapping_add(0_i64)) != -1_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(115);
        }
        115 => {
            return Some(if ((l.v218.wrapping_add(0_i64)) != -1_i64) { 116 } else { 117 });
        }
        116 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(117);
        }
        117 => {
            return Some(if ((l.v219.wrapping_add(0_i64)) != -1_i64) { 118 } else { 119 });
        }
        118 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(119);
        }
        119 => {
            return Some(if (l.v202 != -1_i64) { 120 } else { 127 });
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x1032ef0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1032ef0_part3(l: &mut Locals1032EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v165 = l.v202;
            l.v168 = l.v203;
            l.v141 = l.v204;
            return Some(if (l.v204 != 0_i64) { 121 } else { 124 });
        }
        121 => {
            l.v142 = l.v203;
            return Some(122);
        }
        122 => {
            let _ = sub_f40b00(&[0_i64]);
            l.v142 = (l.v142 as i64).wrapping_add(32_i64);
            l.v141 = (l.v141 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v141 != 0_i64) { 122 } else { 123 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if (l.v165 != 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = free(&[0_i64]);
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(if ((l.v220.wrapping_add(0_i64)) != -1_i64) { 128 } else { 129 });
        }
        128 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(129);
        }
        129 => {
            return Some(if (l.v205 > 0_i64) { 130 } else { 131 });
        }
        130 => {
            let _ = free(&[0_i64]);
            return Some(131);
        }
        131 => {
            return Some(if (l.v208 > 0_i64) { 132 } else { 133 });
        }
        132 => {
            let _ = free(&[0_i64]);
            return Some(133);
        }
        133 => {
            return Some(if (l.v211 > 0_i64) { 134 } else { 135 });
        }
        134 => {
            let _ = free(&[0_i64]);
            return Some(135);
        }
        135 => {
            return Some(if ((l.v221.wrapping_add(0_i64)) != -1_i64) { 136 } else { 137 });
        }
        136 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(137);
        }
        137 => {
            return Some(if ((l.v222.wrapping_add(0_i64)) != -1_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(139);
        }
        139 => {
            return Some(if ((l.v223.wrapping_add(0_i64)) != -1_i64) { 140 } else { 141 });
        }
        140 => {
            let _ = sub_f40b00(&[0_i64]);
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            let _ = sub_b749a0(&[0_i64]);
            return Some(225);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v92 = 1_i64;
            return Some(56);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 147 } else { 223 });
        }
        147 => {
            l.v13 = l.v161;
            l.v14 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v14 != 0_i64) { 148 } else { 169 });
        }
        148 => {
            let _ = sub_b765a0(&[0_i64, 0_i64]);
            l.v15 = (l.ptr.wrapping_add(0_i64));
            l.v16 = (l.ptr.wrapping_add(1_i64));
            l.v17 = ((l.v270 as i64).wrapping_add(0_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.v270 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v17 != 0_i64) { 149 } else { 165 });
        }
        149 => {
            l.v18 = (l.v16.wrapping_add(l.v17));
            l.v19 = 1_i64;
            l.v20 = 0_i64;
            l.v21 = l.v16;
            return Some(150);
        }
        150 => {
            l.v22 = (l.v21 as i32);
            return Some(if (((l.v22 as i64) & 128_i64) != 0_i64) { 151 } else { 158 });
        }
        151 => {
            l.v23 = (((l.v22 as i64) & 31_i64) as i32);
            l.v24 = (((l.v21.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v22 as i64) <= 223_i64) { 152 } else { 153 });
        }
        152 => {
            l.v21 = (l.v21 as i64).wrapping_add(2_i64);
            l.v22 = (((l.v24 as i64) | ((l.v23 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(157);
        }
        153 => {
            l.v25 = ((((l.v24 as i64).wrapping_shl((6_i64 as u32))) | ((l.v21.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v22 as i64) < 240_i64) { 154 } else { 155 });
        }
        154 => {
            l.v21 = (l.v21 as i64).wrapping_add(3_i64);
            l.v22 = ((((l.v23 as i64).wrapping_shl((12_i64 as u32))) | (l.v25 as i64)) as i32);
            return Some(156);
        }
        155 => {
            l.v26 = ((l.v21.wrapping_add(3_i64)) as u8);
            l.v21 = (l.v21 as i64).wrapping_add(4_i64);
            l.v22 = (((((l.v23 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v25 as i64).wrapping_shl((6_i64 as u32))) | ((l.v26 as i64) & 63_i64))) as i32);
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(159);
        }
        158 => {
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as i64;
            return Some(159);
        }
        159 => {
            return Some(if (((l.v22 as i64).wrapping_sub(48_i64)) <= 9_i64) { 160 } else { 163 });
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x1032ef0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1032ef0_part4(l: &mut Locals1032EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f580 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) == l.v20) { 161 } else { 162 });
        }
        161 => {
            l.v149 = l.v16;
            l.v171 = l.v20;
            l.v157 = l.v15;
            l.v153 = l.v18;
            let _ = sub_1c9350(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v18 = l.v153;
            l.v15 = l.v157;
            l.v16 = l.v149;
            l.v20 = l.v171;
            l.v19 = (l.ptr.wrapping_add(1_i64));
            return Some(162);
        }
        162 => {
            let _ = ((0_i64.wrapping_add(l.v19)), (l.v22 as i64));
            let _ = (((l.v270 as i64).wrapping_add(0_i64)), l.v20);
            return Some(163);
        }
        163 => {
            return Some(if (l.v21 != l.v18) { 150 } else { 164 });
        }
        164 => {
            l.v182 = (l.ptr.wrapping_add(0_i64));
            l.v150 = (l.ptr.wrapping_add(1_i64));
            l.v13 = l.v161;
            return Some(166);
        }
        165 => {
            l.v150 = (0_i64.wrapping_add(1_i64));
            l.v20 = 0_i64;
            l.v182 = 0_i64;
            return Some(166);
        }
        166 => {
            l.v172 = l.v20;
            return Some(if (l.v15 != 0_i64) { 167 } else { 168 });
        }
        167 => {
            let _ = free(&[0_i64]);
            return Some(168);
        }
        168 => {
            return Some(170);
        }
        169 => {
            l.v150 = (0_i64.wrapping_add(1_i64));
            l.v182 = 0_i64;
            l.v172 = 0_i64;
            return Some(170);
        }
        170 => {
            l.v36 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v37 = (0_i64 as f64);
            return Some(if (l.v36 != 0_i64) { 171 } else { 172 });
        }
        171 => {
            l.v37 = (sub_b7f800(&[0_i64]) as f64);
            return Some(172);
        }
        172 => {
            l.v174 = ((l.v37 as i64) as f64);
            l.v38 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v39 = (0_i64 as i128);
            return Some(if (l.v38 != 0_i64) { 173 } else { 174 });
        }
        173 => {
            let _ = (((l.v39 as i64).wrapping_add(0_i64)), sub_b7f800(&[0_i64]));
            return Some(174);
        }
        174 => {
            l.v184 = ((l.v39 as i64) as i128);
            l.v40 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v41 = (0_i64 as f64);
            return Some(if (l.v40 != 0_i64) { 175 } else { 176 });
        }
        175 => {
            l.v41 = (sub_b7f800(&[0_i64]) as f64);
            return Some(176);
        }
        176 => {
            l.v162 = ((l.v41 as i64) as f64);
            l.v42 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v43 = (0_i64 as f64);
            return Some(if (l.v42 != 0_i64) { 177 } else { 178 });
        }
        177 => {
            l.v43 = (sub_b7f800(&[0_i64]) as f64);
            return Some(178);
        }
        178 => {
            l.v158 = ((l.v43 as i64) as f64);
            l.v44 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v45 = (0_i64 as f64);
            return Some(if (l.v44 != 0_i64) { 179 } else { 180 });
        }
        179 => {
            l.v45 = (sub_b7f800(&[0_i64]) as f64);
            return Some(180);
        }
        180 => {
            l.v154 = ((l.v45 as i64) as f64);
            l.v46 = 4607182418800017408_i64;
            return Some(if ((l.v174 as i64) != ((0.0_f64).to_bits() as i64)) { 181 } else { 182 });
        }
        181 => {
            l.v46 = (l.v174 as i64);
            return Some(182);
        }
        182 => {
            l.v175 = l.v46;
            l.v185 = ((_mm_cmpord_sd(&[(l.v184 as i64), (l.v184 as i64)]).wrapping_add(0_i64)) & ((l.v184 as i64).wrapping_add(0_i64)));
            l.v47 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v47 != 0_i64) && (sub_b7f580(&[0_i64, 0_i64, 0_i64]) != 0_i64)) { 183 } else { 216 });
        }
        183 => {
            let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
            l.v48 = l.a1;
            l.v49 = ((l.v273 as i64).wrapping_add(1_i64));
            let _ = (0_i64, (l.v274 as i64));
            l.n = ((l.v274 as i64) as u64);
            l.s1 = ((l.v273 as i64).wrapping_add(1_i64));
            return Some(if ((l.a1.wrapping_add(634_i64)) != 0_i64) { 184 } else { 207 });
        }
        184 => {
            l.v51 = (sub_a15f70(&[(0_i64.wrapping_add(635_i64)), (0_i64.wrapping_add(636_i64)), ({ let _ = (0_i64, [((l.v273 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v48 = l.a1;
            let _ = (0_i64, ((l.v51 as i64).wrapping_shr((57_i64 as u32))));
            l.v52 = (l.a1.wrapping_add(631_i64));
            l.v53 = (l.a1.wrapping_add(632_i64));
            l.v54 = (_mm_cvtsi32_si128(&[((l.v51 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v55 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v54 as i64), (l.v54 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(185);
        }
        185 => {
            return Some(if true { 186 } else { 195 });
        }
        186 => {
            l.v57 = ((l.v53 & (l.v51 as i64)) as u64);
            l.v58 = (_mm_loadu_si128(&[(l.v52.wrapping_add((l.v57 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v58 as i64), (l.v55 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 188 } else { 190 });
        }
        187 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(185);
        }
        188 => {
            return Some(195);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v49 = l.s1;
            let _ = (0_i64, (l.n as i64));
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v58 as i64), -1_i64])]) != 0_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(208);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v51 = ((l.i.wrapping_add(((l.v57 as i64).wrapping_add(16_i64)))) as u64);
            return Some(185);
        }
        195 => {
            l.v192 = ((l.v57 as i64) as u64);
            l.v191 = l.v53;
            l.v194 = ((l.v55 as i64) as i128);
            l.v190 = l.i;
            l.v193 = ((l.v58 as i64) as i128);
            return Some(196);
        }
        196 => {
            return Some(if true { 197 } else { 206 });
        }
        197 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v53 & ((l.v57 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.n as i64) == (l.v52.wrapping_sub((0_i64.wrapping_sub(16_i64))))) { 198 } else { 202 });
        }
        198 => {
            l.v60 = (bcmp(&[l.s1, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v52.wrapping_sub((0_i64.wrapping_sub(24_i64))))]); 0_i64 }), (l.n as i64)]) as i32);
            l.v48 = l.a1;
            return Some(if ((l.v60 as i64) == 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(206);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x1032ef0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=200..230
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1032ef0_part5(l: &mut Locals1032EF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1047240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1047280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10474d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c9440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v61 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v61 = ((((((l.v61 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v62 = ((if ((l.v61 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v61 as i64));
            l.v57 = ((l.v192 as i64) as u64);
            l.v53 = l.v191;
            l.v55 = (_mm_load_si128(&[(l.v194 as i64)]) as i128);
            l.i = l.v190;
            l.v58 = (_mm_load_si128(&[(l.v193 as i64)]) as i128);
            return Some(if ((l.v62 as i64) != 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(191);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(196);
        }
        206 => {
            return Some(213);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v63 = l.v48;
            let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((sub_1047280(&[(0_i64.wrapping_add(631_i64)), 0_i64, 0_i64]) != 0_i64) && ((l.v64 != 0_i64) && (_InterlockedDecrement64(&[l.v64]) == 0_i64))) { 209 } else { 210 });
        }
        209 => {
            let _ = sub_1047240(&[0_i64]);
            return Some(210);
        }
        210 => {
            let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
            l.v48 = l.a1;
            l.v65 = (l.a1.wrapping_add(599_i64));
            return Some(if (l.v65 == (l.a1.wrapping_add(597_i64))) { 211 } else { 212 });
        }
        211 => {
            let _ = sub_224400(&[(0_i64.wrapping_add(597_i64))]);
            l.v48 = l.a1;
            return Some(212);
        }
        212 => {
            l.v66 = (l.v48.wrapping_add(598_i64));
            l.v67 = (3_i64.wrapping_mul(l.v65));
            let _ = ((l.v66.wrapping_add(((8_i64.wrapping_mul(l.v67)).wrapping_add(16_i64)))), ((l.v270 as i64).wrapping_add(0_i64)));
            let _ = ((l.v66.wrapping_add((8_i64.wrapping_mul(l.v67)))), _mm_loadu_si128(&[l.ptr]));
            let _ = ((l.v48.wrapping_add(599_i64)), (l.v65.wrapping_add(1_i64)));
            return Some(213);
        }
        213 => {
            l.v68 = (l.v48.wrapping_add(596_i64));
            return Some(if (l.v68 == (l.v48.wrapping_add(594_i64))) { 214 } else { 215 });
        }
        214 => {
            let _ = sub_1cb610(&[(0_i64.wrapping_add(594_i64)), 0_i64]);
            l.v48 = l.a1;
            return Some(215);
        }
        215 => {
            l.v69 = (l.v48.wrapping_add(595_i64));
            l.v70 = (104_i64.wrapping_mul(l.v68));
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(16_i64)))), (l.v274 as i64));
            let _ = ((l.v69.wrapping_add(l.v70)), (l.v273 as i64));
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(24_i64)))), 0_i64);
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(32_i64)))), 4_i64);
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(40_i64)))), 0_i64);
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(48_i64)))), l.v167);
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(56_i64)))), (l.v162 as i64));
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(64_i64)))), (l.v158 as i64));
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(72_i64)))), (l.v154 as i64));
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(80_i64)))), l.v175);
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(88_i64)))), l.v185);
            let _ = ((l.v69.wrapping_add((l.v70.wrapping_add(96_i64)))), 0_i64);
            let _ = ((l.v48.wrapping_add(596_i64)), (l.v68.wrapping_add(1_i64)));
            let _ = sub_10474d0(&[0_i64]);
            return Some(216);
        }
        216 => {
            l.v71 = l.a1;
            l.v72 = (l.a1.wrapping_add(593_i64));
            return Some(if (l.v72 == (l.a1.wrapping_add(591_i64))) { 217 } else { 218 });
        }
        217 => {
            let _ = sub_1c9440(&[(0_i64.wrapping_add(591_i64))]);
            l.v71 = l.a1;
            return Some(218);
        }
        218 => {
            l.v73 = (l.v71.wrapping_add(592_i64));
            l.v74 = (16_i64.wrapping_mul(l.v72));
            let _ = ((l.v73.wrapping_add(l.v74)), l.v167);
            let _ = ((l.v73.wrapping_add((l.v74.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v71.wrapping_add(593_i64)), (l.v72.wrapping_add(1_i64)));
            l.v75 = l.v71;
            l.v76 = malloc(&[0_i64]);
            return Some(if (l.v76 == 0_i64) { 219 } else { 220 });
        }
        219 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(220);
        }
        220 => {
            let _ = (l.v76, l.v182);
            let _ = ((l.v76.wrapping_add(1_i64)), l.v150);
            let _ = ((l.v76.wrapping_add(2_i64)), l.v172);
            let _ = ((l.v76.wrapping_add(3_i64)), (l.v162 as i64));
            let _ = ((l.v76.wrapping_add(4_i64)), (l.v158 as i64));
            let _ = ((l.v76.wrapping_add(5_i64)), (l.v154 as i64));
            let _ = ((l.v76.wrapping_add(6_i64)), l.v175);
            let _ = ((l.v76.wrapping_add(7_i64)), l.v185);
            l.v77 = (l.v75.wrapping_add(571_i64));
            return Some(if (l.v77 == (l.v75.wrapping_add(569_i64))) { 221 } else { 222 });
        }
        221 => {
            l.v143 = (l.v75.wrapping_add(569_i64));
            l.v144 = l.v76;
            l.v145 = (l.v75.wrapping_add(571_i64));
            let _ = sub_1ca6a0(&[0_i64]);
            l.v77 = l.v145;
            l.v75 = l.a1;
            l.v76 = l.v144;
            return Some(222);
        }
        222 => {
            l.v78 = (l.v75.wrapping_add(570_i64));
            l.v79 = (896_i64.wrapping_mul(l.v77));
            let _ = ((l.v78.wrapping_add(l.v79)), 87_i64);
            let _ = ((l.v78.wrapping_add((l.v79.wrapping_add(8_i64)))), l.v167);
            let _ = ((l.v78.wrapping_add((l.v79.wrapping_add(24_i64)))), l.v76);
            let _ = ((l.v75.wrapping_add(571_i64)), (l.v77.wrapping_add(1_i64)));
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.result = l.v8;
            return Some(if (l.v5 != l.v6) { 3 } else { 226 });
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l._ret = l.result;
            return None;
        }
        229 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1032ef0 | size=5769B | source=crates/kr-sim/src/world/manager.rs:404
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1032ef0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u32) -> i64 {
    let mut l = Locals1032EF0 {
        a1,
        a2,
        a3,
        a4,
        i: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        result: 0_i64,
        s1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0.0_f64,
        v102: 0_i64,
        v103: 0.0_f64,
        v104: 0_i64,
        v105: 0.0_f64,
        v106: 0_i64,
        v107: 0.0_f64,
        v108: 0_i64,
        v109: 0.0_f64,
        v11: 0_i64,
        v110: 0_u32,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: false,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i32,
        v123: 0_i32,
        v124: 0_i16,
        v125: 0_i32,
        v126: 0_i32,
        v127: 0_i64,
        v128: 0_i128,
        v129: 0_i64,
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
        v146: 0_i128,
        v147: 0_i32,
        v148: 0_i16,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0.0_f64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0.0_f64,
        v155: 0.0_f64,
        v156: 0_i8,
        v157: 0_i64,
        v158: 0.0_f64,
        v159: 0.0_f64,
        v16: 0_i64,
        v160: 0_i8,
        v161: 0_i64,
        v162: 0.0_f64,
        v163: 0.0_f64,
        v164: 0_i32,
        v165: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v17: 0_i64,
        v170: 0.0_f64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0.0_f64,
        v175: 0_i64,
        v176: 0.0_f64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i128,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_i64,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_u64,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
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
        v214: 0_i32,
        v215: 0_i32,
        v216: 0_i32,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i32,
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
        v23: 0_i32,
        v230: 0_i128,
        v231: 0_i128,
        v232: 0_i128,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i128,
        v236: 0_i64,
        v237: 0_i128,
        v238: 0_i128,
        v239: 0_i128,
        v24: 0_i32,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i128,
        v244: 0_i64,
        v245: 0_i128,
        v246: 0_i128,
        v247: 0_i64,
        v248: 0_i128,
        v249: 0_i128,
        v25: 0_i32,
        v250: 0_i128,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i64,
        v256: 0_i16,
        v257: 0_i128,
        v258: 0_i32,
        v259: 0_i32,
        v26: 0_u8,
        v260: 0_i8,
        v261: 0_i8,
        v262: 0_i32,
        v263: 0_i8,
        v264: 0_i8,
        v265: 0_i64,
        v266: 0_i16,
        v267: 0_i16,
        v268: 0_i8,
        v27: 0_i64,
        v270: 0_i128,
        v271: 0_i128,
        v273: 0_i128,
        v274: 0_u64,
        v275: 0_i128,
        v276: 0_i128,
        v277: 0_i128,
        v278: 0_i128,
        v279: 0_i128,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i8,
        v282: 0_i8,
        v283: 0_i32,
        v284: 0_i16,
        v285: 0_i32,
        v286: 0_i32,
        v287: 0_i32,
        v288: 0_i32,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i16,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: 0_i64,
        v39: 0_i128,
        v40: 0_i64,
        v41: 0.0_f64,
        v42: 0_i64,
        v43: 0.0_f64,
        v44: 0_i64,
        v45: 0.0_f64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i128,
        v55: 0_i128,
        v57: 0_u64,
        v58: 0_i128,
        v6: 0_i64,
        v60: 0_i32,
        v61: 0_i32,
        v62: false,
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
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0.0_f64,
        v86: 0_i64,
        v87: 0_i32,
        v88: 0_i32,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0.0_f64,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0.0_f64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1032ef0_part0(&mut l, _pc),
            1 => sub_1032ef0_part1(&mut l, _pc),
            2 => sub_1032ef0_part2(&mut l, _pc),
            3 => sub_1032ef0_part3(&mut l, _pc),
            4 => sub_1032ef0_part4(&mut l, _pc),
            5 => sub_1032ef0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x103f160 | size=2239B | source=crates/kr-sim/src/world/manager.rs:404
// attributed_module=kr_sim::world::manager | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/manager.rs:404 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_103f160(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: i8, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: f64) {
    let mut v100: i128 = 0_i128;
    let mut v101: i128 = 0_i128;
    let mut v102: i128 = 0_i128;
    let mut v103: i64 = 0_i64;
    let mut v104: i8 = 0_i8;
    let mut v105: i64 = 0_i64;
    let mut v106: i16 = 0_i16;
    let mut v12: i8 = 0_i8;
    let mut v14: i64 = 0_i64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i32 = 0_i32;
    let mut v21: u32 = 0_u32;
    let mut v22: u32 = 0_u32;
    let mut v23: i64 = 0_i64;
    let mut v24: i32 = 0_i32;
    let mut v25: u32 = 0_u32;
    let mut v26: u64 = 0_u64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i8 = 0_i8;
    let mut v36: f64 = 0.0_f64;
    let mut v37: f64 = 0.0_f64;
    let mut v38: f64 = 0.0_f64;
    let mut v39: f64 = 0.0_f64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i32 = 0_i32;
    let mut v67: i32 = 0_i32;
    let mut v68: i8 = 0_i8;
    let mut v69: i8 = 0_i8;
    let mut v70: i8 = 0_i8;
    let mut v71: i8 = 0_i8;
    let mut v72: i8 = 0_i8;
    let mut v73: i8 = 0_i8;
    let mut v74: i8 = 0_i8;
    let mut v75: i64 = 0_i64;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: i128 = 0_i128;
    let mut v85: i128 = 0_i128;
    let mut v86: i128 = 0_i128;
    let mut v87: i128 = 0_i128;
    let mut v88: i64 = 0_i64;
    let mut v89: i128 = 0_i128;
    let mut v90: i128 = 0_i128;
    let mut v91: i128 = 0_i128;
    let mut v92: i128 = 0_i128;
    let mut v93: i128 = 0_i128;
    let mut v94: i128 = 0_i128;
    let mut v95: i128 = 0_i128;
    let mut v96: i128 = 0_i128;
    let mut v97: i128 = 0_i128;
    let mut v98: i128 = 0_i128;
    let mut v99: i128 = 0_i128;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1ca6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_faa2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb39d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v38 = ((a10 as i64) as f64);
                v36 = ((a9 as i64) as f64);
                v37 = ((a8 as i64) as f64);
                _pc = if ((a2 as i64) > 3_i64) { 1 } else { 3 };
            }
            1 => {
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v12 = ((a2 as i64) as i8);
                v14 = (0_i64.wrapping_add((11_i64.wrapping_mul((a2 as i64)))));
                _pc = if ((a8 as i64) == ((0.0_f64).to_bits() as i64)) { 4 } else { 16 };
            }
            4 => {
                v37 = ((v14.wrapping_add(6_i64)) as f64);
                _pc = if ((a9 as i64) != ((0.0_f64).to_bits() as i64)) { 5 } else { 15 };
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = if ((a10 as i64) != ((0.0_f64).to_bits() as i64)) { 7 } else { 9 };
            }
            7 => {
                _pc = 24;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v38 = ((v14.wrapping_add(8_i64)) as f64);
                _pc = if ((a4 as i64) == 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 26;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 29;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 20;
            }
            16 => {
                _pc = if ((a9 as i64) != ((0.0_f64).to_bits() as i64)) { 17 } else { 19 };
            }
            17 => {
                _pc = 6;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v36 = ((v14.wrapping_add(7_i64)) as f64);
                _pc = if ((a10 as i64) == ((0.0_f64).to_bits() as i64)) { 21 } else { 23 };
            }
            21 => {
                _pc = 10;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = if ((a4 as i64) == 0_i64) { 25 } else { 28 };
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v15 = ((a6 as i64) as f64);
                _pc = 30;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v15 = (((((-0.5_f64).to_bits() as i64).wrapping_mul((v36 as i64))).wrapping_add((a6 as i64))) as f64);
                _pc = 30;
            }
            30 => {
                v39 = ((v15 as i64) as f64);
                v16 = (a1.wrapping_add(629_i64));
                v45 = (a1.wrapping_add(630_i64));
                v17 = 0_i64;
                _pc = if (v17 == 0_i64) { 31 } else { 33 };
            }
            31 => {
                return;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v18 = v17;
                v19 = malloc(&[0_i64]);
                _pc = if (v19 == 0_i64) { 34 } else { 36 };
            }
            34 => {
                let _ = sub_16c973(&[0_i64, 0_i64]);
                _pc = 49;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                let _ = ((v19.wrapping_add(3_i64)), 811560553_i64);
                let _ = (v19, 1767993959_i64);
                v35 = ((v14.wrapping_add(80_i64)) as i8);
                _pc = if ((v35 as i64) != 0_i64) { 37 } else { 41 };
            }
            37 => {
                v46 = 0_i64;
                v48 = 0_i64;
                v50 = 0_i64;
                v52 = 0_i64;
                v53 = 0_i64;
                v54 = 0_i64;
                v55 = 0_i64;
                v56 = 0_i64;
                v57 = 0_i64;
                v58 = 0_i64;
                v59 = 7_i64;
                v60 = v19;
                v61 = 7_i64;
                v62 = -1_i64;
                v63 = -1_i64;
                v64 = -1_i64;
                v65 = -1_i64;
                v66 = (0_i64 as i32);
                v67 = (0_i64 as i32);
                v68 = (-1_i64 as i8);
                v69 = (-1_i64 as i8);
                v70 = (-1_i64 as i8);
                v71 = (-1_i64 as i8);
                v72 = (-1_i64 as i8);
                v73 = (-1_i64 as i8);
                v74 = (-1_i64 as i8);
                let _ = (v75, 4607182418800017408_i64);
                v87 = (0_i64 as i128);
                v86 = (0_i64 as i128);
                v85 = (0_i64 as i128);
                v84 = (0_i64 as i128);
                v83 = (0_i64 as i128);
                v82 = (0_i64 as i128);
                v81 = (0_i64 as i128);
                v80 = (0_i64 as i128);
                v79 = (0_i64 as i128);
                v78 = (0_i64 as i128);
                v77 = (0_i64 as i128);
                v76 = (0_i64 as i128);
                let _ = ((v75.wrapping_add(8_i64)), 0_i64);
                v88 = 0_i64;
                v89 = (0_i64 as i128);
                let _ = memset(&[v103, 0_i64, 0_i64]);
                v102 = (0_i64 as i128);
                v101 = (0_i64 as i128);
                v100 = (0_i64 as i128);
                v99 = (0_i64 as i128);
                v98 = (0_i64 as i128);
                v97 = (0_i64 as i128);
                v96 = (0_i64 as i128);
                v95 = (0_i64 as i128);
                v94 = (0_i64 as i128);
                v93 = (0_i64 as i128);
                v92 = (0_i64 as i128);
                v91 = (0_i64 as i128);
                v90 = (0_i64 as i128);
                v104 = (1_i64 as i8);
                let _ = memset(&[v105, 0_i64, 0_i64]);
                v106 = (-254_i64 as i16);
                v20 = (sub_faa2c0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
                v22 = ((v21 as i64) as u32);
                _pc = if ((v20 as i64) != 1_i64) { 38 } else { 40 };
            }
            38 => {
                return;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 45;
            }
            41 => {
                v23 = (v14.wrapping_add(5_i64));
                v46 = 0_i64;
                v48 = 0_i64;
                v50 = 0_i64;
                v52 = 0_i64;
                v53 = 0_i64;
                v54 = 0_i64;
                v55 = 0_i64;
                v56 = 0_i64;
                v57 = 0_i64;
                v58 = 0_i64;
                v59 = 7_i64;
                v60 = v19;
                v61 = 7_i64;
                v62 = -1_i64;
                v63 = -1_i64;
                v64 = -1_i64;
                v65 = -1_i64;
                v66 = (0_i64 as i32);
                v67 = (0_i64 as i32);
                v68 = (-1_i64 as i8);
                v69 = (-1_i64 as i8);
                v70 = (-1_i64 as i8);
                v71 = (-1_i64 as i8);
                v72 = (-1_i64 as i8);
                v73 = (-1_i64 as i8);
                v74 = (-1_i64 as i8);
                let _ = (v75, 0_i64);
                let _ = ((v75.wrapping_add(16_i64)), v23);
                v87 = (0_i64 as i128);
                v86 = (0_i64 as i128);
                v85 = (0_i64 as i128);
                v84 = (0_i64 as i128);
                v83 = (0_i64 as i128);
                v82 = (0_i64 as i128);
                v81 = (0_i64 as i128);
                v80 = (0_i64 as i128);
                v79 = (0_i64 as i128);
                v78 = (0_i64 as i128);
                v77 = (0_i64 as i128);
                v76 = (0_i64 as i128);
                v88 = 0_i64;
                v89 = (0_i64 as i128);
                let _ = memset(&[v103, 0_i64, 0_i64]);
                v102 = (0_i64 as i128);
                v101 = (0_i64 as i128);
                v100 = (0_i64 as i128);
                v99 = (0_i64 as i128);
                v98 = (0_i64 as i128);
                v97 = (0_i64 as i128);
                v96 = (0_i64 as i128);
                v95 = (0_i64 as i128);
                v94 = (0_i64 as i128);
                v93 = (0_i64 as i128);
                v92 = (0_i64 as i128);
                v91 = (0_i64 as i128);
                v90 = (0_i64 as i128);
                v104 = (1_i64 as i8);
                let _ = memset(&[v105, 0_i64, 0_i64]);
                v106 = (-254_i64 as i16);
                v24 = (sub_fb39d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i32);
                v22 = ((v25 as i64) as u32);
                _pc = if ((v24 as i64) != 1_i64) { 42 } else { 44 };
            }
            42 => {
                return;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                v26 = ((v18.wrapping_add(16_i64)) as u64);
                v27 = (v22 as i64);
                _pc = if ((v26 as i64) > (v22 as i64)) { 46 } else { 47 };
            }
            46 => {
                v28 = (v18.wrapping_add(8_i64));
                v29 = (792_i64.wrapping_mul((v22 as i64)));
                let _ = ((v28.wrapping_add((v29.wrapping_add(320_i64)))), a3);
                let _ = ((v28.wrapping_add((v29.wrapping_add(716_i64)))), 1_i64);
                let _ = ((v28.wrapping_add((v29.wrapping_add(717_i64)))), (v12 as i64));
                let _ = ((v28.wrapping_add((v29.wrapping_add(726_i64)))), ((v35 as i64) ^ 1_i64));
                v26 = ((v18.wrapping_add(16_i64)) as u64);
                _pc = 47;
            }
            47 => {
                _pc = if ((v26 as i64) <= (v22 as i64)) { 48 } else { 50 };
            }
            48 => {
                _pc = 49;
            }
            49 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 50;
            }
            50 => {
                let _ = sub_f55a40(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v18.wrapping_add(8_i64))]); 0_i64 }).wrapping_add((792_i64.wrapping_mul((v22 as i64)))))]);
                _pc = if (v46 == 1_i64) { 51 } else { 52 };
            }
            51 => {
                let _ = sub_f55cf0(&[(0_i64.wrapping_add(936_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 52;
            }
            52 => {
                // (*(void (__fastcall **)(__int64))(v45 + 200))(a1: v16);
                v30 = (a1.wrapping_add(571_i64));
                _pc = if (v30 == (a1.wrapping_add(569_i64))) { 53 } else { 54 };
            }
            53 => {
                let _ = sub_1ca6a0(&[(0_i64.wrapping_add(569_i64))]);
                _pc = 54;
            }
            54 => {
                v31 = (a1.wrapping_add(570_i64));
                v32 = (896_i64.wrapping_mul(v30));
                let _ = ((v31.wrapping_add(v32)), 84_i64);
                let _ = ((v31.wrapping_add((v32.wrapping_add(8_i64)))), a3);
                let _ = ((v31.wrapping_add((v32.wrapping_add(16_i64)))), (a5 as i64));
                let _ = ((v31.wrapping_add((v32.wrapping_add(24_i64)))), (v39 as i64));
                let _ = ((v31.wrapping_add((v32.wrapping_add(32_i64)))), (a7 as i64));
                let _ = ((v31.wrapping_add((v32.wrapping_add(40_i64)))), (v37 as i64));
                let _ = ((v31.wrapping_add((v32.wrapping_add(48_i64)))), (v36 as i64));
                let _ = ((v31.wrapping_add((v32.wrapping_add(56_i64)))), (v38 as i64));
                let _ = ((v31.wrapping_add((v32.wrapping_add(64_i64)))), (a11 as i64));
                let _ = ((v31.wrapping_add((v32.wrapping_add(72_i64)))), (v12 as i64));
                v33 = (v30.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(571_i64)), (v30.wrapping_add(1_i64)));
                _pc = if ((a4 as i64) == 0_i64) { 55 } else { 58 };
            }
            55 => {
                _pc = if (v33 == (a1.wrapping_add(569_i64))) { 56 } else { 57 };
            }
            56 => {
                let _ = sub_1ca6a0(&[(0_i64.wrapping_add(569_i64))]);
                v31 = (a1.wrapping_add(570_i64));
                _pc = 57;
            }
            57 => {
                v34 = (896_i64.wrapping_mul(v33));
                let _ = ((v31.wrapping_add(v34)), 6_i64);
                let _ = ((v31.wrapping_add((v34.wrapping_add(8_i64)))), -1_i64);
                let _ = ((v31.wrapping_add((v34.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v31.wrapping_add((v34.wrapping_add(24_i64)))), 7_i64);
                let _ = ((v31.wrapping_add((v34.wrapping_add(32_i64)))), (a5 as i64));
                let _ = ((v31.wrapping_add((v34.wrapping_add(40_i64)))), (a6 as i64));
                let _ = ((v31.wrapping_add((v34.wrapping_add(48_i64)))), (a7 as i64));
                let _ = ((v31.wrapping_add((v34.wrapping_add(56_i64)))), 0_i64);
                let _ = ((v31.wrapping_add((v34.wrapping_add(72_i64)))), 0_i64);
                let _ = ((v31.wrapping_add((v34.wrapping_add(88_i64)))), 0_i64);
                let _ = ((a1.wrapping_add(571_i64)), (v30.wrapping_add(2_i64)));
                _pc = 58;
            }
            58 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x109a2e0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=95 | chunks=3
#[allow(dead_code)]
struct Locals109A2E0 {
    a1: i64,
    a2: u32,
    a3: f64,
    a4: f64,
    a5: f64,
    i: i64,
    src: i32,
    v10: i64,
    v11: f64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i128,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i32,
    v21: bool,
    v22: bool,
    v23: u64,
    v24: i64,
    v25: i128,
    v26: i128,
    v27: i64,
    v28: i64,
    v30: i128,
    v32: i64,
    v33: i32,
    v34: i64,
    v35: i64,
    v36: i64,
    v38: i64,
    v39: i128,
    v41: i64,
    v42: i32,
    v43: i64,
    v44: u16,
    v47: i8,
    v48: i64,
    v49: i32,
    v5: i64,
    v50: f64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: f64,
    v57: i32,
    v58: f64,
    v59: i64,
    v6: u64,
    v60: i64,
    v61: i64,
    v63: f64,
    v66: i64,
    v67: i64,
    v68: f64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: i64,
    v80: u64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
}

// split-helper 1/3 | addr=0x109a2e0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109a2e0_part0(l: &mut Locals109A2E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = l.a1;
            l.v6 = ((l.a2 as i64) as u64);
            return Some(if ((l.a1.wrapping_add(2_i64)) > (l.a2 as i64)) { 1 } else { 90 });
        }
        1 => {
            l.v68 = (((l.a1.wrapping_add(1_i64)).wrapping_add(((792_i64.wrapping_mul((l.a2 as i64))).wrapping_add(368_i64)))) as f64);
            l.v8 = ((792_i64.wrapping_mul((l.a2 as i64))).wrapping_add((l.a1.wrapping_add(1_i64))));
            let _ = sub_f55a40(&[0_i64, 0_i64]);
            return Some(if ((l.src as i64) != 0_i64) { 2 } else { 84 });
        }
        2 => {
            l.v71 = l.v8;
            l.v70 = (792_i64.wrapping_mul((l.v6 as i64)));
            l.v66 = l.v5;
            l.v72 = ((l.v6 as i64) as u64);
            l.v10 = l.v82;
            l.v74 = l.v83;
            l.v11 = ((l.a4 as i64) as f64);
            return Some(if (l.v82 <= l.v83) { 3 } else { 73 });
        }
        3 => {
            l.v12 = l.v85;
            l.v73 = l.v86;
            l.v76 = l.v87;
            l.v77 = l.v84;
            return Some(if ((l.v86 <= l.v87) && (l.v84 <= l.v85)) { 4 } else { 72 });
        }
        4 => {
            l.v13 = (l.v5.wrapping_add(117_i64));
            l.v14 = (l.v5.wrapping_add(118_i64));
            l.v69 = (l.v5.wrapping_add(119_i64));
            l.v15 = (l.v5.wrapping_add(120_i64));
            l.v16 = (-1_i64 as i128);
            l.v67 = l.v85;
            return Some(5);
        }
        5 => {
            l.v75 = l.v10;
            l.v78 = (((l.v10 & 2097151_i64).wrapping_shl((42_i64 as u32))) as u64);
            l.v17 = l.v73;
            return Some(6);
        }
        6 => {
            l.v79 = l.v17;
            l.v80 = (((l.v78 as i64).wrapping_add((l.v17 & 2097151_i64))) as u64);
            l.v18 = l.v15;
            l.v19 = l.v77;
            return Some(7);
        }
        7 => {
            l.v20 = (l.v19 as i32);
            l.v21 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v22 = ((l.v21 as i64) != 0_i64);
            return Some(if (l.v18 != 0_i64) { 8 } else { 66 });
        }
        8 => {
            l.v23 = (((l.v80 as i64).wrapping_add((((l.v20 as i64) & 2097151_i64).wrapping_shl((21_i64 as u32))))) as u64);
            l.v24 = (5871781006564002453_i64.wrapping_mul((l.v23 as i64)));
            l.v25 = (_mm_cvtsi32_si128(&[(((5871781006564002453_i64.wrapping_mul((l.v23 as i64))).wrapping_shr((32_i64 as u32))).wrapping_shr((25_i64 as u32)))]) as i128);
            l.v26 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v25 as i64), (l.v25 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v27 = 0_i64;
            l.v28 = (5871781006564002453_i64.wrapping_mul((l.v23 as i64)));
            return Some(9);
        }
        9 => {
            return Some(if true { 10 } else { 18 });
        }
        10 => {
            let _ = (0_i64, (l.v14 & l.v28));
            l.v30 = (_mm_loadu_si128(&[(l.v13.wrapping_add(0_i64))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v30 as i64), (l.v26 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(18);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v30 as i64), (l.v16 as i64)])]) != 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(68);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v28 = (l.v27.wrapping_add((0_i64.wrapping_add(16_i64))));
            l.v27 = (l.v27 as i64).wrapping_add(16_i64);
            return Some(9);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if true { 20 } else { 27 });
        }
        20 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v14 & (0_i64.wrapping_add(0_i64))))));
            l.v32 = (l.v13.wrapping_sub(0_i64));
            return Some(if ((l.v23 as i64) == (l.v13.wrapping_sub((0_i64.wrapping_sub(32_i64))))) { 21 } else { 23 });
        }
        21 => {
            return Some(27);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v33 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v33 = ((((((l.v33 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v33 as i64));
            return Some(if ((l.v33 as i64) == 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(14);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(19);
        }
        27 => {
            l.v34 = (l.v32.wrapping_sub(8_i64));
            return Some(if (l.v34 == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(39);
        }
        29 => {
            return Some(30);
        }
        30 => {
            let _ = (0_i64, (l.v32.wrapping_sub(16_i64)));
            let _ = (0_i64, (0_i64.wrapping_add((8_i64.wrapping_mul(l.v34)))));
            l.v35 = 0_i64;
            return Some(31);
        }
        31 => {
            return Some(if (((0_i64.wrapping_add((8_i64.wrapping_mul(l.v35)))) != 0_i64) || ((0_i64.wrapping_add(((8_i64.wrapping_mul(l.v35)).wrapping_add(4_i64)))) != (l.a2 as i64))) { 32 } else { 36 });
        }
        32 => {
            l.v36 = (0_i64.wrapping_add((8_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v36.wrapping_add(8_i64)) == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(37);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(31);
        }
        36 => {
            let _ = (0_i64, (0_i64.wrapping_add(((8_i64.wrapping_mul(0_i64)).wrapping_sub(8_i64)))));
            let _ = ((0_i64.wrapping_add((8_i64.wrapping_mul(l.v35)))), 0_i64);
            let _ = ((l.v32.wrapping_sub(8_i64)), l.v34);
            return Some(37);
        }
        37 => {
            l.v12 = l.v67;
            return Some(if (l.v34 == 0_i64) { 38 } else { 65 });
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.i = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x109a2e0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109a2e0_part1(l: &mut Locals109A2E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if true { 41 } else { 50 });
        }
        41 => {
            l.v38 = (l.v14 & l.v24);
            l.v39 = (_mm_loadu_si128(&[(l.v13.wrapping_add(l.v38))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v39 as i64), (l.v26 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 43 } else { 45 });
        }
        42 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(40);
        }
        43 => {
            return Some(50);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v39 as i64), (l.v16 as i64)])]) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(68);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v24 = (l.i.wrapping_add((l.v38.wrapping_add(16_i64))));
            return Some(40);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if true { 52 } else { 59 });
        }
        52 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v14 & (l.v38.wrapping_add(0_i64))));
            let _ = (0_i64, (32_i64.wrapping_mul(0_i64)));
            l.v41 = (l.v13.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v23 as i64) == (l.v41.wrapping_sub(32_i64))) { 53 } else { 55 });
        }
        53 => {
            return Some(59);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v42 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v42 = ((((((l.v42 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v42 as i64));
            return Some(if ((l.v42 as i64) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(46);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(51);
        }
        59 => {
            l.v43 = (l.v14 & (0_i64.wrapping_sub(16_i64)));
            let _ = _BitScanReverse(&[(l.v44 as i64), _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v13.wrapping_add(l.v43))]), (l.v16 as i64)])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v13.wrapping_add(0_i64))]), (l.v16 as i64)])]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v47 = (128_i64 as i8);
            return Some(if ((((l.v44 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 60 } else { 61 });
        }
        60 => {
            l.v48 = l.v66;
            let _ = ((l.v66.wrapping_add(119_i64)), 0_i64);
            l.v47 = (-1_i64 as i8);
            return Some(62);
        }
        61 => {
            l.v48 = l.v66;
            return Some(62);
        }
        62 => {
            let _ = ((l.v13.wrapping_add(0_i64)), (l.v47 as i64));
            let _ = ((l.v13.wrapping_add((l.v43.wrapping_add(16_i64)))), (l.v47 as i64));
            let _ = ((l.v48.wrapping_add(120_i64)), ((l.v18.wrapping_neg()).wrapping_neg()));
            return Some(if (((l.v41.wrapping_sub(24_i64)).wrapping_sub(1_i64)) <= -3_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v41.wrapping_sub(16_i64))]); 0_i64 })]);
            l.v16 = (-1_i64 as i128);
            l.v12 = l.v67;
            l.v11 = ((l.a4 as i64) as f64);
            return Some(64);
        }
        64 => {
            l.v15 = l.v18;
            return Some(65);
        }
        65 => {
            return Some(67);
        }
        66 => {
            l.v18 = 0_i64;
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(if ((l.v19 <= l.v12) && (!((l.v22 as i64) != 0_i64))) { 7 } else { 69 });
        }
        69 => {
            l.v17 = (l.v79.wrapping_add(1_i64));
            return Some(if ((!((if (1_i64).overflowing_add(l.v79).1 { 1_i64 } else { 0_i64 }) != 0_i64)) && (l.v17 <= l.v76)) { 6 } else { 70 });
        }
        70 => {
            l.v10 = (l.v75.wrapping_add(1_i64));
            return Some(if ((!((if (1_i64).overflowing_add(l.v75).1 { 1_i64 } else { 0_i64 }) != 0_i64)) && (l.v10 <= l.v74)) { 5 } else { 71 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            let _ = ((l.v71.wrapping_add(328_i64)), (l.a3 as i64));
            let _ = ((l.v71.wrapping_add(336_i64)), (l.v11 as i64));
            let _ = ((l.v71.wrapping_add(344_i64)), (l.a5 as i64));
            l.v6 = ((l.v72 as i64) as u64);
            l.v5 = l.v66;
            return Some(if ((l.v71.wrapping_add(224_i64)) == 1_i64) { 74 } else { 77 });
        }
        74 => {
            l.v49 = ((l.v71.wrapping_add(228_i64)) as i32);
            l.v50 = (((l.v11 as i64).wrapping_sub((l.v68 as i64))) as f64);
            l.v51 = (l.v66.wrapping_add(321_i64));
            return Some(if (l.v51 == (l.v66.wrapping_add(319_i64))) { 75 } else { 76 });
        }
        75 => {
            l.v63 = ((l.v50 as i64) as f64);
            let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
            l.v50 = ((l.v63 as i64) as f64);
            return Some(76);
        }
        76 => {
            l.v52 = (l.v66.wrapping_add(320_i64));
            l.v53 = (32_i64.wrapping_mul(l.v51));
            let _ = ((l.v52.wrapping_add(l.v53)), 1_i64);
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(4_i64)))), (l.v49 as i64));
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(8_i64)))), (l.a3 as i64));
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(16_i64)))), (l.v50 as i64));
            let _ = ((l.v52.wrapping_add((l.v53.wrapping_add(24_i64)))), (l.a5 as i64));
            let _ = ((l.v66.wrapping_add(321_i64)), (l.v51.wrapping_add(1_i64)));
            return Some(77);
        }
        77 => {
            l.v54 = (l.v66.wrapping_add(321_i64));
            return Some(if (l.v54 == (l.v66.wrapping_add(319_i64))) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
            return Some(79);
        }
        79 => {
            let _ = (((l.v66.wrapping_add(320_i64)).wrapping_add((32_i64.wrapping_mul(l.v54)))), 2_i64);
            let _ = ((l.v66.wrapping_add(321_i64)), (l.v54.wrapping_add(1_i64)));
            l.v55 = ((l.v66.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v55 as i64) <= (l.v72 as i64)) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x109a2e0 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=80..95
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109a2e0_part2(l: &mut Locals109A2E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc7560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(81);
        }
        81 => {
            let _ = sub_f55a40(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add(l.v70))]);
            return Some(if ((l.src as i64) == 1_i64) { 82 } else { 83 });
        }
        82 => {
            let _ = sub_f55cf0(&[(0_i64.wrapping_add(936_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(83);
        }
        83 => {
            return Some(89);
        }
        84 => {
            l.v56 = ((l.a3 as i64) as f64);
            let _ = ((l.v8.wrapping_add(328_i64)), (l.a3 as i64));
            let _ = ((l.v8.wrapping_add(336_i64)), (l.a4 as i64));
            let _ = ((l.v8.wrapping_add(344_i64)), (l.a5 as i64));
            return Some(if ((l.v8.wrapping_add(224_i64)) == 1_i64) { 85 } else { 88 });
        }
        85 => {
            l.v57 = ((l.v8.wrapping_add(228_i64)) as i32);
            l.v58 = (((l.a4 as i64).wrapping_sub((l.v68 as i64))) as f64);
            l.v59 = (l.v5.wrapping_add(321_i64));
            return Some(if (l.v59 == (l.v5.wrapping_add(319_i64))) { 86 } else { 87 });
        }
        86 => {
            let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
            l.v56 = ((l.a3 as i64) as f64);
            l.v58 = (((l.a4 as i64).wrapping_sub((l.v68 as i64))) as f64);
            return Some(87);
        }
        87 => {
            l.v60 = (l.v5.wrapping_add(320_i64));
            l.v61 = (32_i64.wrapping_mul(l.v59));
            let _ = ((l.v60.wrapping_add(l.v61)), 1_i64);
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(4_i64)))), (l.v57 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(8_i64)))), (l.v56 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(16_i64)))), (l.v58 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(24_i64)))), (l.a5 as i64));
            let _ = ((l.v5.wrapping_add(321_i64)), (l.v59.wrapping_add(1_i64)));
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if ((l.v5.wrapping_add(2_i64)) > (l.v6 as i64)) { 91 } else { 94 });
        }
        91 => {
            let _ = sub_fc7560(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((792_i64.wrapping_mul((l.v6 as i64)))))]);
            return Some(if ((l.v5.wrapping_add(377_i64)) > (l.v6 as i64)) { 92 } else { 93 });
        }
        92 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v5.wrapping_add(376_i64)).wrapping_add((368_i64.wrapping_mul((l.v6 as i64)))))]); 0_i64 }), (l.src as i64), 0_i64]);
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x109a2e0 | size=1700B | source=crates/kr-sim/src/world/manager.rs:404
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109a2e0(mut a1: i64, mut a2: u32, mut a3: f64, mut a4: f64, mut a5: f64) {
    let mut l = Locals109A2E0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        src: 0_i32,
        v10: 0_i64,
        v11: 0.0_f64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i128,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i32,
        v21: false,
        v22: false,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_i64,
        v30: 0_i128,
        v32: 0_i64,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v38: 0_i64,
        v39: 0_i128,
        v41: 0_i64,
        v42: 0_i32,
        v43: 0_i64,
        v44: 0_u16,
        v47: 0_i8,
        v48: 0_i64,
        v49: 0_i32,
        v5: 0_i64,
        v50: 0.0_f64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0.0_f64,
        v57: 0_i32,
        v58: 0.0_f64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v63: 0.0_f64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0.0_f64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_109a2e0_part0(&mut l, _pc),
            1 => sub_109a2e0_part1(&mut l, _pc),
            2 => sub_109a2e0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x109b870 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=66 | chunks=2
#[allow(dead_code)]
struct Locals109B870 {
    a1: i64,
    a2: u32,
    a3: i64,
    i: i64,
    src: i64,
    v10: i64,
    v11: i128,
    v12: i128,
    v14: u64,
    v15: i128,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i32,
    v26: f64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: f64,
    v39: i64,
    v4: u64,
    v40: f64,
    v41: f64,
    v42: i64,
    v43: i32,
    v44: i64,
    v45: i64,
    v47: i64,
    v7: u64,
    v9: i64,
}

// split-helper 1/2 | addr=0x109b870 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109b870_part0(l: &mut Locals109B870, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f650d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = ((l.a2 as i64) as u64);
            return Some(if ((l.a1.wrapping_add(130_i64)) != 0_i64) { 1 } else { 58 });
        }
        1 => {
            l.v7 = (sub_5891a0(&[(0_i64.wrapping_add(131_i64)), (0_i64.wrapping_add(132_i64)), l.a3]) as u64);
            l.v9 = (l.a1.wrapping_add(127_i64));
            l.v10 = (l.a1.wrapping_add(128_i64));
            l.v11 = (_mm_cvtsi32_si128(&[((l.v7 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v12 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v11 as i64), (l.v11 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 12 });
        }
        3 => {
            l.v14 = ((l.v10 & (l.v7 as i64)) as u64);
            l.v15 = (_mm_loadu_si128(&[(l.v9.wrapping_add((l.v14 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v15 as i64), (l.v12 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 5 } else { 7 });
        }
        4 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(2);
        }
        5 => {
            return Some(12);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v15 as i64), -1_i64])]) != 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(59);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v7 = ((l.i.wrapping_add(((l.v14 as i64).wrapping_add(16_i64)))) as u64);
            return Some(2);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 21 });
        }
        14 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v17 = (-5_i64.wrapping_mul((l.v10 & ((l.v14 as i64).wrapping_add(0_i64)))));
            return Some(if (l.a3 == (l.v9.wrapping_add(((8_i64.wrapping_mul(l.v17)).wrapping_sub(40_i64))))) { 15 } else { 17 });
        }
        15 => {
            return Some(21);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(8);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(13);
        }
        21 => {
            return Some(if ((l.a1.wrapping_add(2_i64)) > (l.v4 as i64)) { 22 } else { 57 });
        }
        22 => {
            l.v18 = (l.v9.wrapping_add((8_i64.wrapping_mul(l.v17))));
            l.v19 = (l.a1.wrapping_add(1_i64));
            l.v44 = (l.v18.wrapping_sub(24_i64));
            l.v45 = (l.v18.wrapping_sub(8_i64));
            l.v20 = (792_i64.wrapping_mul((l.v4 as i64)));
            l.v21 = (l.v19.wrapping_add(((792_i64.wrapping_mul((l.v4 as i64))).wrapping_add(320_i64))));
            l.v41 = ((l.v19.wrapping_add(((792_i64.wrapping_mul((l.v4 as i64))).wrapping_add(368_i64)))) as f64);
            l.v38 = (((l.v18.wrapping_sub(16_i64)).wrapping_add((l.v41 as i64))) as f64);
            let _ = sub_f650d0(&[l.a1, 0_i64]);
            l.v22 = l.v44;
            l.v23 = l.v45;
            return Some(if ((l.a1.wrapping_add(2_i64)) > (l.v4 as i64)) { 23 } else { 28 });
        }
        23 => {
            l.v24 = (l.a1.wrapping_add(1_i64));
            let _ = ((l.v24.wrapping_add((l.v20.wrapping_add(328_i64)))), l.v44);
            let _ = ((l.v24.wrapping_add((l.v20.wrapping_add(336_i64)))), (l.v38 as i64));
            let _ = ((l.v24.wrapping_add((l.v20.wrapping_add(344_i64)))), l.v45);
            return Some(if ((l.v24.wrapping_add((l.v20.wrapping_add(224_i64)))) == 1_i64) { 24 } else { 27 });
        }
        24 => {
            l.v25 = ((l.v20.wrapping_add((l.v24.wrapping_add(228_i64)))) as i32);
            l.v26 = (((l.v38 as i64).wrapping_sub((l.v41 as i64))) as f64);
            l.v27 = (l.a1.wrapping_add(321_i64));
            return Some(if (l.v27 == (l.a1.wrapping_add(319_i64))) { 25 } else { 26 });
        }
        25 => {
            l.v40 = (((l.v38 as i64).wrapping_sub((l.v41 as i64))) as f64);
            l.v42 = (l.a1.wrapping_add(321_i64));
            l.v43 = ((l.v20.wrapping_add((l.v24.wrapping_add(228_i64)))) as i32);
            let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
            l.v25 = ((l.v43 as i64) as i32);
            l.v27 = l.v42;
            l.v26 = ((l.v40 as i64) as f64);
            l.v22 = l.v44;
            l.v23 = l.v45;
            return Some(26);
        }
        26 => {
            l.v28 = (l.a1.wrapping_add(320_i64));
            l.v29 = (32_i64.wrapping_mul(l.v27));
            let _ = ((l.v28.wrapping_add(l.v29)), 1_i64);
            let _ = ((l.v28.wrapping_add((l.v29.wrapping_add(4_i64)))), (l.v25 as i64));
            let _ = ((l.v28.wrapping_add((l.v29.wrapping_add(8_i64)))), l.v22);
            let _ = ((l.v28.wrapping_add((l.v29.wrapping_add(16_i64)))), (l.v26 as i64));
            let _ = ((l.v28.wrapping_add((l.v29.wrapping_add(24_i64)))), l.v23);
            let _ = ((l.a1.wrapping_add(321_i64)), (l.v27.wrapping_add(1_i64)));
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v39 = l.a3;
            l.v30 = (l.a1.wrapping_add(321_i64));
            return Some(if (l.v30 == (l.a1.wrapping_add(319_i64))) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
            return Some(30);
        }
        30 => {
            let _ = (((l.a1.wrapping_add(320_i64)).wrapping_add((32_i64.wrapping_mul(l.v30)))), 2_i64);
            let _ = ((l.a1.wrapping_add(321_i64)), (l.v30.wrapping_add(1_i64)));
            l.v31 = ((l.a1.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v31 as i64) <= (l.v4 as i64)) { 31 } else { 32 });
        }
        31 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(32);
        }
        32 => {
            let _ = sub_f55a40(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add(l.v20))]);
            return Some(if ((l.src.wrapping_add(0_i64)) == 1_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = sub_f55cf0(&[(0_i64.wrapping_add(936_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(10_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(34);
        }
        34 => {
            l.v32 = (l.a1.wrapping_add(55_i64));
            l.v33 = ((l.a1.wrapping_add(56_i64)) as u64);
            return Some(if ((l.v33 as i64) != 0_i64) { 35 } else { 50 });
        }
        35 => {
            l.v34 = (8_i64.wrapping_mul((l.v33 as i64)));
            l.v35 = 0_i64;
            return Some(36);
        }
        36 => {
            return Some(if ((l.v32.wrapping_add((8_i64.wrapping_mul(l.v35)))) != l.v21) { 37 } else { 41 });
        }
        37 => {
            l.v35 = (l.v35 as i64).wrapping_add(1_i64) as i64;
            l.v34 = (l.v34 as i64).wrapping_sub(8_i64);
            return Some(if (l.v34 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(51);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x109b870 | source=crates/kr-sim/src/world/manager.rs:404 | blocks=40..66
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109b870_part1(l: &mut Locals109B870, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc7560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(36);
        }
        41 => {
            return Some(if ((l.v35.wrapping_add(1_i64)) < (l.v33 as i64)) { 42 } else { 47 });
        }
        42 => {
            let _ = ((l.v32.wrapping_add(((8_i64.wrapping_mul(l.v35)).wrapping_add(8_i64)))), l.v39);
            return Some(if ((l.a1.wrapping_add(2_i64)) <= (l.v4 as i64)) { 43 } else { 45 });
        }
        43 => {
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(63);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if ((l.v33 as i64) == (l.a1.wrapping_add(54_i64))) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_1abc10(&[(0_i64.wrapping_add(54_i64))]);
            l.v32 = (l.a1.wrapping_add(55_i64));
            return Some(49);
        }
        49 => {
            let _ = ((l.v32.wrapping_add((8_i64.wrapping_mul((l.v33 as i64))))), l.v39);
            l.v37 = (((l.v33 as i64).wrapping_add(1_i64)) as u64);
            return Some(56);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v36 = (l.a1.wrapping_add(54_i64));
            return Some(if ((l.v33 as i64) == l.v36) { 52 } else { 53 });
        }
        52 => {
            let _ = sub_1abc10(&[(0_i64.wrapping_add(54_i64))]);
            l.v36 = (l.a1.wrapping_add(54_i64));
            l.v32 = (l.a1.wrapping_add(55_i64));
            return Some(53);
        }
        53 => {
            let _ = ((l.v32.wrapping_add((8_i64.wrapping_mul((l.v33 as i64))))), l.v21);
            let _ = ((l.a1.wrapping_add(56_i64)), ((l.v33 as i64).wrapping_add(1_i64)));
            return Some(if (((l.v33 as i64).wrapping_add(1_i64)) == l.v36) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_1abc10(&[(0_i64.wrapping_add(54_i64))]);
            l.v32 = (l.a1.wrapping_add(55_i64));
            return Some(55);
        }
        55 => {
            let _ = ((l.v32.wrapping_add(((8_i64.wrapping_mul((l.v33 as i64))).wrapping_add(8_i64)))), l.v39);
            l.v37 = (((l.v33 as i64).wrapping_add(2_i64)) as u64);
            return Some(56);
        }
        56 => {
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v37 as i64));
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if ((l.a1.wrapping_add(2_i64)) <= (l.v4 as i64)) { 60 } else { 62 });
        }
        60 => {
            return None;
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            let _ = sub_fc7560(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((792_i64.wrapping_mul((l.v4 as i64)))))]);
            return Some(if ((l.a1.wrapping_add(377_i64)) > (l.v4 as i64)) { 64 } else { 65 });
        }
        64 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1.wrapping_add(376_i64)).wrapping_add((368_i64.wrapping_mul((l.v4 as i64)))))]); 0_i64 }), l.src, 0_i64]);
            return Some(65);
        }
        65 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x109b870 | size=999B | source=crates/kr-sim/src/world/manager.rs:404
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109b870(mut a1: i64, mut a2: u32, mut a3: i64) {
    let mut l = Locals109B870 {
        a1,
        a2,
        a3,
        i: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i128,
        v12: 0_i128,
        v14: 0_u64,
        v15: 0_i128,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i32,
        v26: 0.0_f64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0.0_f64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0_i64,
        v43: 0_i32,
        v44: 0_i64,
        v45: 0_i64,
        v47: 0_i64,
        v7: 0_u64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_109b870_part0(&mut l, _pc),
            1 => sub_109b870_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x109bc60 | size=733B | source=crates/kr-sim/src/world/manager.rs:404
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109bc60(mut a1: i64, mut a2: u32) {
    let mut src: i64 = 0_i64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i32 = 0_i32;
    let mut v15: f64 = 0.0_f64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v21: u64 = 0_u64;
    let mut v22: u64 = 0_u64;
    let mut v23: u64 = 0_u64;
    let mut v24: i32 = 0_i32;
    let mut v25: i64 = 0_i64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: i128 = 0_i128;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f55cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f650d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc7560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = ((a2 as i64) as u64);
                _pc = if ((a1.wrapping_add(2_i64)) > (a2 as i64)) { 1 } else { 28 };
            }
            1 => {
                v4 = (a1.wrapping_add(56_i64));
                _pc = if (v4 != 0_i64) { 2 } else { 27 };
            }
            2 => {
                v5 = (792_i64.wrapping_mul((a2 as i64)));
                v6 = (a1.wrapping_add(1_i64));
                v7 = (v6.wrapping_add((v5.wrapping_add(320_i64))));
                v8 = (8_i64.wrapping_mul(v4));
                v9 = (0_i64 as u64);
                _pc = 3;
            }
            3 => {
                _pc = if (((a1.wrapping_add(55_i64)).wrapping_add((8_i64.wrapping_mul((v9 as i64))))) != v7) { 4 } else { 8 };
            }
            4 => {
                v9 = (v9 as i64).wrapping_add(1_i64) as u64;
                v8 = (v8 as i64).wrapping_sub(8_i64);
                _pc = if (v8 == 0_i64) { 5 } else { 7 };
            }
            5 => {
                _pc = 29;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 3;
            }
            8 => {
                v26 = ((v6.wrapping_add(((792_i64.wrapping_mul((a2 as i64))).wrapping_add(368_i64)))) as f64);
                v25 = (v6.wrapping_add(((792_i64.wrapping_mul((a2 as i64))).wrapping_add(392_i64))));
                v28 = ((v6.wrapping_add(((792_i64.wrapping_mul((a2 as i64))).wrapping_add(376_i64)))) as i128);
                let _ = sub_f650d0(&[a1, 0_i64]);
                v11 = (((v28 as i64).wrapping_add(0_i64)) as f64);
                v12 = v25;
                _pc = if ((a1.wrapping_add(2_i64)) > (v3 as i64)) { 9 } else { 14 };
            }
            9 => {
                v13 = (a1.wrapping_add(1_i64));
                let _ = ((v13.wrapping_add((v5.wrapping_add(328_i64)))), (v28 as i64));
                let _ = ((v13.wrapping_add((v5.wrapping_add(344_i64)))), v25);
                _pc = if ((v13.wrapping_add((v5.wrapping_add(224_i64)))) == 1_i64) { 10 } else { 13 };
            }
            10 => {
                v14 = ((v5.wrapping_add((v13.wrapping_add(228_i64)))) as i32);
                v15 = (((_mm_unpackhi_pd(&[(v28 as i64), (v28 as i64)]).wrapping_add(0_i64)).wrapping_sub((v26 as i64))) as f64);
                v16 = (a1.wrapping_add(321_i64));
                _pc = if (v16 == (a1.wrapping_add(319_i64))) { 11 } else { 12 };
            }
            11 => {
                v27 = ((v15 as i64) as f64);
                v24 = ((v5.wrapping_add((v13.wrapping_add(228_i64)))) as i32);
                let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
                v14 = ((v24 as i64) as i32);
                v15 = ((v27 as i64) as f64);
                v11 = (((v28 as i64).wrapping_add(0_i64)) as f64);
                v12 = v25;
                _pc = 12;
            }
            12 => {
                v17 = (a1.wrapping_add(320_i64));
                v18 = (32_i64.wrapping_mul(v16));
                let _ = ((v17.wrapping_add(v18)), 1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(4_i64)))), (v14 as i64));
                let _ = ((v17.wrapping_add((v18.wrapping_add(8_i64)))), (v11 as i64));
                let _ = ((v17.wrapping_add((v18.wrapping_add(16_i64)))), (v15 as i64));
                let _ = ((v17.wrapping_add((v18.wrapping_add(24_i64)))), v12);
                let _ = ((a1.wrapping_add(321_i64)), (v16.wrapping_add(1_i64)));
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v19 = (a1.wrapping_add(321_i64));
                _pc = if (v19 == (a1.wrapping_add(319_i64))) { 15 } else { 16 };
            }
            15 => {
                let _ = sub_1c9fc0(&[(0_i64.wrapping_add(319_i64))]);
                _pc = 16;
            }
            16 => {
                let _ = (((a1.wrapping_add(320_i64)).wrapping_add((32_i64.wrapping_mul(v19)))), 2_i64);
                let _ = ((a1.wrapping_add(321_i64)), (v19.wrapping_add(1_i64)));
                v20 = ((a1.wrapping_add(2_i64)) as u64);
                _pc = if ((v20 as i64) <= (v3 as i64)) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = sub_f55a40(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add(v5))]);
                _pc = if ((src.wrapping_add(0_i64)) == 1_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_f55cf0(&[(0_i64.wrapping_add(936_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(10_i64)), 0_i64, 0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                v21 = ((a1.wrapping_add(56_i64)) as u64);
                v22 = (((v9 as i64).wrapping_add(2_i64)) as u64);
                _pc = if ((v21 as i64) < ((v9 as i64).wrapping_add(2_i64))) { 21 } else { 22 };
            }
            21 => {
                v22 = ((a1.wrapping_add(56_i64)) as u64);
                _pc = 22;
            }
            22 => {
                _pc = if ((v21 as i64) < (v9 as i64)) { 23 } else { 24 };
            }
            23 => {
                let _ = sub_172550(&[0_i64, 0_i64, (0_i64.wrapping_add(56_i64)), 0_i64]);
                _pc = 24;
            }
            24 => {
                let _ = ((a1.wrapping_add(56_i64)), (v9 as i64));
                _pc = if (((v21 as i64) > ((v9 as i64).wrapping_add(2_i64))) && ((v21 as i64) != (v9 as i64))) { 25 } else { 26 };
            }
            25 => {
                v23 = (((v21 as i64).wrapping_sub((v22 as i64))) as u64);
                let _ = memmove(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((a1.wrapping_add(55_i64)).wrapping_add((8_i64.wrapping_mul((v9 as i64)))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((a1.wrapping_add(55_i64)).wrapping_add((8_i64.wrapping_mul((v22 as i64)))))]); 0_i64 }), (0_i64.wrapping_mul((v23 as i64)))]);
                let _ = ((a1.wrapping_add(56_i64)), ((v9 as i64).wrapping_add((v23 as i64))));
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = if ((a1.wrapping_add(2_i64)) > (v3 as i64)) { 30 } else { 33 };
            }
            30 => {
                let _ = sub_fc7560(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((792_i64.wrapping_mul((v3 as i64)))))]);
                _pc = if ((a1.wrapping_add(377_i64)) > (v3 as i64)) { 31 } else { 32 };
            }
            31 => {
                let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((a1.wrapping_add(376_i64)).wrapping_add((368_i64.wrapping_mul((v3 as i64)))))]); 0_i64 }), src, 0_i64]);
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=262 | chunks=7
#[allow(dead_code)]
struct LocalsFB39D0 {
    a1: i64,
    a10: f64,
    a11: f64,
    a2: u64,
    a3: i64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: i128,
    a8: i128,
    a9: f64,
    ptr: f64,
    ptra: i64,
    s2: i64,
    src: i64,
    srca: i64,
    srcb: i64,
    srcc: i64,
    srcd: f64,
    srce: f64,
    srcf: f64,
    v100: u64,
    v101: u64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v107: i8,
    v108: i8,
    v109: i8,
    v11: u64,
    v110: i8,
    v111: i8,
    v112: i8,
    v113: i8,
    v114: i8,
    v122: f64,
    v123: f64,
    v124: u32,
    v125: i64,
    v126: i64,
    v127: i8,
    v13: u64,
    v134: f64,
    v135: i64,
    v136: i64,
    v137: i32,
    v138: i64,
    v139: u64,
    v14: i64,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i64,
    v145: i32,
    v146: i64,
    v147: f64,
    v148: f64,
    v149: f64,
    v15: i64,
    v150: i128,
    v151: f64,
    v152: i64,
    v153: f64,
    v154: f64,
    v155: i128,
    v156: i64,
    v157: i128,
    v158: i128,
    v159: f64,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: i32,
    v163: i32,
    v164: i32,
    v165: i128,
    v166: i32,
    v167: i32,
    v168: i32,
    v169: i8,
    v17: i64,
    v170: i8,
    v171: i8,
    v172: i8,
    v173: bool,
    v174: i8,
    v175: bool,
    v176: i16,
    v177: i8,
    v178: i8,
    v179: i8,
    v18: f64,
    v180: i8,
    v181: i8,
    v182: i16,
    v183: i8,
    v184: i8,
    v185: i8,
    v186: i32,
    v187: i16,
    v188: i8,
    v189: i32,
    v19: f64,
    v190: i16,
    v191: i8,
    v192: i128,
    v193: i16,
    v194: u8,
    v195: i8,
    v196: i32,
    v197: i8,
    v20: f64,
    v200: u64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v207: f64,
    v208: i64,
    v209: i8,
    v21: f64,
    v210: i8,
    v211: bool,
    v212: i8,
    v213: i8,
    v214: i8,
    v215: bool,
    v22: f64,
    v23: i128,
    v24: f64,
    v25: i128,
    v26: f64,
    v27: i64,
    v28: f64,
    v29: i128,
    v30: i64,
    v31: f64,
    v32: i128,
    v33: i128,
    v34: f64,
    v35: i128,
    v36: f64,
    v37: i128,
    v38: i128,
    v39: f64,
    v40: f64,
    v41: u8,
    v42: u32,
    v43: f64,
    v44: i8,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: f64,
    v49: i32,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: f64,
    v54: f64,
    v55: i8,
    v56: i64,
    v57: f64,
    v58: i128,
    v59: i128,
    v60: f64,
    v61: i8,
    v62: i8,
    v63: i8,
    v64: i8,
    v65: bool,
    v66: i64,
    v67: f64,
    v68: i32,
    v69: i8,
    v70: bool,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: f64,
    v77: bool,
    v78: f64,
    v79: i64,
    v80: i64,
    v81: i8,
    v82: bool,
    v83: i128,
    v84: f64,
    v85: f64,
    v86: f64,
    v87: f64,
    v88: i64,
    v89: bool,
    v90: i64,
    v91: f64,
    v92: f64,
    v93: i64,
    v94: i64,
    v95: f64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: u32,
    _ret: i64,
}

// split-helper 1/7 | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb39d0_part0(l: &mut LocalsFB39D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            // _BOOL8 v206;
            l.v13 = ((l.a2 as i64) as u64);
            l.v142 = ((l.a8 as i64) as i128);
            l.v141 = ((l.a7 as i64) as i128);
            l.v14 = l.a1;
            l.v15 = (l.a3.wrapping_add(160_i64));
            return Some(if ((l.v15 == -1_i64) || ((l.a3.wrapping_add(176_i64)) == 0_i64)) { 1 } else { 7 });
        }
        1 => {
            l.v16 = malloc(&[6_i64]);
            return Some(if (l.v16 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            let _ = sub_16c973(&[1_i64, 6_i64]);
            return Some(137);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v17 = l.v16;
            let _ = ((l.v16.wrapping_add(2_i64)), 12383_i64);
            let _ = (l.v16, 1819042167_i64);
            return Some(if (l.v15 > 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = free(&[(l.a3.wrapping_add(168_i64))]);
            return Some(6);
        }
        6 => {
            let _ = ((l.a3.wrapping_add(160_i64)), 6_i64);
            let _ = ((l.a3.wrapping_add(168_i64)), l.v17);
            let _ = ((l.a3.wrapping_add(176_i64)), 6_i64);
            return Some(7);
        }
        7 => {
            l.v18 = ((l.a3.wrapping_add(528_i64)) as f64);
            l.v19 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v18 as i64) == ((0.0_f64).to_bits() as i64)) { 8 } else { 9 });
        }
        8 => {
            l.v18 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(9);
        }
        9 => {
            return Some(if ((l.v18 as i64) >= ((0.0_f64).to_bits() as i64)) { 10 } else { 13 });
        }
        10 => {
            l.v19 = ((l.v18 as i64) as f64);
            return Some(if ((l.v18 as i64) > ((1.0_f64).to_bits() as i64)) { 11 } else { 12 });
        }
        11 => {
            l.v19 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v20 = (((l.v19 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v20 as i64) != 0_i64) { 14 } else { 17 });
        }
        14 => {
            l.srcd = ((l.v20 as i64) as f64);
            l.v21 = (sub_1fa22b0(&[(l.v20 as i64)]) as f64);
            l.v20 = ((l.v21 as i64) as f64);
            return Some(if (((l.srcd as i64).wrapping_sub((l.v21 as i64))) >= ((0.5_f64).to_bits() as i64)) { 15 } else { 16 });
        }
        15 => {
            l.v20 = (((l.v21 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = ((l.a3.wrapping_add(528_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v20 as i64).wrapping_div(_d) } }));
            l.v22 = ((l.a3.wrapping_add(584_i64)) as f64);
            l.v23 = (0_i64 as i128);
            return Some(if ((l.v22 as i64) >= ((0.0_f64).to_bits() as i64)) { 18 } else { 21 });
        }
        18 => {
            l.v23 = ((l.a3.wrapping_add(584_i64)) as i128);
            return Some(if ((l.v22 as i64) > ((1.0_f64).to_bits() as i64)) { 19 } else { 20 });
        }
        19 => {
            l.v23 = (0_i64 as i128);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = ((l.v23 as i64), ((l.v23 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if ((((l.v23 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 22 } else { 28 });
        }
        22 => {
            let _ = (l.src, (l.v23 as i64));
            let _ = ((l.v23 as i64), sub_1fa22b0(&[(l.v23 as i64)]));
            return Some(if ((l.src.wrapping_sub((l.v23 as i64))) >= ((0.5_f64).to_bits() as i64)) { 23 } else { 24 });
        }
        23 => {
            let _ = ((l.v23 as i64), ((l.v23 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(27);
        }
        24 => {
            return Some(if (((if ((l.v23 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[l.src]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = ((l.v23 as i64), -9223372036854775808_i64);
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = ((l.a3.wrapping_add(584_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v23 as i64).wrapping_div(_d) } }));
            l.v24 = ((l.a3.wrapping_add(592_i64)) as f64);
            l.v25 = (0_i64 as i128);
            return Some(if ((l.v24 as i64) >= ((0.0_f64).to_bits() as i64)) { 29 } else { 32 });
        }
        29 => {
            l.v25 = ((l.a3.wrapping_add(592_i64)) as i128);
            return Some(if ((l.v24 as i64) > ((1.0_f64).to_bits() as i64)) { 30 } else { 31 });
        }
        30 => {
            l.v25 = (0_i64 as i128);
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = ((l.v25 as i64), ((l.v25 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if ((((l.v25 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 33 } else { 39 });
        }
        33 => {
            let _ = (l.srca, (l.v25 as i64));
            let _ = ((l.v25 as i64), sub_1fa22b0(&[(l.v25 as i64)]));
            return Some(if ((l.srca.wrapping_sub((l.v25 as i64))) >= ((0.5_f64).to_bits() as i64)) { 34 } else { 35 });
        }
        34 => {
            let _ = ((l.v25 as i64), ((l.v25 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(38);
        }
        35 => {
            return Some(if (((if ((l.v25 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[l.srca]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = ((l.v25 as i64), -9223372036854775808_i64);
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = ((l.a3.wrapping_add(592_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v25 as i64).wrapping_div(_d) } }));
            l.v26 = ((l.a3.wrapping_add(600_i64)) as f64);
            l.v27 = 0_i64;
            return Some(if ((l.v26 as i64) >= ((0.0_f64).to_bits() as i64)) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb39d0_part1(l: &mut LocalsFB39D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v27 = (l.a3.wrapping_add(600_i64));
            return Some(if ((l.v26 as i64) > ((360.0_f64).to_bits() as i64)) { 41 } else { 42 });
        }
        41 => {
            l.v27 = 4645040803167600640_i64;
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = ((l.a3.wrapping_add(600_i64)), l.v27);
            return Some(if ((l.a3.wrapping_add(64_i64)) == 1_i64) { 44 } else { 76 });
        }
        44 => {
            l.v28 = ((l.a3.wrapping_add(72_i64)) as f64);
            return Some(if ((l.v28 as i64) != ((0.0_f64).to_bits() as i64)) { 45 } else { 75 });
        }
        45 => {
            let _ = (((l.v29 as i64).wrapping_add(0_i64)), sub_1fa2550(&[(l.v28 as i64)]));
            l.v30 = 0_i64;
            let _ = ((l.v31 as i64), ((!(_mm_cmpeq_sd(&[(l.v29 as i64), 0_i64]).wrapping_add(0_i64))) & ((l.v29 as i64).wrapping_add(0_i64))));
            return Some(if ((l.v31 as i64) >= ((0.0_f64).to_bits() as i64)) { 46 } else { 49 });
        }
        46 => {
            l.v30 = (l.v31 as i64);
            return Some(if ((l.v31 as i64) > ((100.0_f64).to_bits() as i64)) { 47 } else { 48 });
        }
        47 => {
            l.v30 = 4636737291354636288_i64;
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            let _ = ((l.a3.wrapping_add(64_i64)), 1_i64);
            let _ = ((l.a3.wrapping_add(72_i64)), l.v30);
            l.v32 = ((l.a3.wrapping_add(88_i64)) as i128);
            l.v33 = (0_i64 as i128);
            return Some(if ((l.v32 as i64) == ((0.0_f64).to_bits() as i64)) { 50 } else { 69 });
        }
        50 => {
            l.v32 = (0_i64 as i128);
            return Some(if ((l.a3.wrapping_add(80_i64)) != 0_i64) { 51 } else { 68 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if ((l.v32 as i64) < ((0.0_f64).to_bits() as i64)) { 53 } else { 63 });
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = ((l.v33 as i64), ((l.v33 as i64).wrapping_mul(((10.0_f64).to_bits() as i64))));
            return Some(if ((((l.v33 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 55 } else { 61 });
        }
        55 => {
            let _ = (l.srcb, (l.v33 as i64));
            let _ = ((l.v33 as i64), sub_1fa22b0(&[(l.v33 as i64)]));
            return Some(if ((l.srcb.wrapping_sub((l.v33 as i64))) >= ((0.5_f64).to_bits() as i64)) { 56 } else { 57 });
        }
        56 => {
            let _ = ((l.v33 as i64), ((l.v33 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(60);
        }
        57 => {
            return Some(if (((if ((l.v33 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[l.srcb]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 58 } else { 59 });
        }
        58 => {
            let _ = ((l.v33 as i64), -9223372036854775808_i64);
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = ((l.a3.wrapping_add(80_i64)), 1_i64);
            let _ = ((l.a3.wrapping_add(88_i64)), (({ let _d = ((10.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v33 as i64).wrapping_div(_d) } }).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(77);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v33 = ((l.v32 as i64) as i128);
            return Some(if ((l.v32 as i64) > ((10.0_f64).to_bits() as i64)) { 65 } else { 66 });
        }
        65 => {
            l.v33 = (0_i64 as i128);
            return Some(66);
        }
        66 => {
            return Some(54);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(73);
        }
        69 => {
            return Some(if ((l.a3.wrapping_add(80_i64)) != 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(52);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v32 = (0_i64 as i128);
            return Some(64);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v34 = ((l.a3.wrapping_add(616_i64)) as f64);
            return Some(if (0_i64 != 0_i64) { 78 } else { 82 });
        }
        78 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.srcf = ((l.v34 as i64) as f64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            l.v34 = ((l.srcf as i64) as f64);
            l.v35 = (0_i64 as i128);
            l.v36 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.srcf as i64) < ((0.0_f64).to_bits() as i64)) { 79 } else { 81 });
        }
        79 => {
            return Some(89);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb39d0_part2(l: &mut LocalsFB39D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(86);
        }
        82 => {
            l.v35 = (0_i64 as i128);
            l.v36 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v34 as i64) < ((0.0_f64).to_bits() as i64)) { 83 } else { 85 });
        }
        83 => {
            return Some(89);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v36 = ((0_i64.wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v34 as i64) <= (l.v36 as i64)) { 87 } else { 88 });
        }
        87 => {
            l.v36 = ((l.v34 as i64) as f64);
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = ((l.a3.wrapping_add(616_i64)), (l.v36 as i64));
            l.v37 = ((l.a3.wrapping_add(544_i64)) as i128);
            return Some(if (((l.v35 as i64).wrapping_add(0_i64)) == ((l.v37 as i64).wrapping_add(0_i64))) { 90 } else { 91 });
        }
        90 => {
            l.v37 = (0_i64 as i128);
            return Some(91);
        }
        91 => {
            return Some(if (((l.v35 as i64).wrapping_add(0_i64)) <= ((l.v37 as i64).wrapping_add(0_i64))) { 92 } else { 95 });
        }
        92 => {
            l.v35 = ((l.v37 as i64) as i128);
            return Some(if (((l.v37 as i64).wrapping_add(0_i64)) > ((100.0_f64).to_bits() as i64)) { 93 } else { 94 });
        }
        93 => {
            l.v35 = (0_i64 as i128);
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = (((l.v35 as i64).wrapping_add(0_i64)), (((l.v35 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if (((l.v35 as i64).wrapping_add(0_i64)) != 0_i64) { 96 } else { 99 });
        }
        96 => {
            l.srce = (((l.v35 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v38 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((l.v35 as i64).wrapping_add(0_i64))]));
            l.v35 = ((l.v38 as i64) as i128);
            return Some(if (((l.srce as i64).wrapping_sub(((l.v38 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 97 } else { 98 });
        }
        97 => {
            let _ = (((l.v38 as i64).wrapping_add(0_i64)), (((l.v38 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v35 = ((l.v38 as i64) as i128);
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v139 = ((l.v13 as i64) as u64);
            let _ = (((l.v35 as i64).wrapping_add(0_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v35 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            let _ = ((l.v39 as i64), ((!(_mm_cmpeq_sd(&[(l.v35 as i64), 0_i64]).wrapping_add(0_i64))) & ((l.v35 as i64).wrapping_add(0_i64))));
            let _ = ((l.a3.wrapping_add(544_i64)), (l.v39 as i64));
            l.v40 = ((l.a3.wrapping_add(536_i64)) as f64);
            return Some(if ((l.v40 as i64) != ((0.0_f64).to_bits() as i64)) { 100 } else { 105 });
        }
        100 => {
            let _ = ((l.a3.wrapping_add(979_i64)), 1_i64);
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v41 = ((l.a3.wrapping_add(994_i64)) as u8);
            return Some(if (((l.v41 as i64) & 1_i64) == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(109);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(107);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v11 = ((l.a3.wrapping_add(979_i64)) as u64);
            l.v41 = ((l.a3.wrapping_add(994_i64)) as u8);
            return Some(if (((l.v11 as i64) & (l.v41 as i64)) != 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = ((l.a3.wrapping_add(994_i64)), 0_i64);
            l.v41 = (0_i64 as u8);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if ((l.a3.wrapping_add(988_i64)) != 0_i64) { 110 } else { 115 });
        }
        110 => {
            l.v42 = (0_i64 as u32);
            l.v43 = (((0.0_f64).to_bits() as i64) as f64);
            l.v44 = (1_i64 as i8);
            return Some(if ((l.v40 as i64) != ((0.0_f64).to_bits() as i64)) { 111 } else { 113 });
        }
        111 => {
            return Some(191);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(187);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v125 = l.v14;
            l.v45 = 0_i64;
            l.v13 = ((l.a3.wrapping_add(176_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 116 } else { 117 });
        }
        116 => {
            l.v45 = (l.a3.wrapping_add(176_i64));
            return Some(117);
        }
        117 => {
            l.v46 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 118 } else { 119 });
        }
        118 => {
            l.v46 = (l.a3.wrapping_add(168_i64));
            return Some(119);
        }
        119 => {
            return Some(if (l.v45 < 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb39d0_part3(l: &mut LocalsFB39D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_16c9a0(&[l.a1, (l.a2 as i64), l.a3]);
            return Some(121);
        }
        121 => {
            l.ptr = ((l.v39 as i64) as f64);
            l.v138 = (l.v125.wrapping_add(16_i64));
            return Some(if (l.v45 != 0_i64) { 122 } else { 139 });
        }
        122 => {
            l.v122 = ((l.v40 as i64) as f64);
            l.v47 = malloc(&[l.v45]);
            return Some(if (l.v47 != 0_i64) { 123 } else { 136 });
        }
        123 => {
            l.srcc = l.v47;
            let _ = memcpy(&[l.v47, l.v46, l.v45]);
            l.v48 = ((l.a3.wrapping_add(624_i64)) as f64);
            l.v49 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v48 as i64)])]) as i32);
            return Some(if ((l.v48 as i64) == ((0.0_f64).to_bits() as i64)) { 124 } else { 125 });
        }
        124 => {
            l.v49 = (0_i64 as i32);
            return Some(125);
        }
        125 => {
            return Some(if ((l.v13 as i64) == 0_i64) { 126 } else { 132 });
        }
        126 => {
            l.v52 = 1_i64;
            l.v13 = (0_i64 as u64);
            return Some(127);
        }
        127 => {
            l.v40 = ((l.v122 as i64) as f64);
            l.v54 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v122 as i64) != ((0.0_f64).to_bits() as i64)) { 128 } else { 130 });
        }
        128 => {
            return Some(145);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(143);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v50 = malloc(&[(l.v13 as i64)]);
            return Some(if (l.v50 != 0_i64) { 133 } else { 135 });
        }
        133 => {
            l.v51 = l.v50;
            let _ = memcpy(&[l.v50, l.srcc, (l.v13 as i64)]);
            l.v52 = l.v51;
            return Some(127);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            let _ = sub_16c973(&[1_i64, (l.v13 as i64)]);
            return Some(255);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v53 = ((l.a3.wrapping_add(624_i64)) as f64);
            l.v13 = (0_i64 as u64);
            l.v49 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v53 as i64)])]) as i32);
            return Some(if ((l.v53 as i64) == ((0.0_f64).to_bits() as i64)) { 140 } else { 141 });
        }
        140 => {
            l.v49 = (0_i64 as i32);
            return Some(141);
        }
        141 => {
            l.srcc = (0_i64.wrapping_add(1_i64));
            l.v52 = 1_i64;
            l.v54 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v40 as i64) == ((0.0_f64).to_bits() as i64)) { 142 } else { 144 });
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v40 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v55 = (0_i64 as i8);
            return Some(if ((l.v11 as i64) != 0_i64) { 146 } else { 147 });
        }
        146 => {
            l.v55 = ((l.a3.wrapping_add(986_i64)) as i8);
            return Some(147);
        }
        147 => {
            l.v56 = (l.a3.wrapping_add(552_i64));
            return Some(if (l.v56 >= 0_i64) { 148 } else { 149 });
        }
        148 => {
            l.v54 = ((l.a3.wrapping_add(552_i64)) as f64);
            return Some(149);
        }
        149 => {
            return Some(if ((((l.v56 & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) >= 1023_i64) { 150 } else { 151 });
        }
        150 => {
            l.v54 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(151);
        }
        151 => {
            l.v57 = ((((0.5_f64).to_bits() as i64).wrapping_mul((l.a9 as i64))) as f64);
            l.v58 = (_mm_unpacklo_pd(&[(l.v141 as i64), (l.v142 as i64)]) as i128);
            return Some(if ((l.v56.wrapping_sub(1_i64)) >= 4503599627370495_i64) { 152 } else { 153 });
        }
        152 => {
            l.v56 = (l.v54 as i64);
            return Some(153);
        }
        153 => {
            l.v59 = (_mm_mul_pd(&[(l.v58 as i64), 0_i64]) as i128);
            l.v60 = (((l.a5 as i64).wrapping_add((l.v57 as i64))) as f64);
            l.v112 = ((l.a3.wrapping_add(990_i64)) as i8);
            l.v114 = ((l.a3.wrapping_add(991_i64)) as i8);
            l.v61 = ((l.a3.wrapping_add(981_i64)) as i8);
            l.v62 = ((l.a3.wrapping_add(982_i64)) as i8);
            l.v111 = ((l.a3.wrapping_add(983_i64)) as i8);
            l.v63 = ((l.a3.wrapping_add(984_i64)) as i8);
            l.v64 = ((l.a3.wrapping_add(985_i64)) as i8);
            l.v113 = ((l.a3.wrapping_add(987_i64)) as i8);
            l.v65 = (1_i64 != 0_i64);
            return Some(if ((l.a3.wrapping_add(978_i64)) == 0_i64) { 154 } else { 166 });
        }
        154 => {
            l.v134 = (((l.a5 as i64).wrapping_add((l.v57 as i64))) as f64);
            l.v143 = ((l.v59 as i64) as i128);
            l.v107 = ((l.v64 as i64) as i8);
            l.v108 = ((l.v62 as i64) as i8);
            l.v109 = ((l.v61 as i64) as i8);
            l.v110 = ((l.v63 as i64) as i8);
            l.v135 = l.v56;
            l.v136 = l.v52;
            l.v127 = ((l.v55 as i64) as i8);
            l.v137 = ((l.v49 as i64) as i32);
            l.v123 = ((l.v40 as i64) as f64);
            let _ = sub_30bae0(&[0_i64, l.srcc, (l.v13 as i64), (l.v54 as i64)]);
            l.v66 = l.s2;
            return Some(if ((l.v200 as i64) >= 5_i64) { 155 } else { 160 });
        }
        155 => {
            l.v65 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 == 0_i64) { 156 } else { 159 });
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v41 = ((l.a3.wrapping_add(994_i64)) as u8);
            l.v40 = ((l.v123 as i64) as f64);
            l.v49 = ((l.v137 as i64) as i32);
            l.v55 = ((l.v127 as i64) as i8);
            l.v52 = l.v136;
            l.v56 = l.v135;
            l.v63 = ((l.v110 as i64) as i8);
            l.v61 = ((l.v109 as i64) as i8);
            l.v62 = ((l.v108 as i64) as i8);
            l.v64 = ((l.v107 as i64) as i8);
            l.v57 = ((((0.5_f64).to_bits() as i64).wrapping_mul((l.a9 as i64))) as f64);
            l.v59 = ((l.v143 as i64) as i128);
            l.v60 = ((l.v134 as i64) as f64);
            return Some(167);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(164);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb39d0_part4(l: &mut LocalsFB39D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v65 = (0_i64 != 0_i64);
            return Some(if (0_i64 == 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(157);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            let _ = free(&[l.v66]);
            return Some(157);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v67 = (fmax(&[(l.a3.wrapping_add(528_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v68 = (fmin(&[fmax(&[(l.a3.wrapping_add(104_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            return Some(if ((l.a3.wrapping_add(104_i64)) == ((0.0_f64).to_bits() as i64)) { 168 } else { 169 });
        }
        168 => {
            l.v68 = (0_i64 as i32);
            return Some(169);
        }
        169 => {
            return Some(if ((l.a3.wrapping_add(96_i64)) == 0_i64) { 170 } else { 171 });
        }
        170 => {
            l.v68 = (0_i64 as i32);
            return Some(171);
        }
        171 => {
            l.v69 = ((l.a3.wrapping_add(989_i64)) as i8);
            l.v146 = l.v138;
            l.v147 = ((l.a4 as i64) as f64);
            l.v148 = ((l.v60 as i64) as f64);
            l.v149 = ((l.a6 as i64) as f64);
            l.v150 = ((l.v59 as i64) as i128);
            l.v151 = ((l.v57 as i64) as f64);
            let _ = ((l.v144.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(19_i64)), (l.v13 as i64));
            let _ = ((l.v144.wrapping_add(20_i64)), l.v52);
            let _ = ((l.v144.wrapping_add(21_i64)), (l.v13 as i64));
            let _ = ((l.v144.wrapping_add(8_i64)), 0_i64);
            l.v168 = (0_i64 as i32);
            l.v169 = ((l.v111 as i64) as i8);
            l.v162 = ((l.v49 as i64) as i32);
            l.v170 = (0_i64 as i8);
            l.v152 = 0_i64;
            l.v171 = (0_i64 as i8);
            l.v172 = ((l.v112 as i64) as i8);
            l.v173 = (0_i64 != 0_i64);
            l.v153 = ((l.v67 as i64) as f64);
            l.v154 = ((l.v40 as i64) as f64);
            l.v174 = ((l.v11 as i64) as i8);
            l.v175 = ((l.v65 as i64) != 0_i64);
            let _ = ((l.v144.wrapping_add(13_i64)), 0_i64);
            let _ = ((l.v144.wrapping_add(15_i64)), 0_i64);
            l.v163 = (0_i64 as i32);
            l.v176 = (0_i64 as i16);
            l.v177 = (0_i64 as i8);
            l.v178 = ((l.v69 as i64) as i8);
            l.v179 = (0_i64 as i8);
            let _ = ((l.v144.wrapping_add(22_i64)), -1_i64);
            l.v180 = ((l.v114 as i64) as i8);
            l.v155 = (0_i64 as i128);
            l.v156 = l.v56;
            l.v181 = ((l.v113 as i64) as i8);
            l.v164 = ((l.v68 as i64) as i32);
            l.v182 = (0_i64 as i16);
            l.v183 = ((l.v61 as i64) as i8);
            l.v184 = ((l.v62 as i64) as i8);
            l.v185 = ((l.v64 as i64) as i8);
            l.v157 = (0_i64 as i128);
            l.v145 = (0_i64 as i32);
            l.v186 = (0_i64 as i32);
            l.v187 = (0_i64 as i16);
            let _ = ((l.v144.wrapping_add(25_i64)), -1_i64);
            l.v188 = (0_i64 as i8);
            l.v158 = (0_i64 as i128);
            l.v197 = (-1_i64 as i8);
            let _ = ((l.v144.wrapping_add(17_i64)), 0_i64);
            l.v165 = (0_i64 as i128);
            l.v166 = (0_i64 as i32);
            l.v189 = (0_i64 as i32);
            l.v190 = (0_i64 as i16);
            l.v191 = ((l.v55 as i64) as i8);
            l.v159 = ((l.ptr as i64) as f64);
            l.v160 = (0_i64 as i128);
            let _ = ((l.v144.wrapping_add(28_i64)), -1_i64);
            l.v167 = (0_i64 as i32);
            l.v192 = (0_i64 as i128);
            let _ = ((l.v144.wrapping_add(31_i64)), -1_i64);
            l.v193 = (0_i64 as i16);
            l.v194 = ((l.v41 as i64) as u8);
            l.v195 = ((l.v63 as i64) as i8);
            l.v161 = (0_i64 as i128);
            let _ = ((l.v144.wrapping_add(34_i64)), -1_i64);
            l.v196 = (131072_i64 as i32);
            return Some(if ((l.v13 as i64) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = free(&[l.srcc]);
            return Some(173);
        }
        173 => {
            l.v70 = (1_i64 != 0_i64);
            l.v14 = l.v125;
            return Some(if (((l.a3.wrapping_add(560_i64)) == ((0.0_f64).to_bits() as i64)) && (((l.a3.wrapping_add(568_i64)) == ((0.0_f64).to_bits() as i64)) && ((l.a3.wrapping_add(576_i64)) == ((0.0_f64).to_bits() as i64)))) { 174 } else { 183 });
        }
        174 => {
            l.v70 = (0_i64 != 0_i64);
            l.v71 = 1_i64;
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 175 } else { 176 });
        }
        175 => {
            l.v71 = (l.a3.wrapping_add(168_i64));
            return Some(176);
        }
        176 => {
            l.v72 = (l.a3.wrapping_add(176_i64));
            return Some(if ((l.a3.wrapping_add(160_i64)) == -1_i64) { 177 } else { 178 });
        }
        177 => {
            l.v72 = 0_i64;
            return Some(178);
        }
        178 => {
            let _ = sub_30bae0(&[0_i64, l.v71, l.v72, ((0.0_f64).to_bits() as i64)]);
            l.v73 = l.s2;
            return Some(if ((l.v200 as i64) >= 5_i64) { 179 } else { 180 });
        }
        179 => {
            l.v70 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(180);
        }
        180 => {
            return Some(if (0_i64 != 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = free(&[l.v73]);
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v173 = ((l.v70 as i64) != 0_i64);
            l.v177 = (0_i64 as i8);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v125.wrapping_add(1072_i64))]); 0_i64 });
            let _ = sub_fb4c00(&[0_i64, l.v144]);
            l.v74 = (l.v125.wrapping_add(16_i64));
            return Some(if (l.v74 == l.v125) { 184 } else { 185 });
        }
        184 => {
            let _ = sub_1c96c0(&[l.v125]);
            return Some(185);
        }
        185 => {
            let _ = memcpy(&[((l.v125.wrapping_add(8_i64)).wrapping_add((792_i64.wrapping_mul(l.v74)))), 0_i64, 792_i64]);
            l.v75 = (l.v74.wrapping_add(1_i64));
            let _ = ((l.v125.wrapping_add(16_i64)), l.v75);
            let _ = sub_fb5830(&[l.v125, l.a3, (l.v75.wrapping_sub(1_i64))]);
            l.v40 = ((l.a3.wrapping_add(536_i64)) as f64);
            l.v11 = ((((((l.v11 as i64) >> 8) << 8) | (((l.a3.wrapping_add(979_i64)) as u8) as i64))) as u64);
            l.v42 = (1_i64 as u32);
            l.v43 = (((0.0_f64).to_bits() as i64) as f64);
            l.v44 = (1_i64 as i8);
            return Some(if ((l.v40 as i64) == ((0.0_f64).to_bits() as i64)) { 186 } else { 190 });
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 188 } else { 189 });
        }
        188 => {
            l.v76 = ((l.a3.wrapping_add(104_i64)) as f64);
            l.v39 = (((0.0_f64).to_bits() as i64) as f64);
            l.v77 = ((if ((l.v76 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v43 = (fmin(&[fmax(&[(l.v76 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as f64);
            l.v44 = (((l.a3.wrapping_add(96_i64)) & (if (((l.v77 as i64) != 0_i64) && ((l.v43 as i64) != 0_i64)) { 1_i64 } else { 0_i64 })) as i8);
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(if (((l.v14.wrapping_add(1076_i64)) != 1_i64) || ((l.a3.wrapping_add(990_i64)) != 0_i64)) { 192 } else { 194 });
        }
        192 => {
            return Some(260);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v124 = ((l.v42 as i64) as u32);
            let _ = sub_fb5950(&[l.v201, l.a3]);
            l.v79 = 0_i64;
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 195 } else { 196 });
        }
        195 => {
            l.v79 = (l.a3.wrapping_add(176_i64));
            return Some(196);
        }
        196 => {
            l.v80 = 1_i64;
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 197 } else { 198 });
        }
        197 => {
            l.v80 = (l.a3.wrapping_add(168_i64));
            return Some(198);
        }
        198 => {
            l.v81 = (1_i64 as i8);
            l.v126 = l.v14;
            return Some(if ((l.a3.wrapping_add(993_i64)) == 0_i64) { 199 } else { 213 });
        }
        199 => {
            let _ = sub_30bae0(&[0_i64, l.v80, l.v79, (l.v78 as i64)]);
            l.ptra = l.s2;
            return Some(if ((l.v200 as i64) >= 5_i64) { 200 } else { 204 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb39d0_part5(l: &mut LocalsFB39D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v82 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 == 0_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(206);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(211);
        }
        204 => {
            l.v82 = (0_i64 != 0_i64);
            return Some(if (0_i64 == 0_i64) { 205 } else { 210 });
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(if (!((l.v82 as i64) != 0_i64)) { 207 } else { 208 });
        }
        207 => {
            let _ = (((l.v83 as i64).wrapping_add(0_i64)), (l.a3.wrapping_add(520_i64)));
            l.v78 = ((_mm_cmpneq_sd(&[0_i64, (l.v83 as i64)]).wrapping_add(0_i64)) as f64);
            l.v81 = (((((l.v78 as i64) as u8) as i64) & 1_i64) as i8);
            return Some(208);
        }
        208 => {
            return Some(214);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            let _ = free(&[l.ptra]);
            return Some(206);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v209 = ((l.v81 as i64) as i8);
            let _ = sub_30bae0(&[0_i64, l.v80, l.v79, (l.v78 as i64)]);
            l.v88 = l.s2;
            return Some(if ((l.v200 as i64) < 5_i64) { 215 } else { 220 });
        }
        215 => {
            l.v89 = (0_i64 != 0_i64);
            return Some(if (0_i64 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(224);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(222);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v89 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 != 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(222);
        }
        222 => {
            let _ = free(&[l.v88]);
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(if ((l.v89 as i64) != 0_i64) { 225 } else { 229 });
        }
        225 => {
            l.v215 = ((if ((l.a3.wrapping_add(520_i64)) == ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v81 as i64) != 0_i64) { 226 } else { 227 });
        }
        226 => {
            l.v90 = 4581421828931458171_i64;
            return Some(228);
        }
        227 => {
            l.v90 = 0_i64;
            return Some(228);
        }
        228 => {
            l.v208 = l.v90;
            return Some(229);
        }
        229 => {
            return Some(if ((l.a3.wrapping_add(144_i64)) == 1_i64) { 230 } else { 239 });
        }
        230 => {
            l.v91 = ((l.a3.wrapping_add(152_i64)) as f64);
            return Some(if ((l.v91 as i64) != ((0.0_f64).to_bits() as i64)) { 231 } else { 238 });
        }
        231 => {
            l.v92 = (sub_1fa2550(&[(l.v91 as i64)]) as f64);
            l.v93 = 0_i64;
            return Some(if ((l.v92 as i64) == ((0.0_f64).to_bits() as i64)) { 232 } else { 233 });
        }
        232 => {
            l.v92 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(233);
        }
        233 => {
            return Some(if ((l.v92 as i64) >= ((0.0_f64).to_bits() as i64)) { 234 } else { 237 });
        }
        234 => {
            l.v93 = (l.v92 as i64);
            return Some(if ((l.v92 as i64) > ((2.0_f64).to_bits() as i64)) { 235 } else { 236 });
        }
        235 => {
            l.v93 = 4611686018427387904_i64;
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v202 = 1_i64;
            l.v203 = l.v93;
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v212 = (1_i64 as i8);
            l.v210 = (1_i64 as i8);
            return Some(if ((l.a3.wrapping_add(128_i64)) != 0_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0xfb39d0 | source=crates/kr-sim/src/world/manager.rs:624 | blocks=240..262
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb39d0_part6(l: &mut LocalsFB39D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f99ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v94 = (l.a3.wrapping_add(136_i64));
            return Some(242);
        }
        241 => {
            l.v94 = 4607182418800017408_i64;
            return Some(242);
        }
        242 => {
            l.v204 = 1_i64;
            l.v205 = l.v94;
            l.v211 = ((if ((l.a3.wrapping_add(520_i64)) == ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v95 = ((l.a3.wrapping_add(632_i64)) as f64);
            l.v214 = ((l.v44 as i64) as i8);
            let _ = (0_i64, (if ((l.v95 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            l.v207 = ((l.v95 as i64) as f64);
            l.v213 = (((l.v213 as i64) | (l.a3.wrapping_add(980_i64))) as i8);
            l.v96 = (l.v126.wrapping_add(101_i64));
            return Some(if (l.v96 == (l.v126.wrapping_add(99_i64))) { 243 } else { 244 });
        }
        243 => {
            let _ = sub_1c9730(&[(l.v126.wrapping_add(99_i64)), (l.v95 as i64), ((0.0_f64).to_bits() as i64), (l.v84 as i64), (l.v85 as i64), (l.v86 as i64), (l.v87 as i64)]);
            return Some(244);
        }
        244 => {
            l.v97 = (l.v126.wrapping_add(100_i64));
            l.v98 = (1320_i64.wrapping_mul(l.v96));
            let _ = memcpy(&[(l.v97.wrapping_add((1320_i64.wrapping_mul(l.v96)))), l.v201, 1192_i64]);
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1192_i64)))), 2_i64);
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1200_i64)))), (l.a4 as i64));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1208_i64)))), (l.a5 as i64));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1216_i64)))), (l.a6 as i64));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1224_i64)))), ((l.v141 as i64).wrapping_add(0_i64)));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1232_i64)))), (l.a9 as i64));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1240_i64)))), ((l.v142 as i64).wrapping_add(0_i64)));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1252_i64)))), (((((l.v139 as i64) as u64) >> 32) as u16) as i64));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1248_i64)))), (l.v139 as i64));
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1288_i64)))), 0_i64);
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1296_i64)))), 0_i64);
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v97.wrapping_add((l.v98.wrapping_add(1312_i64)))), 1_i64);
            l.v11 = ((l.v96.wrapping_add(1_i64)) as u64);
            let _ = ((l.v126.wrapping_add(101_i64)), (l.v11 as i64));
            l.v43 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.a3.wrapping_add(536_i64)) == ((0.0_f64).to_bits() as i64)) && ((l.a3.wrapping_add(979_i64)) == 0_i64)) { 245 } else { 256 });
        }
        245 => {
            l.v42 = ((l.v124 as i64) as u32);
            return Some(if ((l.a3.wrapping_add(980_i64)) == 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(260);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v99 = (((l.v11 as i64).wrapping_sub(1_i64)) as u32);
            l.v100 = ((l.v126.wrapping_add(2_i64)) as u64);
            l.v101 = (((l.v100 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v100 as i64) > (l.v101 as i64)) { 250 } else { 251 });
        }
        250 => {
            l.v102 = (l.v126.wrapping_add(1_i64));
            l.v103 = (792_i64.wrapping_mul((l.v101 as i64)));
            let _ = ((l.v102.wrapping_add((l.v103.wrapping_add(224_i64)))), 1_i64);
            let _ = ((l.v102.wrapping_add((l.v103.wrapping_add(228_i64)))), (l.v99 as i64));
            return Some(251);
        }
        251 => {
            l.v104 = (l.v99 as i64);
            return Some(if ((l.v11 as i64) > (l.v99 as i64)) { 252 } else { 254 });
        }
        252 => {
            l.v105 = (1320_i64.wrapping_mul((l.v99 as i64)));
            let _ = ((l.v97.wrapping_add((l.v105.wrapping_add(1288_i64)))), 1_i64);
            let _ = ((l.v97.wrapping_add((l.v105.wrapping_add(1292_i64)))), (l.v101 as i64));
            let _ = ((l.v97.wrapping_add((l.v105.wrapping_add(1313_i64)))), 1_i64);
            return Some(260);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            let _ = sub_172658(&[l.v104, (l.v11 as i64), 0_i64]);
            return Some(256);
        }
        256 => {
            l.v42 = ((l.v124 as i64) as u32);
            return Some(if (((l.a3.wrapping_add(988_i64)) != 1_i64) || ((l.a3.wrapping_add(980_i64)) != 0_i64)) { 257 } else { 259 });
        }
        257 => {
            return Some(249);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = sub_f99ed0(&[l.a3, (l.v43 as i64), (l.v39 as i64), ((l.v35 as i64).wrapping_add(0_i64)), (l.v40 as i64), ((l.a8 as i64).wrapping_add(0_i64)), (l.a9 as i64), (l.a10 as i64), (l.a11 as i64)]);
            l._ret = (l.v42 as i64);
            return None;
        }
        261 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfb39d0 | size=4642B | source=crates/kr-sim/src/world/manager.rs:624
// attributed_module=kr_sim::world::manager | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/manager.rs:624 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fb39d0(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: i128, mut a8: i128, mut a9: f64, mut a10: f64, mut a11: f64) -> i64 {
    let mut l = LocalsFB39D0 {
        a1,
        a10,
        a11,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        ptr: 0.0_f64,
        ptra: 0_i64,
        s2: 0_i64,
        src: 0_i64,
        srca: 0_i64,
        srcb: 0_i64,
        srcc: 0_i64,
        srcd: 0.0_f64,
        srce: 0.0_f64,
        srcf: 0.0_f64,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v107: 0_i8,
        v108: 0_i8,
        v109: 0_i8,
        v11: 0_u64,
        v110: 0_i8,
        v111: 0_i8,
        v112: 0_i8,
        v113: 0_i8,
        v114: 0_i8,
        v122: 0.0_f64,
        v123: 0.0_f64,
        v124: 0_u32,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i8,
        v13: 0_u64,
        v134: 0.0_f64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i32,
        v138: 0_i64,
        v139: 0_u64,
        v14: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_i32,
        v146: 0_i64,
        v147: 0.0_f64,
        v148: 0.0_f64,
        v149: 0.0_f64,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0.0_f64,
        v152: 0_i64,
        v153: 0.0_f64,
        v154: 0.0_f64,
        v155: 0_i128,
        v156: 0_i64,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0.0_f64,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i32,
        v163: 0_i32,
        v164: 0_i32,
        v165: 0_i128,
        v166: 0_i32,
        v167: 0_i32,
        v168: 0_i32,
        v169: 0_i8,
        v17: 0_i64,
        v170: 0_i8,
        v171: 0_i8,
        v172: 0_i8,
        v173: false,
        v174: 0_i8,
        v175: false,
        v176: 0_i16,
        v177: 0_i8,
        v178: 0_i8,
        v179: 0_i8,
        v18: 0.0_f64,
        v180: 0_i8,
        v181: 0_i8,
        v182: 0_i16,
        v183: 0_i8,
        v184: 0_i8,
        v185: 0_i8,
        v186: 0_i32,
        v187: 0_i16,
        v188: 0_i8,
        v189: 0_i32,
        v19: 0.0_f64,
        v190: 0_i16,
        v191: 0_i8,
        v192: 0_i128,
        v193: 0_i16,
        v194: 0_u8,
        v195: 0_i8,
        v196: 0_i32,
        v197: 0_i8,
        v20: 0.0_f64,
        v200: 0_u64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v207: 0.0_f64,
        v208: 0_i64,
        v209: 0_i8,
        v21: 0.0_f64,
        v210: 0_i8,
        v211: false,
        v212: 0_i8,
        v213: 0_i8,
        v214: 0_i8,
        v215: false,
        v22: 0.0_f64,
        v23: 0_i128,
        v24: 0.0_f64,
        v25: 0_i128,
        v26: 0.0_f64,
        v27: 0_i64,
        v28: 0.0_f64,
        v29: 0_i128,
        v30: 0_i64,
        v31: 0.0_f64,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0.0_f64,
        v35: 0_i128,
        v36: 0.0_f64,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0.0_f64,
        v40: 0.0_f64,
        v41: 0_u8,
        v42: 0_u32,
        v43: 0.0_f64,
        v44: 0_i8,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_i32,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0_i8,
        v56: 0_i64,
        v57: 0.0_f64,
        v58: 0_i128,
        v59: 0_i128,
        v60: 0.0_f64,
        v61: 0_i8,
        v62: 0_i8,
        v63: 0_i8,
        v64: 0_i8,
        v65: false,
        v66: 0_i64,
        v67: 0.0_f64,
        v68: 0_i32,
        v69: 0_i8,
        v70: false,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0.0_f64,
        v77: false,
        v78: 0.0_f64,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0_i8,
        v82: false,
        v83: 0_i128,
        v84: 0.0_f64,
        v85: 0.0_f64,
        v86: 0.0_f64,
        v87: 0.0_f64,
        v88: 0_i64,
        v89: false,
        v90: 0_i64,
        v91: 0.0_f64,
        v92: 0.0_f64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0.0_f64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_u32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fb39d0_part0(&mut l, _pc),
            1 => sub_fb39d0_part1(&mut l, _pc),
            2 => sub_fb39d0_part2(&mut l, _pc),
            3 => sub_fb39d0_part3(&mut l, _pc),
            4 => sub_fb39d0_part4(&mut l, _pc),
            5 => sub_fb39d0_part5(&mut l, _pc),
            6 => sub_fb39d0_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xf9a0f0 | size=3500B | source=crates/kr-sim/src/world/manager.rs:779
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f9a0f0(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: u32 = 0_u32;
    let mut v23: f64 = 0.0_f64;
    let mut v24: u64 = 0_u64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: u64 = 0_u64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: f64 = 0.0_f64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: u64 = 0_u64;
    let mut v43: u64 = 0_u64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v58: f64 = 0.0_f64;
    let mut v61: i64 = 0_i64;
    let mut v62: i32 = 0_i32;
    let mut v63: i64 = 0_i64;
    let mut v64: f64 = 0.0_f64;
    let mut v65: f64 = 0.0_f64;
    let mut v66: f64 = 0.0_f64;
    let mut v67: f64 = 0.0_f64;
    let mut v68: f64 = 0.0_f64;
    let mut v69: f64 = 0.0_f64;
    let mut v70: f64 = 0.0_f64;
    let mut v71: i128 = 0_i128;
    let mut v72: i64 = 0_i64;
    let mut v73: i64 = 0_i64;
    let mut v74: i128 = 0_i128;
    let mut v75: i64 = 0_i64;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i64 = 0_i64;
    let mut v79: i128 = 0_i128;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i32 = 0_i32;
    let mut v83: i8 = 0_i8;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i32 = 0_i32;
    let mut v87: i8 = 0_i8;
    let mut v88: i64 = 0_i64;
    let mut v89: i128 = 0_i128;
    let mut v9: u64 = 0_u64;
    let mut v90: i32 = 0_i32;
    let mut v91: i8 = 0_i8;
    let mut v92: i32 = 0_i32;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1abc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v12 = (a1.wrapping_add(16_i64));
                v13 = malloc(&[6_i64]);
                _pc = if (v13 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_16c973(&[1_i64, 6_i64]);
                _pc = 31;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = ((v13.wrapping_add(2_i64)), 12383_i64);
                let _ = (v13, 1819042167_i64);
                v14 = (((a4 as i64).wrapping_add((a7 as i64))) as f64);
                v63 = v12;
                v64 = ((a3 as i64) as f64);
                v65 = (((a4 as i64).wrapping_add((a7 as i64))) as f64);
                v66 = ((a5 as i64) as f64);
                v67 = ((a6 as i64) as f64);
                v68 = ((a8 as i64) as f64);
                v69 = ((a7 as i64) as f64);
                let _ = ((v61.wrapping_add(6_i64)), 0_i64);
                v83 = (0_i64 as i8);
                let _ = ((v61.wrapping_add(19_i64)), 6_i64);
                let _ = ((v61.wrapping_add(20_i64)), v13);
                let _ = ((v61.wrapping_add(21_i64)), 6_i64);
                let _ = ((v61.wrapping_add(8_i64)), 0_i64);
                let _ = memset(&[v84, 0_i64, 7_i64]);
                let _ = ((v84.wrapping_add(7_i64)), 1_i64);
                let _ = ((v61.wrapping_add(13_i64)), 0_i64);
                let _ = ((v61.wrapping_add(15_i64)), 0_i64);
                v71 = (0_i64 as i128);
                v72 = 0_i64;
                let _ = memset(&[(v84.wrapping_add(8_i64)), 0_i64, 8_i64]);
                let _ = ((v61.wrapping_add(22_i64)), -1_i64);
                v73 = 4619567317775286272_i64;
                v80 = (0_i64 as i128);
                v62 = (0_i64 as i32);
                v74 = (0_i64 as i128);
                v75 = 0_i64;
                v85 = 0_i64;
                v86 = (0_i64 as i32);
                let _ = ((v61.wrapping_add(25_i64)), -1_i64);
                v87 = (0_i64 as i8);
                v76 = (0_i64 as i128);
                let _ = ((v61.wrapping_add(17_i64)), 0_i64);
                v81 = (0_i64 as i128);
                v77 = (0_i64 as i128);
                v78 = 0_i64;
                let _ = memset(&[v88, 0_i64, 0_i64]);
                let _ = ((v61.wrapping_add(28_i64)), -1_i64);
                v82 = (0_i64 as i32);
                v89 = (0_i64 as i128);
                let _ = ((v61.wrapping_add(31_i64)), -1_i64);
                v79 = (0_i64 as i128);
                v90 = (0_i64 as i32);
                v91 = (0_i64 as i8);
                let _ = ((v61.wrapping_add(34_i64)), -1_i64);
                v92 = (-16777216_i64 as i32);
                _pc = if (a2 != 0_i64) { 4 } else { 5 };
            }
            4 => {
                v15 = (a2.wrapping_add(8_i64));
                v16 = (a2.wrapping_add(16_i64));
                v17 = (a2.wrapping_add(24_i64));
                _pc = 6;
            }
            5 => {
                v15 = 0_i64;
                v16 = 0_i64;
                v17 = 0_i64;
                _pc = 6;
            }
            6 => {
                v18 = ((a9 as i64) as f64);
                v52 = v17;
                v54 = v16;
                v50 = v15;
                let _ = ((v61.wrapping_add(0_i64)), 1_i64);
                let _ = ((v61.wrapping_add(1_i64)), v15);
                let _ = ((v61.wrapping_add(2_i64)), 1_i64);
                let _ = ((v61.wrapping_add(3_i64)), v16);
                let _ = ((v61.wrapping_add(4_i64)), 1_i64);
                let _ = ((v61.wrapping_add(5_i64)), v17);
                let _ = ((((((v89 as i64) as u64) >> 16) as u8) as i64), 1_i64);
                v58 = ((v14 as i64) as f64);
                _pc = if ((v18 as i64) == ((0.0_f64).to_bits() as i64)) { 7 } else { 8 };
            }
            7 => {
                v18 = (((1.0_f64).to_bits() as i64) as f64);
                _pc = 8;
            }
            8 => {
                v70 = ((v18 as i64) as f64);
                let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(1072_i64))]); 0_i64 });
                let _ = sub_fb4c00(&[src, v61]);
                v19 = (a1.wrapping_add(16_i64));
                _pc = if (v19 == a1) { 9 } else { 10 };
            }
            9 => {
                let _ = sub_1c96c0(&[a1]);
                _pc = 10;
            }
            10 => {
                let _ = memcpy(&[((a1.wrapping_add(8_i64)).wrapping_add((792_i64.wrapping_mul(v19)))), src, 792_i64]);
                v20 = (v19.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(16_i64)), v20);
                _pc = if ((a1.wrapping_add(1076_i64)) != 0_i64) { 11 } else { 33 };
            }
            11 => {
                v21 = malloc(&[11_i64]);
                _pc = if (v21 != 0_i64) { 12 } else { 30 };
            }
            12 => {
                v22 = ((v20.wrapping_sub(1_i64)) as u32);
                let _ = qmemcpy(&[v21, ("weaponbox_0".as_ptr() as i64), 11_i64]);
                v23 = (((v58 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
                v24 = ((a1.wrapping_add(808_i64)) as u64);
                v25 = ((a3 as i64) as f64);
                v26 = v50;
                v27 = v54;
                v28 = v52;
                _pc = if ((v24 as i64) == (a1.wrapping_add(792_i64))) { 13 } else { 14 };
            }
            13 => {
                v47 = v21;
                let _ = sub_1c9730(&[(a1.wrapping_add(792_i64))]);
                v23 = (((v58 as i64).wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
                v28 = v52;
                v27 = v54;
                v26 = v50;
                v25 = ((a3 as i64) as f64);
                v21 = v47;
                _pc = 14;
            }
            14 => {
                v29 = (a1.wrapping_add(800_i64));
                v30 = (1320_i64.wrapping_mul((v24 as i64)));
                let _ = ((v29.wrapping_add(v30)), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(32_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(48_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(80_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(96_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(112_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(128_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(160_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(176_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(192_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(208_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(224_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(240_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(256_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(272_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(288_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(304_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(320_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(336_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(352_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(368_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(400_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(416_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(432_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(448_i64)))), 1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(456_i64)))), 4611686018427387904_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(464_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(480_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(496_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(512_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(528_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(544_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(560_i64)))), 11_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(568_i64)))), v21);
                let _ = ((v29.wrapping_add((v30.wrapping_add(576_i64)))), 11_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(584_i64)))), -1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(608_i64)))), -1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(632_i64)))), -1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(776_i64)))), -1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(848_i64)))), -1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(872_i64)))), -1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(896_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(904_i64)))), 72057589742960641_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(912_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(920_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(928_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(936_i64)))), -1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(968_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(984_i64)))), 4607182418800017408_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1120_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1104_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1088_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1072_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1056_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1040_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1024_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1008_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(992_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1136_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1144_i64)))), 4294967295_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1152_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1154_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1158_i64)))), 1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1159_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1163_i64)))), 1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1164_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1180_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1181_i64)))), 2_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1192_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1224_i64)))), (v25 as i64));
                let _ = ((v29.wrapping_add((v30.wrapping_add(1232_i64)))), (v23 as i64));
                let _ = ((v29.wrapping_add((v30.wrapping_add(1240_i64)))), (a5 as i64));
                let _ = ((v29.wrapping_add((v30.wrapping_add(1248_i64)))), v26);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1256_i64)))), v27);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1264_i64)))), v28);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1272_i64)))), 4617315517961601024_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1280_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1288_i64)))), 1_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1292_i64)))), (v22 as i64));
                let _ = ((v29.wrapping_add((v30.wrapping_add(1296_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1304_i64)))), 0_i64);
                let _ = ((v29.wrapping_add((v30.wrapping_add(1312_i64)))), 1793_i64);
                v9 = (((v24 as i64).wrapping_add(1_i64)) as u64);
                let _ = ((a1.wrapping_add(808_i64)), ((v24 as i64).wrapping_add(1_i64)));
                v31 = (v24 as i64);
                _pc = if (((v24 as i64).wrapping_add(1_i64)) > (v24 as i64)) { 15 } else { 28 };
            }
            15 => {
                v56 = v12;
                v32 = (a1.wrapping_add(800_i64));
                let _ = ((v32.wrapping_add(((1320_i64.wrapping_mul((v24 as i64))).wrapping_add(1312_i64)))), 0_i64);
                v33 = ((a1.wrapping_add(16_i64)) as u64);
                _pc = if ((v33 as i64) <= (v22 as i64)) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_172658(&[(v22 as i64), (v33 as i64), 0_i64]);
                _pc = 17;
            }
            17 => {
                v34 = (a1.wrapping_add(8_i64));
                v35 = (792_i64.wrapping_mul((v22 as i64)));
                let _ = ((v34.wrapping_add((v35.wrapping_add(224_i64)))), 1_i64);
                let _ = ((v34.wrapping_add((v35.wrapping_add(228_i64)))), (v24 as i64));
                v36 = malloc(&[15_i64]);
                _pc = if (v36 != 0_i64) { 18 } else { 26 };
            }
            18 => {
                let _ = qmemcpy(&[v36, ("mysterybox_beam".as_ptr() as i64), 15_i64]);
                v37 = ((v58 as i64) as f64);
                v38 = v50;
                v39 = v54;
                v40 = v52;
                _pc = if ((v9 as i64) == (a1.wrapping_add(792_i64))) { 19 } else { 20 };
            }
            19 => {
                v48 = v36;
                let _ = sub_1c9730(&[(a1.wrapping_add(792_i64))]);
                v40 = v52;
                v39 = v54;
                v38 = v50;
                v37 = ((v58 as i64) as f64);
                v36 = v48;
                v32 = (a1.wrapping_add(800_i64));
                _pc = 20;
            }
            20 => {
                v41 = (1320_i64.wrapping_mul((v9 as i64)));
                let _ = ((v32.wrapping_add(v41)), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(32_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(48_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(80_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(96_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(112_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(128_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(160_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(176_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(192_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(208_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(224_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(240_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(256_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(272_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(288_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(304_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(320_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(336_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(352_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(368_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(400_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(416_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(432_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(448_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(464_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(480_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(496_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(512_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(528_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(544_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(560_i64)))), 15_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(568_i64)))), v36);
                let _ = ((v32.wrapping_add((v41.wrapping_add(576_i64)))), 15_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(584_i64)))), -1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(608_i64)))), -1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(632_i64)))), -1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(776_i64)))), -1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(848_i64)))), -1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(872_i64)))), -1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(896_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(904_i64)))), 48529939284099073_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(912_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(920_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(928_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(936_i64)))), -1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(968_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(984_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1128_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1112_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1096_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1080_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1064_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1048_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1032_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1016_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1000_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1144_i64)))), 4294967295_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1152_i64)))), 1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1154_i64)))), 16842752_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1158_i64)))), 1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1159_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1163_i64)))), 1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1164_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1179_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1183_i64)))), 513_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1192_i64)))), 1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1200_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1216_i64)))), 4621819117588971520_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1224_i64)))), (a3 as i64));
                let _ = ((v32.wrapping_add((v41.wrapping_add(1232_i64)))), (v37 as i64));
                let _ = ((v32.wrapping_add((v41.wrapping_add(1240_i64)))), (a5 as i64));
                let _ = ((v32.wrapping_add((v41.wrapping_add(1248_i64)))), v38);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1256_i64)))), v39);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1264_i64)))), v40);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1272_i64)))), 4621819117588971520_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1280_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1288_i64)))), 1_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1292_i64)))), (v22 as i64));
                let _ = ((v32.wrapping_add((v41.wrapping_add(1296_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1304_i64)))), 0_i64);
                let _ = ((v32.wrapping_add((v41.wrapping_add(1312_i64)))), 2049_i64);
                v24 = ((v24 as i64).wrapping_add(2_i64) as u64);
                let _ = ((a1.wrapping_add(808_i64)), (v24 as i64));
                v42 = (((v24 as i64).wrapping_sub(1_i64)) as u64);
                _pc = if ((v24 as i64) > (v42 as i64)) { 21 } else { 25 };
            }
            21 => {
                let _ = (((a1.wrapping_add(800_i64)).wrapping_add(((1320_i64.wrapping_mul((v42 as i64))).wrapping_add(1312_i64)))), 0_i64);
                v43 = ((a1.wrapping_add(16_i64)) as u64);
                _pc = if ((v43 as i64) <= (v22 as i64)) { 22 } else { 23 };
            }
            22 => {
                let _ = sub_172658(&[(v22 as i64), (v43 as i64), 0_i64]);
                _pc = 23;
            }
            23 => {
                v44 = (a1.wrapping_add(8_i64));
                let _ = ((v44.wrapping_add((v35.wrapping_add(232_i64)))), 1_i64);
                let _ = ((v44.wrapping_add((v35.wrapping_add(236_i64)))), (v42 as i64));
                v12 = v56;
                _pc = 34;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 27;
            }
            26 => {
                let _ = sub_16c973(&[1_i64, 15_i64]);
                _pc = 27;
            }
            27 => {
                let _ = sub_172658(&[(v42 as i64), (v24 as i64), 0_i64]);
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = sub_172658(&[v31, (v9 as i64), 0_i64]);
                _pc = 30;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = sub_16c973(&[1_i64, 11_i64]);
                _pc = 29;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                v45 = (a1.wrapping_add(496_i64));
                _pc = if (v45 == (a1.wrapping_add(480_i64))) { 35 } else { 36 };
            }
            35 => {
                let _ = sub_1abc10(&[(a1.wrapping_add(480_i64))]);
                _pc = 36;
            }
            36 => {
                result = (a1.wrapping_add(488_i64));
                let _ = ((result.wrapping_add((8_i64.wrapping_mul(v45)))), v12);
                let _ = ((a1.wrapping_add(496_i64)), (v45.wrapping_add(1_i64)));
                return result;
            }
            37 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf9af30 | size=2096B | source=crates/kr-sim/src/world/manager.rs:852
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f9af30(mut a1: i64, mut a2: i64, mut a3: i8, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: u32 = 0_u32;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v36: f64 = 0.0_f64;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i32 = 0_i32;
    let mut v45: i64 = 0_i64;
    let mut v46: f64 = 0.0_f64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: f64 = 0.0_f64;
    let mut v49: f64 = 0.0_f64;
    let mut v50: f64 = 0.0_f64;
    let mut v51: f64 = 0.0_f64;
    let mut v52: f64 = 0.0_f64;
    let mut v53: i128 = 0_i128;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i128 = 0_i128;
    let mut v57: i64 = 0_i64;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v60: i64 = 0_i64;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i128 = 0_i128;
    let mut v64: i32 = 0_i32;
    let mut v65: i8 = 0_i8;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i32 = 0_i32;
    let mut v69: i8 = 0_i8;
    let mut v70: i64 = 0_i64;
    let mut v71: i128 = 0_i128;
    let mut v72: i32 = 0_i32;
    let mut v73: i8 = 0_i8;
    let mut v74: i32 = 0_i32;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1abc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v13 = (a1.wrapping_add(16_i64));
                v14 = malloc(&[6_i64]);
                _pc = if (v14 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_16c973(&[1_i64, 6_i64]);
                _pc = 19;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = ((v14.wrapping_add(2_i64)), 12383_i64);
                let _ = (v14, 1819042167_i64);
                v45 = v13;
                v46 = ((a4 as i64) as f64);
                v47 = (((a5 as i64).wrapping_add((a8 as i64))) as f64);
                v48 = ((a6 as i64) as f64);
                v49 = ((a7 as i64) as f64);
                v50 = ((a9 as i64) as f64);
                v51 = ((a8 as i64) as f64);
                let _ = ((v43.wrapping_add(0_i64)), 0_i64);
                let _ = ((v43.wrapping_add(2_i64)), 0_i64);
                let _ = ((v43.wrapping_add(4_i64)), 0_i64);
                let _ = ((v43.wrapping_add(6_i64)), 0_i64);
                v65 = (0_i64 as i8);
                let _ = ((v43.wrapping_add(19_i64)), 6_i64);
                let _ = ((v43.wrapping_add(20_i64)), v14);
                let _ = ((v43.wrapping_add(21_i64)), 6_i64);
                let _ = ((v43.wrapping_add(8_i64)), 0_i64);
                let _ = memset(&[v66, 0_i64, 7_i64]);
                let _ = ((v66.wrapping_add(7_i64)), 1_i64);
                let _ = ((v43.wrapping_add(13_i64)), 0_i64);
                let _ = ((v43.wrapping_add(15_i64)), 0_i64);
                v53 = (0_i64 as i128);
                v54 = 0_i64;
                let _ = memset(&[(v66.wrapping_add(8_i64)), 0_i64, 8_i64]);
                let _ = ((v43.wrapping_add(22_i64)), -1_i64);
                v55 = 4619567317775286272_i64;
                v62 = (0_i64 as i128);
                v44 = (0_i64 as i32);
                v56 = (0_i64 as i128);
                v57 = 0_i64;
                v67 = 0_i64;
                v68 = (0_i64 as i32);
                let _ = ((v43.wrapping_add(25_i64)), -1_i64);
                v69 = (0_i64 as i8);
                v58 = (0_i64 as i128);
                let _ = ((v43.wrapping_add(17_i64)), 0_i64);
                v63 = (0_i64 as i128);
                v59 = (0_i64 as i128);
                v60 = 0_i64;
                let _ = memset(&[v70, 0_i64, 0_i64]);
                let _ = ((v43.wrapping_add(28_i64)), -1_i64);
                v64 = (0_i64 as i32);
                v71 = (0_i64 as i128);
                let _ = ((v43.wrapping_add(31_i64)), -1_i64);
                v61 = (0_i64 as i128);
                v72 = (0_i64 as i32);
                v73 = (0_i64 as i8);
                let _ = ((v43.wrapping_add(34_i64)), -1_i64);
                v74 = (-16776704_i64 as i32);
                let _ = ((((((v71 as i64) as u64) >> 32) as u8) as i64), 1_i64);
                v15 = ((a10 as i64) as f64);
                v36 = (((a5 as i64).wrapping_add((a8 as i64))) as f64);
                _pc = if ((a10 as i64) == ((0.0_f64).to_bits() as i64)) { 4 } else { 5 };
            }
            4 => {
                v15 = (((1.0_f64).to_bits() as i64) as f64);
                _pc = 5;
            }
            5 => {
                v52 = ((v15 as i64) as f64);
                let _ = ((v66.wrapping_add(13_i64)), (a3 as i64));
                let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(1072_i64))]); 0_i64 });
                let _ = sub_fb4c00(&[src, v43]);
                v16 = (a1.wrapping_add(16_i64));
                _pc = if (v16 == a1) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_1c96c0(&[a1]);
                _pc = 7;
            }
            7 => {
                let _ = memcpy(&[((a1.wrapping_add(8_i64)).wrapping_add((792_i64.wrapping_mul(v16)))), src, 792_i64]);
                v17 = (v16.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(16_i64)), v17);
                _pc = if ((a1.wrapping_add(1076_i64)) != 0_i64) { 8 } else { 21 };
            }
            8 => {
                v18 = malloc(&[13_i64]);
                _pc = if (v18 != 0_i64) { 9 } else { 18 };
            }
            9 => {
                let _ = qmemcpy(&[v18, ("krummachine_0".as_ptr() as i64), 13_i64]);
                v37 = (0_i64 as i128);
                v38 = 0_i64;
                v19 = ((a6 as i64) as f64);
                v20 = ((a4 as i64) as f64);
                _pc = if (a2 == 1_i64) { 10 } else { 11 };
            }
            10 => {
                v38 = (a2.wrapping_add(24_i64));
                v37 = ((a2.wrapping_add(8_i64)) as i128);
                _pc = 11;
            }
            11 => {
                v21 = ((v17.wrapping_sub(1_i64)) as u32);
                v22 = (a1.wrapping_add(808_i64));
                _pc = if (v22 == (a1.wrapping_add(792_i64))) { 12 } else { 13 };
            }
            12 => {
                v32 = v18;
                let _ = sub_1c9730(&[(a1.wrapping_add(792_i64))]);
                v20 = ((a4 as i64) as f64);
                v19 = ((a6 as i64) as f64);
                v18 = v32;
                _pc = 13;
            }
            13 => {
                v23 = (a1.wrapping_add(800_i64));
                v24 = (1320_i64.wrapping_mul(v22));
                let _ = ((v23.wrapping_add(v24)), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(32_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(48_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(80_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(96_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(112_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(128_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(160_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(176_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(192_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(208_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(224_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(240_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(256_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(272_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(288_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(304_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(320_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(336_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(352_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(368_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(400_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(416_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(432_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(448_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(464_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(480_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(496_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(512_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(528_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(544_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(560_i64)))), 13_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(568_i64)))), v18);
                let _ = ((v23.wrapping_add((v24.wrapping_add(576_i64)))), 13_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(584_i64)))), -1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(608_i64)))), -1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(632_i64)))), -1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(776_i64)))), -1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(848_i64)))), -1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(872_i64)))), -1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(896_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(904_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(920_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(928_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(936_i64)))), -1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(968_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(984_i64)))), 4607182418800017408_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1120_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1104_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1088_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1072_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1056_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1040_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1024_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1008_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(992_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1136_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1144_i64)))), 4294967295_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1152_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1154_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1158_i64)))), 1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1159_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1167_i64)))), 1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1168_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1173_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1181_i64)))), 2_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1192_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1224_i64)))), (v20 as i64));
                let _ = ((v23.wrapping_add((v24.wrapping_add(1232_i64)))), (v36 as i64));
                let _ = ((v23.wrapping_add((v24.wrapping_add(1240_i64)))), (v19 as i64));
                let _ = ((v23.wrapping_add((v24.wrapping_add(1248_i64)))), (v37 as i64));
                let _ = ((v23.wrapping_add((v24.wrapping_add(1264_i64)))), v38);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1272_i64)))), 4619567317775286272_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1280_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1288_i64)))), 1_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1292_i64)))), (v21 as i64));
                let _ = ((v23.wrapping_add((v24.wrapping_add(1296_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1304_i64)))), 0_i64);
                let _ = ((v23.wrapping_add((v24.wrapping_add(1312_i64)))), 2561_i64);
                v25 = (v22.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(808_i64)), v25);
                v26 = (v21 as i64);
                v27 = ((a1.wrapping_add(16_i64)) as u64);
                _pc = if ((v27 as i64) > (v21 as i64)) { 14 } else { 16 };
            }
            14 => {
                v28 = (a1.wrapping_add(8_i64));
                v29 = (792_i64.wrapping_mul((v21 as i64)));
                let _ = ((v28.wrapping_add((v29.wrapping_add(224_i64)))), 1_i64);
                let _ = ((v28.wrapping_add((v29.wrapping_add(228_i64)))), (v25.wrapping_sub(1_i64)));
                _pc = 22;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_172658(&[v26, (v27 as i64), 0_i64]);
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                let _ = sub_16c973(&[1_i64, 13_i64]);
                _pc = 17;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v30 = (a1.wrapping_add(544_i64));
                _pc = if (v30 == (a1.wrapping_add(528_i64))) { 23 } else { 24 };
            }
            23 => {
                let _ = sub_1abc10(&[(a1.wrapping_add(528_i64))]);
                _pc = 24;
            }
            24 => {
                result = (a1.wrapping_add(536_i64));
                let _ = ((result.wrapping_add((8_i64.wrapping_mul(v30)))), v13);
                let _ = ((a1.wrapping_add(544_i64)), (v30.wrapping_add(1_i64)));
                return result;
            }
            25 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xfb28c0 | source=crates/kr-sim/src/world/manager.rs:916 | blocks=152 | chunks=4
#[allow(dead_code)]
struct LocalsFB28C0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: i128,
    a8: i128,
    a9: f64,
    s2: i64,
    src: i64,
    v100: i64,
    v101: u32,
    v102: bool,
    v103: bool,
    v104: u64,
    v106: i64,
    v111: i128,
    v112: i128,
    v113: f64,
    v114: f64,
    v115: i64,
    v116: i64,
    v117: u64,
    v118: u64,
    v121: i64,
    v122: i32,
    v123: u64,
    v124: f64,
    v125: f64,
    v126: f64,
    v127: i128,
    v128: f64,
    v129: i64,
    v13: i64,
    v130: f64,
    v131: i128,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i128,
    v136: i64,
    v137: i128,
    v138: i32,
    v139: i32,
    v14: i64,
    v140: i32,
    v141: i32,
    v142: i32,
    v143: i128,
    v144: i32,
    v145: i8,
    v146: i8,
    v147: i8,
    v148: i8,
    v149: bool,
    v15: i64,
    v150: i8,
    v151: bool,
    v152: i16,
    v153: i8,
    v154: i8,
    v155: i8,
    v156: i8,
    v157: i8,
    v158: i16,
    v159: i8,
    v16: u64,
    v160: i8,
    v161: i8,
    v162: i32,
    v163: i8,
    v164: i16,
    v165: i32,
    v166: i8,
    v167: i8,
    v168: i8,
    v169: i16,
    v17: i64,
    v170: i64,
    v171: i8,
    v172: i8,
    v173: i32,
    v174: i8,
    v175: i64,
    v177: u64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: f64,
    v181: i64,
    v182: i8,
    v183: i8,
    v184: bool,
    v185: i8,
    v186: i16,
    v187: bool,
    v19: u64,
    v20: i8,
    v21: i8,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: f64,
    v29: f64,
    v30: bool,
    v31: f64,
    v32: i32,
    v33: i128,
    v34: i8,
    v35: i8,
    v36: i8,
    v37: i64,
    v38: u64,
    v39: i64,
    v40: f64,
    v41: i128,
    v42: f64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i32,
    v47: i8,
    v48: i8,
    v49: i32,
    v50: i32,
    v51: i64,
    v52: i8,
    v53: i64,
    v54: f64,
    v55: f64,
    v56: u32,
    v57: f64,
    v58: i64,
    v59: i64,
    v60: i8,
    v61: i64,
    v62: bool,
    v63: i64,
    v64: bool,
    v65: i128,
    v66: i8,
    v67: f64,
    v68: f64,
    v69: f64,
    v70: i64,
    v71: bool,
    v72: f64,
    v73: i64,
    v74: f64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: f64,
    v84: f64,
    v85: f64,
    v86: f64,
    v87: f64,
    v88: f64,
    v89: f64,
    v9: u64,
    v90: f64,
    v92: i8,
    v93: i8,
    v94: i8,
    v95: i8,
    v96: i8,
    v97: i8,
    v98: i8,
    v99: i8,
    _ret: i64,
}

// split-helper 1/4 | addr=0xfb28c0 | source=crates/kr-sim/src/world/manager.rs:916 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb28c0_part0(l: &mut LocalsFB28C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_fb6270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb6360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_fb6360(&[l.a3]);
            return Some(if ((l.a3.wrapping_add(360_i64)) != 3_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(43);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v16 = ((l.a3.wrapping_add(384_i64)) as u64);
            return Some(if ((l.v16 as i64) == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(43);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v17 = (l.a3.wrapping_add(376_i64));
            return Some(if ((l.v16 as i64) == 1_i64) { 7 } else { 9 });
        }
        7 => {
            l.v18 = 0_i64;
            l.v19 = (0_i64 as u64);
            return Some(28);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v13 = ((l.v16 as i64) & 9223372036854775806_i64);
            l.v18 = 0_i64;
            l.v19 = (0_i64 as u64);
            return Some(10);
        }
        10 => {
            l.v20 = ((l.v17.wrapping_add(l.v18)) as i8);
            l.v15 = 1_i64;
            l.v14 = 1_i64;
            return Some(if ((l.v20 as i64) < 0_i64) { 11 } else { 18 });
        }
        11 => {
            return Some(if ((l.v20 as i64) >= 192_i64) { 12 } else { 17 });
        }
        12 => {
            l.v14 = (2_i64.wrapping_sub((if ((l.v20 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            l.v21 = ((l.v17.wrapping_add((l.v18.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v21 as i64) >= 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(25);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(20);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v14 = 0_i64;
            return Some(18);
        }
        18 => {
            l.v21 = ((l.v17.wrapping_add((l.v18.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v21 as i64) < 0_i64) { 19 } else { 24 });
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((l.v21 as i64) >= 192_i64) { 21 } else { 22 });
        }
        21 => {
            l.v15 = (2_i64.wrapping_sub((if ((l.v21 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(23);
        }
        22 => {
            l.v15 = 0_i64;
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v19 = ((l.v19 as i64).wrapping_add((l.v15.wrapping_add(l.v14))) as u64);
            l.v18 = (l.v18 as i64).wrapping_add(2_i64);
            return Some(if (l.v13 != l.v18) { 10 } else { 26 });
        }
        26 => {
            return Some(if (((l.v16 as i64) & 1_i64) != 0_i64) { 27 } else { 34 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v13 = (l.v17.wrapping_add(l.v18));
            l.v22 = 1_i64;
            return Some(if ((l.v13 & 128_i64) != 0_i64) { 29 } else { 33 });
        }
        29 => {
            return Some(if (l.v13 >= 192_i64) { 30 } else { 31 });
        }
        30 => {
            l.v22 = (2_i64.wrapping_sub((if (l.v13 < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(32);
        }
        31 => {
            l.v22 = 0_i64;
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v19 = ((l.v19 as i64).wrapping_add(l.v22) as u64);
            return Some(34);
        }
        34 => {
            return Some(if (((l.v19 as i64) <= 70_i64) && (sub_fb6270(&[(l.a3.wrapping_add(376_i64)), (l.a3.wrapping_add(384_i64))]) != 0_i64)) { 35 } else { 42 });
        }
        35 => {
            l.v23 = malloc(&[(l.v16 as i64)]);
            return Some(if (l.v23 != 0_i64) { 36 } else { 38 });
        }
        36 => {
            l.v116 = l.v23;
            let _ = memcpy(&[l.v23, l.v17, (l.v16 as i64)]);
            l.v117 = ((l.v16 as i64) as u64);
            l.v100 = (l.v16 as i64);
            return Some(44);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = sub_16c973(&[1_i64, (l.v16 as i64)]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xfb28c0 | source=crates/kr-sim/src/world/manager.rs:916 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb28c0_part1(l: &mut LocalsFB28C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_16c973(&[1_i64, (l.v9 as i64)]);
            return Some(41);
        }
        41 => {
            let _ = sub_172658(&[l.v79, l.v17, 0_i64]);
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v100 = -1_i64;
            return Some(44);
        }
        44 => {
            l.v17 = 0_i64;
            l.v24 = (l.a3.wrapping_add(168_i64));
            return Some(if ((l.a3.wrapping_add(160_i64)) == -1_i64) { 45 } else { 46 });
        }
        45 => {
            l.v24 = (0_i64.wrapping_add(1_i64));
            return Some(46);
        }
        46 => {
            l.v9 = ((l.a3.wrapping_add(176_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 47 } else { 48 });
        }
        47 => {
            l.v17 = (l.a3.wrapping_add(176_i64));
            return Some(48);
        }
        48 => {
            return Some(if (l.v17 < 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_16c9a0(&[l.v14, l.v15, l.v13]);
            return Some(50);
        }
        50 => {
            return Some(if (l.v17 == 0_i64) { 51 } else { 54 });
        }
        51 => {
            l.src = (0_i64.wrapping_add(1_i64));
            l.v16 = (0_i64 as u64);
            l.v118 = ((l.a1.wrapping_add(16_i64)) as u64);
            return Some(52);
        }
        52 => {
            l.v27 = 1_i64;
            return Some(64);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v25 = malloc(&[l.v17]);
            return Some(if (l.v25 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(40);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.src = l.v25;
            let _ = memcpy(&[l.v25, l.v24, l.v17]);
            l.v16 = ((l.v9 as i64) as u64);
            l.v9 = ((l.a1.wrapping_add(16_i64)) as u64);
            l.v118 = ((l.v9 as i64) as u64);
            return Some(if ((l.v16 as i64) == 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(52);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v26 = malloc(&[(l.v16 as i64)]);
            return Some(if (l.v26 == 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(39);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v27 = l.v26;
            let _ = memcpy(&[l.v26, l.src, (l.v16 as i64)]);
            return Some(64);
        }
        64 => {
            l.v28 = ((((0.5_f64).to_bits() as i64).wrapping_mul((l.a9 as i64))) as f64);
            l.v29 = ((l.a3.wrapping_add(624_i64)) as f64);
            l.v30 = ((if ((l.v29 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v31 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v29 as i64)])]) as f64);
            l.v32 = ((l.v31 as i64) as i32);
            return Some(if ((l.v30 as i64) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            l.v32 = (0_i64 as i32);
            return Some(66);
        }
        66 => {
            l.v33 = (_mm_unpacklo_pd(&[(l.a7 as i64), (l.a8 as i64)]) as i128);
            l.v97 = ((l.a3.wrapping_add(990_i64)) as i8);
            l.v98 = ((l.a3.wrapping_add(991_i64)) as i8);
            l.v34 = ((l.a3.wrapping_add(981_i64)) as i8);
            l.v35 = ((l.a3.wrapping_add(982_i64)) as i8);
            l.v96 = ((l.a3.wrapping_add(983_i64)) as i8);
            l.v36 = ((l.a3.wrapping_add(984_i64)) as i8);
            l.v99 = ((l.a3.wrapping_add(985_i64)) as i8);
            l.v102 = (1_i64 != 0_i64);
            l.v103 = (1_i64 != 0_i64);
            l.v94 = ((l.v36 as i64) as i8);
            l.v106 = l.v27;
            l.v93 = ((l.v34 as i64) as i8);
            l.v92 = ((l.v35 as i64) as i8);
            return Some(if ((l.a3.wrapping_add(978_i64)) == 0_i64) { 67 } else { 79 });
        }
        67 => {
            l.v111 = ((l.v33 as i64) as i128);
            l.v37 = l.a2;
            l.v38 = ((l.v16 as i64) as u64);
            let _ = sub_30bae0(&[l.v175, l.src, (l.v16 as i64), (l.v31 as i64)]);
            l.v39 = l.s2;
            return Some(if ((l.v177 as i64) >= 5_i64) { 68 } else { 72 });
        }
        68 => {
            l.v103 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v175 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(74);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(77);
        }
        72 => {
            l.v103 = (0_i64 != 0_i64);
            return Some(if (l.v175 == 0_i64) { 73 } else { 76 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v16 = ((l.v38 as i64) as u64);
            l.a2 = l.v37;
            l.v36 = ((l.v94 as i64) as i8);
            l.v27 = l.v106;
            l.v34 = ((l.v93 as i64) as i8);
            l.v35 = ((l.v92 as i64) as i8);
            l.v28 = ((((0.5_f64).to_bits() as i64).wrapping_mul((l.a9 as i64))) as f64);
            l.v33 = ((l.v111 as i64) as i128);
            return Some(80);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            let _ = free(&[l.v39]);
            return Some(74);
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

// split-helper 3/4 | addr=0xfb28c0 | source=crates/kr-sim/src/world/manager.rs:916 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb28c0_part2(l: &mut LocalsFB28C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v40 = (((l.a5 as i64).wrapping_add((l.v28 as i64))) as f64);
            l.v41 = (_mm_mul_pd(&[(l.v33 as i64), 0_i64]) as i128);
            l.v42 = (fmax(&[(l.a3.wrapping_add(528_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v95 = ((l.a3.wrapping_add(989_i64)) as i8);
            return Some(if (((l.a3.wrapping_add(560_i64)) == ((0.0_f64).to_bits() as i64)) && (((l.a3.wrapping_add(568_i64)) == ((0.0_f64).to_bits() as i64)) && ((l.a3.wrapping_add(576_i64)) == ((0.0_f64).to_bits() as i64)))) { 81 } else { 93 });
        }
        81 => {
            l.v113 = (((l.a5 as i64).wrapping_add((l.v28 as i64))) as f64);
            l.v114 = ((l.v42 as i64) as f64);
            l.v112 = ((l.v41 as i64) as i128);
            l.v43 = l.a2;
            l.v44 = ((l.v16 as i64) as u64);
            let _ = sub_30bae0(&[l.v175, l.src, (l.v16 as i64), ((0.0_f64).to_bits() as i64)]);
            l.v45 = l.s2;
            return Some(if ((l.v177 as i64) >= 5_i64) { 82 } else { 86 });
        }
        82 => {
            l.v102 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v175 == 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(88);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(91);
        }
        86 => {
            l.v102 = (0_i64 != 0_i64);
            return Some(if (l.v175 == 0_i64) { 87 } else { 90 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v16 = ((l.v44 as i64) as u64);
            l.a2 = l.v43;
            l.v36 = ((l.v94 as i64) as i8);
            l.v27 = l.v106;
            l.v34 = ((l.v93 as i64) as i8);
            l.v35 = ((l.v92 as i64) as i8);
            l.v28 = ((((0.5_f64).to_bits() as i64).wrapping_mul((l.a9 as i64))) as f64);
            l.v41 = ((l.v112 as i64) as i128);
            l.v42 = ((l.v114 as i64) as f64);
            l.v40 = ((l.v113 as i64) as f64);
            return Some(94);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = free(&[l.v45]);
            return Some(88);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v46 = (fmin(&[fmax(&[(l.a3.wrapping_add(648_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v47 = ((l.a3.wrapping_add(996_i64)) as i8);
            l.v48 = (((l.v47 as i64) & (l.a3.wrapping_add(997_i64))) as i8);
            l.v49 = (fmin(&[fmax(&[(l.a3.wrapping_add(104_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            return Some(if ((l.a3.wrapping_add(104_i64)) == ((0.0_f64).to_bits() as i64)) { 95 } else { 96 });
        }
        95 => {
            l.v49 = (0_i64 as i32);
            return Some(96);
        }
        96 => {
            return Some(if ((l.a3.wrapping_add(96_i64)) == 0_i64) { 97 } else { 98 });
        }
        97 => {
            l.v49 = (0_i64 as i32);
            return Some(98);
        }
        98 => {
            l.v50 = (fmin(&[fmax(&[(l.a3.wrapping_add(656_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v123 = ((l.v118 as i64) as u64);
            l.v124 = ((l.a4 as i64) as f64);
            l.v125 = ((l.v40 as i64) as f64);
            l.v126 = ((l.a6 as i64) as f64);
            l.v127 = ((l.v41 as i64) as i128);
            l.v128 = ((l.v28 as i64) as f64);
            let _ = ((l.v121.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v121.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v121.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v121.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v121.wrapping_add(19_i64)), (l.v16 as i64));
            let _ = ((l.v121.wrapping_add(20_i64)), l.v27);
            let _ = ((l.v121.wrapping_add(21_i64)), (l.v16 as i64));
            let _ = ((l.v121.wrapping_add(8_i64)), 0_i64);
            l.v144 = (0_i64 as i32);
            l.v145 = ((l.v96 as i64) as i8);
            l.v138 = ((l.v32 as i64) as i32);
            l.v51 = (l.a3.wrapping_add(640_i64));
            l.v146 = (0_i64 as i8);
            l.v129 = l.v51;
            l.v147 = (0_i64 as i8);
            l.v148 = ((l.v97 as i64) as i8);
            l.v149 = ((l.v102 as i64) != 0_i64);
            l.v130 = ((l.v42 as i64) as f64);
            l.v150 = (0_i64 as i8);
            l.v151 = ((l.v103 as i64) != 0_i64);
            l.v131 = (0_i64 as i128);
            let _ = ((l.v121.wrapping_add(13_i64)), 0_i64);
            let _ = ((l.v121.wrapping_add(15_i64)), 0_i64);
            l.v139 = ((l.v50 as i64) as i32);
            l.v152 = (0_i64 as i16);
            l.v153 = (0_i64 as i8);
            l.v154 = ((l.v95 as i64) as i8);
            l.v155 = (0_i64 as i8);
            let _ = ((l.v121.wrapping_add(22_i64)), -1_i64);
            l.v156 = ((l.v98 as i64) as i8);
            l.v132 = (0_i64 as i128);
            l.v157 = (0_i64 as i8);
            l.v140 = ((l.v49 as i64) as i32);
            l.v141 = (0_i64 as i32);
            l.v158 = (0_i64 as i16);
            l.v159 = ((l.v34 as i64) as i8);
            l.v160 = ((l.v35 as i64) as i8);
            l.v161 = ((l.v99 as i64) as i8);
            l.v52 = ((l.a3.wrapping_add(995_i64)) as i8);
            l.v133 = (0_i64 as i128);
            l.v122 = (0_i64 as i32);
            l.v162 = (0_i64 as i32);
            l.v163 = ((l.v52 as i64) as i8);
            l.v142 = ((l.v46 as i64) as i32);
            l.v164 = (0_i64 as i16);
            let _ = ((l.v121.wrapping_add(25_i64)), -1_i64);
            l.v134 = (0_i64 as i128);
            l.v174 = (-1_i64 as i8);
            let _ = ((l.v121.wrapping_add(17_i64)), 0_i64);
            l.v165 = (0_i64 as i32);
            l.v166 = ((l.v47 as i64) as i8);
            l.v167 = ((l.v48 as i64) as i8);
            l.v168 = (0_i64 as i8);
            l.v135 = (0_i64 as i128);
            l.v136 = 0_i64;
            let _ = ((l.v121.wrapping_add(28_i64)), -1_i64);
            l.v169 = (256_i64 as i16);
            l.v143 = (0_i64 as i128);
            let _ = memset(&[l.v170, 0_i64, 14_i64]);
            let _ = ((l.v121.wrapping_add(31_i64)), l.v100);
            let _ = ((l.v121.wrapping_add(32_i64)), l.v116);
            let _ = ((l.v121.wrapping_add(33_i64)), (l.v117 as i64));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1072_i64))]); 0_i64 });
            let _ = ((l.v170.wrapping_add(7_i64)), 0_i64);
            l.v171 = (0_i64 as i8);
            l.v172 = ((l.v36 as i64) as i8);
            l.v137 = (0_i64 as i128);
            let _ = ((l.v121.wrapping_add(34_i64)), -1_i64);
            l.v173 = (131072_i64 as i32);
            let _ = sub_fb4c00(&[l.v175, l.v121]);
            l.v53 = (l.a1.wrapping_add(16_i64));
            return Some(if (l.v53 == l.a1) { 99 } else { 100 });
        }
        99 => {
            let _ = sub_1c96c0(&[l.a1]);
            return Some(100);
        }
        100 => {
            let _ = memcpy(&[((l.a1.wrapping_add(8_i64)).wrapping_add((792_i64.wrapping_mul(l.v53)))), l.v175, 792_i64]);
            l.v17 = (l.v53.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(16_i64)), l.v17);
            l.v56 = ((l.v17.wrapping_sub(1_i64)) as u32);
            return Some(if (((l.a1.wrapping_add(1076_i64)) == 1_i64) && ((l.a3.wrapping_add(990_i64)) == 0_i64)) { 101 } else { 145 });
        }
        101 => {
            l.v101 = ((l.v17.wrapping_sub(1_i64)) as u32);
            l.v104 = ((l.v16 as i64) as u64);
            let _ = sub_fb5950(&[l.v178, l.a3]);
            l.v58 = 0_i64;
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 102 } else { 103 });
        }
        102 => {
            l.v58 = (l.a3.wrapping_add(176_i64));
            return Some(103);
        }
        103 => {
            l.v59 = 1_i64;
            return Some(if ((l.a3.wrapping_add(160_i64)) != -1_i64) { 104 } else { 105 });
        }
        104 => {
            l.v59 = (l.a3.wrapping_add(168_i64));
            return Some(105);
        }
        105 => {
            l.v60 = (1_i64 as i8);
            l.v115 = l.a2;
            return Some(if ((l.a3.wrapping_add(993_i64)) == 0_i64) { 106 } else { 120 });
        }
        106 => {
            let _ = sub_30bae0(&[l.v175, l.v59, l.v58, (l.v57 as i64)]);
            return Some(if ((l.v177 as i64) >= 5_i64) { 107 } else { 111 });
        }
        107 => {
            l.v61 = l.s2;
            l.v62 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v175 != 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(115);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(116);
        }
        111 => {
            l.v61 = l.s2;
            l.v62 = (0_i64 != 0_i64);
            return Some(if (l.v175 == 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(117);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v63 = l.v61;
            l.v64 = ((l.v62 as i64) != 0_i64);
            let _ = free(&[l.v63]);
            l.v62 = ((l.v64 as i64) != 0_i64);
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v30 = ((if (l.v62 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v60 = (1_i64 as i8);
            return Some(if ((l.v30 as i64) != 0_i64) { 118 } else { 119 });
        }
        118 => {
            let _ = (((l.v65 as i64).wrapping_add(0_i64)), (l.a3.wrapping_add(520_i64)));
            l.v57 = ((_mm_cmpneq_sd(&[0_i64, (l.v65 as i64)]).wrapping_add(0_i64)) as f64);
            l.v60 = (((((l.v57 as i64) as u8) as i64) & 1_i64) as i8);
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xfb28c0 | source=crates/kr-sim/src/world/manager.rs:916 | blocks=120..152
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fb28c0_part3(l: &mut LocalsFB28C0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f99ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v66 = ((l.v60 as i64) as i8);
            l.v182 = ((l.v60 as i64) as i8);
            let _ = sub_30bae0(&[l.v175, l.v59, l.v58, (l.v57 as i64)]);
            l.v70 = l.s2;
            return Some(if ((l.v177 as i64) >= 5_i64) { 121 } else { 125 });
        }
        121 => {
            l.v71 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v175 == 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(127);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(143);
        }
        125 => {
            l.v71 = (0_i64 != 0_i64);
            return Some(if (l.v175 == 0_i64) { 126 } else { 142 });
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v72 = ((l.a3.wrapping_add(520_i64)) as f64);
            return Some(if ((l.v71 as i64) != 0_i64) { 128 } else { 132 });
        }
        128 => {
            l.v187 = ((if ((l.v72 as i64) == ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v66 as i64) != 0_i64) { 129 } else { 130 });
        }
        129 => {
            l.v73 = 4581421828931458171_i64;
            return Some(131);
        }
        130 => {
            l.v73 = 0_i64;
            return Some(131);
        }
        131 => {
            l.v181 = l.v73;
            return Some(132);
        }
        132 => {
            l.v185 = (1_i64 as i8);
            l.v183 = (1_i64 as i8);
            return Some(if ((l.a3.wrapping_add(128_i64)) != 0_i64) { 133 } else { 134 });
        }
        133 => {
            l.v74 = ((l.a3.wrapping_add(136_i64)) as f64);
            return Some(135);
        }
        134 => {
            l.v74 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(135);
        }
        135 => {
            l.v179 = 1_i64;
            l.v180 = ((l.v74 as i64) as f64);
            l.v184 = ((if ((l.v72 as i64) == ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v186 = (257_i64 as i16);
            l.v75 = (l.a1.wrapping_add(808_i64));
            return Some(if (l.v75 == (l.a1.wrapping_add(792_i64))) { 136 } else { 137 });
        }
        136 => {
            let _ = sub_1c9730(&[(l.a1.wrapping_add(792_i64)), (l.v72 as i64), ((1.0_f64).to_bits() as i64), (l.v74 as i64), (l.v67 as i64), (l.v68 as i64), (l.v69 as i64)]);
            l.v17 = (l.a1.wrapping_add(16_i64));
            return Some(137);
        }
        137 => {
            l.v76 = (l.a1.wrapping_add(800_i64));
            l.v77 = (1320_i64.wrapping_mul(l.v75));
            let _ = memcpy(&[((1320_i64.wrapping_mul(l.v75)).wrapping_add(l.v76)), l.v178, 1192_i64]);
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1192_i64)))), 2_i64);
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1200_i64)))), (l.a4 as i64));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1208_i64)))), (l.a5 as i64));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1216_i64)))), (l.a6 as i64));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1224_i64)))), ((l.a7 as i64).wrapping_add(0_i64)));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1232_i64)))), (l.a9 as i64));
            l.v54 = (((l.a8 as i64).wrapping_add(0_i64)) as f64);
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1240_i64)))), ((l.a8 as i64).wrapping_add(0_i64)));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1252_i64)))), ((((l.v115 as u64) >> 32) as u16) as i64));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1248_i64)))), l.v115);
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1288_i64)))), 1_i64);
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1292_i64)))), (l.v101 as i64));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1312_i64)))), 3585_i64);
            l.v78 = (l.v75.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(808_i64)), l.v78);
            l.v79 = (l.v101 as i64);
            return Some(if (l.v17 <= (l.v101 as i64)) { 138 } else { 140 });
        }
        138 => {
            return Some(41);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v56 = ((l.v101 as i64) as u32);
            l.v80 = (l.a1.wrapping_add(8_i64));
            l.v81 = (792_i64.wrapping_mul((l.v101 as i64)));
            let _ = ((l.v80.wrapping_add((l.v81.wrapping_add(224_i64)))), 1_i64);
            let _ = ((l.v80.wrapping_add((l.v81.wrapping_add(228_i64)))), (l.v78.wrapping_sub(1_i64)));
            l.v16 = ((l.v104 as i64) as u64);
            return Some(146);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = free(&[l.v70]);
            return Some(127);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v82 = (l.a1.wrapping_add(472_i64));
            return Some(if (l.v82 == (l.a1.wrapping_add(456_i64))) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_44f42a(&[(l.a1.wrapping_add(456_i64)), (l.v54 as i64), (l.v55 as i64)]);
            return Some(148);
        }
        148 => {
            let _ = (((l.a1.wrapping_add(464_i64)).wrapping_add((4_i64.wrapping_mul(l.v82)))), (l.v56 as i64));
            let _ = ((l.a1.wrapping_add(472_i64)), (l.v82.wrapping_add(1_i64)));
            let _ = sub_fb5830(&[l.a1, l.a3, (l.v56 as i64)]);
            return Some(if ((l.v16 as i64) != 0_i64) { 149 } else { 150 });
        }
        149 => {
            let _ = free(&[l.src]);
            return Some(150);
        }
        150 => {
            l._ret = sub_f99ed0(&[l.a3, (l.v83 as i64), (l.v84 as i64), (l.v85 as i64), (l.v86 as i64), (l.v87 as i64), (l.v88 as i64), (l.v89 as i64), (l.v90 as i64)]);
            return None;
        }
        151 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfb28c0 | size=3239B | source=crates/kr-sim/src/world/manager.rs:916
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fb28c0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: i128, mut a8: i128, mut a9: f64) -> i64 {
    let mut l = LocalsFB28C0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        s2: 0_i64,
        src: 0_i64,
        v100: 0_i64,
        v101: 0_u32,
        v102: false,
        v103: false,
        v104: 0_u64,
        v106: 0_i64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0.0_f64,
        v114: 0.0_f64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_u64,
        v118: 0_u64,
        v121: 0_i64,
        v122: 0_i32,
        v123: 0_u64,
        v124: 0.0_f64,
        v125: 0.0_f64,
        v126: 0.0_f64,
        v127: 0_i128,
        v128: 0.0_f64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0.0_f64,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i32,
        v139: 0_i32,
        v14: 0_i64,
        v140: 0_i32,
        v141: 0_i32,
        v142: 0_i32,
        v143: 0_i128,
        v144: 0_i32,
        v145: 0_i8,
        v146: 0_i8,
        v147: 0_i8,
        v148: 0_i8,
        v149: false,
        v15: 0_i64,
        v150: 0_i8,
        v151: false,
        v152: 0_i16,
        v153: 0_i8,
        v154: 0_i8,
        v155: 0_i8,
        v156: 0_i8,
        v157: 0_i8,
        v158: 0_i16,
        v159: 0_i8,
        v16: 0_u64,
        v160: 0_i8,
        v161: 0_i8,
        v162: 0_i32,
        v163: 0_i8,
        v164: 0_i16,
        v165: 0_i32,
        v166: 0_i8,
        v167: 0_i8,
        v168: 0_i8,
        v169: 0_i16,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i8,
        v172: 0_i8,
        v173: 0_i32,
        v174: 0_i8,
        v175: 0_i64,
        v177: 0_u64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0.0_f64,
        v181: 0_i64,
        v182: 0_i8,
        v183: 0_i8,
        v184: false,
        v185: 0_i8,
        v186: 0_i16,
        v187: false,
        v19: 0_u64,
        v20: 0_i8,
        v21: 0_i8,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0.0_f64,
        v29: 0.0_f64,
        v30: false,
        v31: 0.0_f64,
        v32: 0_i32,
        v33: 0_i128,
        v34: 0_i8,
        v35: 0_i8,
        v36: 0_i8,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0.0_f64,
        v41: 0_i128,
        v42: 0.0_f64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i32,
        v47: 0_i8,
        v48: 0_i8,
        v49: 0_i32,
        v50: 0_i32,
        v51: 0_i64,
        v52: 0_i8,
        v53: 0_i64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0_u32,
        v57: 0.0_f64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i8,
        v61: 0_i64,
        v62: false,
        v63: 0_i64,
        v64: false,
        v65: 0_i128,
        v66: 0_i8,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0.0_f64,
        v70: 0_i64,
        v71: false,
        v72: 0.0_f64,
        v73: 0_i64,
        v74: 0.0_f64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0.0_f64,
        v84: 0.0_f64,
        v85: 0.0_f64,
        v86: 0.0_f64,
        v87: 0.0_f64,
        v88: 0.0_f64,
        v89: 0.0_f64,
        v9: 0_u64,
        v90: 0.0_f64,
        v92: 0_i8,
        v93: 0_i8,
        v94: 0_i8,
        v95: 0_i8,
        v96: 0_i8,
        v97: 0_i8,
        v98: 0_i8,
        v99: 0_i8,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fb28c0_part0(&mut l, _pc),
            1 => sub_fb28c0_part1(&mut l, _pc),
            2 => sub_fb28c0_part2(&mut l, _pc),
            3 => sub_fb28c0_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xf9c130 | size=4025B | source=crates/kr-sim/src/world/manager.rs:1203
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f9c130(mut a1: i64, mut a2: i32, mut a3: f64, mut a4: f64, mut a5: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v100: i32 = 0_i32;
    let mut v101: bool = false;
    let mut v102: i16 = 0_i16;
    let mut v103: i8 = 0_i8;
    let mut v104: i64 = 0_i64;
    let mut v105: i8 = 0_i8;
    let mut v106: i64 = 0_i64;
    let mut v107: i128 = 0_i128;
    let mut v108: i32 = 0_i32;
    let mut v109: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v110: i32 = 0_i32;
    let mut v112: i64 = 0_i64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: i64 = 0_i64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: f64 = 0.0_f64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: u64 = 0_u64;
    let mut v40: u32 = 0_u32;
    let mut v41: f64 = 0.0_f64;
    let mut v42: f64 = 0.0_f64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: u64 = 0_u64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: u32 = 0_u32;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i8 = 0_i8;
    let mut v57: f64 = 0.0_f64;
    let mut v58: i32 = 0_i32;
    let mut v59: i64 = 0_i64;
    let mut v61: u32 = 0_u32;
    let mut v62: i64 = 0_i64;
    let mut v63: f64 = 0.0_f64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i32 = 0_i32;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i64 = 0_i64;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i32 = 0_i32;
    let mut v8: i32 = 0_i32;
    let mut v80: u64 = 0_u64;
    let mut v81: f64 = 0.0_f64;
    let mut v82: f64 = 0.0_f64;
    let mut v83: f64 = 0.0_f64;
    let mut v84: i128 = 0_i128;
    let mut v85: i128 = 0_i128;
    let mut v86: i128 = 0_i128;
    let mut v87: i64 = 0_i64;
    let mut v88: i128 = 0_i128;
    let mut v89: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    let mut v90: i128 = 0_i128;
    let mut v91: i128 = 0_i128;
    let mut v92: i64 = 0_i64;
    let mut v93: i128 = 0_i128;
    let mut v94: i32 = 0_i32;
    let mut v95: i32 = 0_i32;
    let mut v96: i128 = 0_i128;
    let mut v97: i64 = 0_i64;
    let mut v98: i32 = 0_i32;
    let mut v99: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v7 = (((a2 as i64).wrapping_add(1_i64)) as i32);
                v8 = (-1_i64 as i32);
                _pc = if ((v7 as i64) != 0_i64) { 1 } else { 2 };
            }
            1 => {
                v8 = ((v7 as i64) as i32);
                _pc = 2;
            }
            2 => {
                v57 = ((a5 as i64) as f64);
                v63 = ((a3 as i64) as f64);
                v56 = ((a1.wrapping_add(1076_i64)) as i8);
                _pc = if ((v56 as i64) != 0_i64) { 3 } else { 14 };
            }
            3 => {
                v9 = malloc(&[9_i64]);
                _pc = if ((v9 == 0_i64) || ({ let _ = ({ v10 = v9; (v10 as i64) }); ({ let _ = ({ let _ = v9; 6875977883869344355_i64 }); ({ let _ = ({ let _ = (v9.wrapping_add(8_i64)); 48_i64 }); (({ v11 = malloc(&[9_i64]); (v11 as i64) }) == 0_i64) }) }) })) { 4 } else { 6 };
            }
            4 => {
                let _ = sub_16c973(&[1_i64, 9_i64]);
                _pc = 34;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                let _ = (v11, 6875977883869344355_i64);
                let _ = ((v11.wrapping_add(8_i64)), 48_i64);
                v16 = (((a4 as i64).wrapping_add(((6.0_f64).to_bits() as i64))) as f64);
                v17 = (a1.wrapping_add(808_i64));
                v18 = ((v57 as i64) as f64);
                _pc = if (v17 == (a1.wrapping_add(792_i64))) { 7 } else { 8 };
            }
            7 => {
                v55 = v11;
                let _ = sub_1c9730(&[(a1.wrapping_add(792_i64)), (v12 as i64), (v57 as i64), (v13 as i64), (v16 as i64), (v14 as i64), (v15 as i64)]);
                v16 = (((a4 as i64).wrapping_add(((6.0_f64).to_bits() as i64))) as f64);
                v18 = ((v57 as i64) as f64);
                v11 = v55;
                _pc = 8;
            }
            8 => {
                v19 = (a1.wrapping_add(800_i64));
                v20 = (1320_i64.wrapping_mul(v17));
                let _ = ((v19.wrapping_add(v20)), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(32_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(48_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(80_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(96_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(112_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(128_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(160_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(176_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(192_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(208_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(224_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(240_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(256_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(272_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(288_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(304_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(320_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(336_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(352_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(368_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(400_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(416_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(432_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(448_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(464_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(480_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(496_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(512_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(528_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(544_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(560_i64)))), 9_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(568_i64)))), v10);
                let _ = ((v19.wrapping_add((v20.wrapping_add(576_i64)))), 9_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(584_i64)))), 9_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(592_i64)))), v11);
                let _ = ((v19.wrapping_add((v20.wrapping_add(600_i64)))), 9_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(608_i64)))), -1_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(632_i64)))), -1_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(776_i64)))), -1_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(848_i64)))), -1_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(872_i64)))), -1_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(896_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(904_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(912_i64)))), 37493569845460993_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(920_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(928_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(936_i64)))), -1_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(968_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(984_i64)))), 4607182418800017408_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1120_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1104_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1088_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1072_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1056_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1040_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1024_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1008_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(992_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1136_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1144_i64)))), 4294967295_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1152_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1154_i64)))), 72057594054705152_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1162_i64)))), 257_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1164_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1180_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1181_i64)))), 2_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1192_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1224_i64)))), (v63 as i64));
                let _ = ((v19.wrapping_add((v20.wrapping_add(1232_i64)))), (v16 as i64));
                let _ = ((v19.wrapping_add((v20.wrapping_add(1240_i64)))), (v18 as i64));
                let _ = ((v19.wrapping_add((v20.wrapping_add(1248_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1264_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1272_i64)))), 4622945017495814144_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1280_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1288_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1296_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1304_i64)))), 0_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1312_i64)))), 513_i64);
                v21 = (v17.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(808_i64)), (v17.wrapping_add(1_i64)));
                v22 = malloc(&[6_i64]);
                _pc = if (v22 == 0_i64) { 9 } else { 11 };
            }
            9 => {
                let _ = sub_16c973(&[1_i64, 6_i64]);
                _pc = 26;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v23 = v22;
                let _ = ((v22.wrapping_add(2_i64)), 29279_i64);
                let _ = (v22, 1701736314_i64);
                let _ = ((v64.wrapping_add(0_i64)), 0_i64);
                let _ = ((v64.wrapping_add(1_i64)), 1_i64);
                let _ = ((v65.wrapping_add(0_i64)), v64);
                let _ = ((v65.wrapping_add(1_i64)), 0_i64);
                let _ = sub_30d440(&[src, 0_i64, v65]);
                v30 = (src.wrapping_add(0_i64));
                v31 = (src.wrapping_add(1_i64));
                v32 = v112;
                _pc = if (v21 == (a1.wrapping_add(792_i64))) { 12 } else { 13 };
            }
            12 => {
                v62 = v112;
                v59 = (src.wrapping_add(0_i64));
                let _ = sub_1c9730(&[(a1.wrapping_add(792_i64)), (v24 as i64), (v25 as i64), (v26 as i64), (v27 as i64), (v28 as i64), (v29 as i64)]);
                v32 = v62;
                v30 = v59;
                _pc = 13;
            }
            13 => {
                v61 = (v17 as u32);
                v33 = (a1.wrapping_add(800_i64));
                v34 = (1320_i64.wrapping_mul(v21));
                let _ = ((v33.wrapping_add(v34)), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(32_i64)))), 1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(40_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(80_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(96_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(112_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(128_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(160_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(176_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(192_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(208_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(224_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(240_i64)))), 1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(248_i64)))), 4607182418800017408_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(256_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(272_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(288_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(304_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(320_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(336_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(352_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(368_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(400_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(416_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(432_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(448_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(464_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(480_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(496_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(512_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(528_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(544_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(560_i64)))), 6_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(568_i64)))), v23);
                let _ = ((v33.wrapping_add((v34.wrapping_add(576_i64)))), 6_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(584_i64)))), v30);
                let _ = ((v33.wrapping_add((v34.wrapping_add(592_i64)))), v31);
                let _ = ((v33.wrapping_add((v34.wrapping_add(600_i64)))), v32);
                let _ = ((v33.wrapping_add((v34.wrapping_add(608_i64)))), -1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(632_i64)))), -1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(776_i64)))), -1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(848_i64)))), -1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(872_i64)))), -1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(896_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(904_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(912_i64)))), 37493569845460993_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(920_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(928_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(936_i64)))), -1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(968_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(984_i64)))), 4607182418800017408_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1120_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1104_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1088_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1072_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1056_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1040_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1024_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1008_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(992_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1136_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1144_i64)))), 4294967295_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1152_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1154_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1156_i64)))), 1_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1157_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1161_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1163_i64)))), 65793_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1167_i64)))), 257_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1175_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1169_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1183_i64)))), 513_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1192_i64)))), 2_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1200_i64)))), (v63 as i64));
                let _ = ((v33.wrapping_add((v34.wrapping_add(1208_i64)))), (a4 as i64));
                a5 = ((v57 as i64) as f64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1216_i64)))), (v57 as i64));
                let _ = ((v33.wrapping_add((v34.wrapping_add(1224_i64)))), 0_i64);
                a3 = ((v63 as i64) as f64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1240_i64)))), 4627448617123184640_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1248_i64)))), 257_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1252_i64)))), 257_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1288_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1296_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1304_i64)))), 0_i64);
                let _ = ((v33.wrapping_add((v34.wrapping_add(1312_i64)))), 769_i64);
                v35 = (v17.wrapping_add(2_i64));
                let _ = ((a1.wrapping_add(808_i64)), v35);
                v5 = ((v35.wrapping_sub(1_i64)) as u32);
                v58 = (1_i64 as i32);
                v36 = (((a4 as i64).wrapping_add(((6.0_f64).to_bits() as i64))) as f64);
                _pc = 15;
            }
            14 => {
                v36 = (((a4 as i64).wrapping_add(((6.0_f64).to_bits() as i64))) as f64);
                v58 = (0_i64 as i32);
                _pc = 15;
            }
            15 => {
                v80 = ((a1.wrapping_add(16_i64)) as u64);
                v81 = ((a3 as i64) as f64);
                v82 = (((v36 as i64).wrapping_add(((6.0_f64).to_bits() as i64))) as f64);
                v83 = ((a5 as i64) as f64);
                v84 = (0_i64 as i128);
                let _ = ((v65.wrapping_add(0_i64)), 0_i64);
                v66 = 0_i64;
                v67 = 0_i64;
                v68 = 0_i64;
                v73 = -1_i64;
                v69 = 0_i64;
                v94 = (0_i64 as i32);
                v85 = (0_i64 as i128);
                v99 = 4294967296_i64;
                v70 = 0_i64;
                v71 = 0_i64;
                v86 = (0_i64 as i128);
                v87 = 0_i64;
                v95 = ((v8 as i64) as i32);
                v100 = (16777217_i64 as i32);
                v101 = ((if ((v8 as i64) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v102 = (0_i64 as i16);
                v103 = (0_i64 as i8);
                v74 = -1_i64;
                v79 = (0_i64 as i32);
                v88 = (0_i64 as i128);
                v89 = (0_i64 as i128);
                let _ = memset(&[v104, 0_i64, 0_i64]);
                v75 = -1_i64;
                v96 = (0_i64 as i128);
                v105 = (0_i64 as i8);
                v90 = (0_i64 as i128);
                v72 = 0_i64;
                v97 = 0_i64;
                v91 = (0_i64 as i128);
                v92 = 0_i64;
                let _ = memset(&[v106, 0_i64, 0_i64]);
                v76 = -1_i64;
                v98 = (0_i64 as i32);
                v107 = (0_i64 as i128);
                v77 = -1_i64;
                v93 = (0_i64 as i128);
                v108 = (0_i64 as i32);
                v109 = (0_i64 as i8);
                v78 = -1_i64;
                v110 = (-16776704_i64 as i32);
                let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(1072_i64))]); 0_i64 });
                let _ = sub_fb4c00(&[src, v65]);
                v37 = (a1.wrapping_add(16_i64));
                _pc = if (v37 == a1) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_1c96c0(&[a1]);
                _pc = 17;
            }
            17 => {
                v38 = (a1.wrapping_add(8_i64));
                let _ = memcpy(&[(v38.wrapping_add((792_i64.wrapping_mul(v37)))), src, 792_i64]);
                v39 = ((v37.wrapping_add(1_i64)) as u64);
                let _ = ((a1.wrapping_add(16_i64)), (v39 as i64));
                v40 = (((v39 as i64).wrapping_sub(1_i64)) as u32);
                v41 = ((v57 as i64) as f64);
                v42 = ((a4 as i64) as f64);
                _pc = if ((v56 as i64) != 0_i64) { 18 } else { 27 };
            }
            18 => {
                _pc = if ((v39 as i64) <= (v40 as i64)) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_172658(&[(v40 as i64), (v39 as i64), 0_i64]);
                _pc = 20;
            }
            20 => {
                v43 = (792_i64.wrapping_mul((v40 as i64)));
                let _ = ((v38.wrapping_add((v43.wrapping_add(224_i64)))), 1_i64);
                let _ = ((v38.wrapping_add((v43.wrapping_add(228_i64)))), (v61 as i64));
                let _ = ((v38.wrapping_add((v43.wrapping_add(240_i64)))), (v58 as i64));
                let _ = ((v38.wrapping_add((v43.wrapping_add(244_i64)))), (v5 as i64));
                v44 = (v61 as i64);
                v45 = ((a1.wrapping_add(808_i64)) as u64);
                _pc = if ((v45 as i64) > (v61 as i64)) { 21 } else { 25 };
            }
            21 => {
                v46 = (a1.wrapping_add(800_i64));
                v47 = (1320_i64.wrapping_mul((v61 as i64)));
                let _ = ((v46.wrapping_add((v47.wrapping_add(1288_i64)))), 1_i64);
                let _ = ((v46.wrapping_add((v47.wrapping_add(1292_i64)))), (v40 as i64));
                let _ = ((v46.wrapping_add((v47.wrapping_add(1296_i64)))), 1_i64);
                let _ = ((v46.wrapping_add((v47.wrapping_add(1300_i64)))), (v8 as i64));
                _pc = if ((v45 as i64) <= (v5 as i64)) { 22 } else { 23 };
            }
            22 => {
                let _ = sub_172658(&[(v5 as i64), (v45 as i64), 0_i64]);
                _pc = 23;
            }
            23 => {
                v48 = (1320_i64.wrapping_mul((v5 as i64)));
                let _ = ((v46.wrapping_add((v48.wrapping_add(1288_i64)))), 1_i64);
                let _ = ((v46.wrapping_add((v48.wrapping_add(1292_i64)))), (v40 as i64));
                _pc = 28;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                let _ = sub_172658(&[v44, (v45 as i64), 0_i64]);
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                v49 = (a1.wrapping_add(376_i64));
                _pc = if (v49 == (a1.wrapping_add(360_i64))) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_44f42a(&[(a1.wrapping_add(360_i64)), (v57 as i64), (a4 as i64)]);
                v42 = ((a4 as i64) as f64);
                v41 = ((v57 as i64) as f64);
                v39 = ((a1.wrapping_add(16_i64)) as u64);
                _pc = 30;
            }
            30 => {
                let _ = (((a1.wrapping_add(368_i64)).wrapping_add((4_i64.wrapping_mul(v49)))), (v40 as i64));
                let _ = ((a1.wrapping_add(376_i64)), (v49.wrapping_add(1_i64)));
                v80 = ((v39 as i64) as u64);
                v81 = ((v63 as i64) as f64);
                v82 = (((v42 as i64).wrapping_add(((18.0_f64).to_bits() as i64))) as f64);
                v83 = ((v41 as i64) as f64);
                v84 = (0_i64 as i128);
                let _ = ((v65.wrapping_add(0_i64)), 0_i64);
                v66 = 0_i64;
                v67 = 0_i64;
                v68 = 0_i64;
                v73 = -1_i64;
                v69 = 0_i64;
                v94 = (0_i64 as i32);
                v85 = (0_i64 as i128);
                v99 = 4294967296_i64;
                v70 = 0_i64;
                v71 = 0_i64;
                v86 = (0_i64 as i128);
                v87 = 0_i64;
                v95 = ((v8 as i64) as i32);
                v100 = (1_i64 as i32);
                v101 = ((if ((v8 as i64) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v102 = (1_i64 as i16);
                v103 = (0_i64 as i8);
                v74 = -1_i64;
                v79 = (0_i64 as i32);
                v88 = (0_i64 as i128);
                v89 = (0_i64 as i128);
                let _ = memset(&[v104, 0_i64, 0_i64]);
                v75 = -1_i64;
                v96 = (0_i64 as i128);
                v105 = (0_i64 as i8);
                v90 = (0_i64 as i128);
                v72 = 0_i64;
                v97 = 0_i64;
                v91 = (0_i64 as i128);
                v92 = 0_i64;
                let _ = memset(&[v106, 0_i64, 0_i64]);
                v76 = -1_i64;
                v98 = (0_i64 as i32);
                v107 = (0_i64 as i128);
                v77 = -1_i64;
                v93 = (0_i64 as i128);
                v108 = (0_i64 as i32);
                v109 = (0_i64 as i8);
                v78 = -1_i64;
                v110 = (-16776704_i64 as i32);
                let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(1072_i64))]); 0_i64 });
                let _ = sub_fb4c00(&[src, v65]);
                v50 = (a1.wrapping_add(16_i64));
                _pc = if (v50 == a1) { 31 } else { 32 };
            }
            31 => {
                let _ = sub_1c96c0(&[a1]);
                _pc = 32;
            }
            32 => {
                v51 = (a1.wrapping_add(8_i64));
                let _ = memcpy(&[(v51.wrapping_add((792_i64.wrapping_mul(v50)))), src, 792_i64]);
                v52 = (v50.wrapping_add(1_i64));
                let _ = ((a1.wrapping_add(16_i64)), (v50.wrapping_add(1_i64)));
                v53 = v50;
                _pc = if ((v50.wrapping_add(1_i64)) <= v50) { 33 } else { 35 };
            }
            33 => {
                _pc = 34;
            }
            34 => {
                let _ = sub_172658(&[v53, v52, 0_i64]);
                _pc = 35;
            }
            35 => {
                result = (792_i64.wrapping_mul(v50));
                let _ = ((v51.wrapping_add((result.wrapping_add(248_i64)))), 1_i64);
                let _ = ((v51.wrapping_add((result.wrapping_add(252_i64)))), (v40 as i64));
                return result;
            }
            36 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xfacee0 | source=crates/kr-sim/src/world/manager.rs:1281 | blocks=204 | chunks=6
#[allow(dead_code)]
struct LocalsFACEE0 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: f64,
    cosx: f64,
    i: i64,
    result: i64,
    sinx: f64,
    v10: u64,
    v100: f64,
    v101: i8,
    v102: f64,
    v103: f64,
    v104: f64,
    v105: f64,
    v106: f64,
    v107: f64,
    v108: f64,
    v109: f64,
    v11: i64,
    v110: f64,
    v111: f64,
    v112: i64,
    v113: f64,
    v117: i64,
    v118: f64,
    v119: f64,
    v120: f64,
    v121: i32,
    v123: f64,
    v124: f64,
    v125: f64,
    v126: f64,
    v127: i64,
    v128: i64,
    v129: f64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: f64,
    v133: f64,
    v134: f64,
    v135: f64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: f64,
    v143: f64,
    v144: f64,
    v145: f64,
    v148: i64,
    v149: i64,
    v15: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: u64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: u64,
    v165: u64,
    v166: i64,
    v167: i32,
    v168: i32,
    v169: i64,
    v17: i64,
    v170: f64,
    v171: f64,
    v172: f64,
    v173: i128,
    v174: i64,
    v175: i64,
    v176: i128,
    v177: i64,
    v178: i128,
    v179: i128,
    v180: i128,
    v181: i128,
    v182: i64,
    v183: i128,
    v184: i32,
    v185: i32,
    v186: i64,
    v187: i32,
    v188: i128,
    v189: i128,
    v19: i64,
    v190: i64,
    v191: i8,
    v192: i16,
    v193: i8,
    v194: i16,
    v195: i64,
    v196: i128,
    v197: i32,
    v198: i8,
    v199: i32,
    v20: i64,
    v201: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: f64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: u64,
    v33: i64,
    v34: i32,
    v35: i8,
    v36: i64,
    v37: i64,
    v38: i8,
    v39: i8,
    v40: f64,
    v41: bool,
    v42: f64,
    v43: f64,
    v44: f64,
    v45: f64,
    v46: f64,
    v47: f64,
    v48: f64,
    v49: f64,
    v50: f64,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: f64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: u64,
    v61: i32,
    v62: i8,
    v63: i8,
    v64: i64,
    v65: i32,
    v66: i32,
    v67: i16,
    v68: i64,
    v69: i64,
    v70: f64,
    v71: f64,
    v72: u64,
    v73: u32,
    v74: i64,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: i64,
    v8: u64,
    v80: i64,
    v81: i8,
    v82: i64,
    v83: i8,
    v84: i8,
    v85: i64,
    v86: i64,
    v87: f64,
    v88: i64,
    v89: i128,
    v9: u64,
    v90: f64,
    v91: i8,
    v93: f64,
    v94: f64,
    v95: f64,
    v96: f64,
    v98: f64,
    v99: f64,
    xa: f64,
    xb: f64,
    _ret: i64,
}

// split-helper 1/6 | addr=0xfacee0 | source=crates/kr-sim/src/world/manager.rs:1281 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_facee0_part0(l: &mut LocalsFACEE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v11 = l.a2;
            l.v13 = ((!(_mm_cmpeq_sd(&[0_i64, (l.a2.wrapping_add(920_i64))]).wrapping_add(0_i64))) & (l.a2.wrapping_add(920_i64)));
            return Some(if (0_i64 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v111 = ((l.a5 as i64) as f64);
            l.v108 = ((l.a4 as i64) as f64);
            l.v105 = ((l.a3 as i64) as f64);
            l.v128 = l.v13;
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            l.v13 = l.v128;
            l.a3 = ((l.v105 as i64) as f64);
            l.a4 = ((l.v108 as i64) as f64);
            l.a5 = ((l.v111 as i64) as f64);
            return Some(2);
        }
        2 => {
            l.v14 = 0_i64;
            return Some(if (l.v13 >= ((0.0_f64).to_bits() as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v14 = l.v13;
            return Some(4);
        }
        4 => {
            l.v15 = -1_i64;
            return Some(if (l.v13 > ((1.844674407370955e19_f64).to_bits() as i64)) { 5 } else { 6 });
        }
        5 => {
            l.v14 = -1_i64;
            return Some(6);
        }
        6 => {
            l.v16 = (l.v14 as u64);
            return Some(if (l.v13 < 0_i64) { 7 } else { 8 });
        }
        7 => {
            l.v16 = (-1_i64 as u64);
            return Some(8);
        }
        8 => {
            return Some(if ((((l.v13 & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) >= 1023_i64) { 9 } else { 10 });
        }
        9 => {
            l.v16 = (-1_i64 as u64);
            return Some(10);
        }
        10 => {
            return Some(if ((l.v13.wrapping_sub(1_i64)) < 4503599627370495_i64) { 11 } else { 12 });
        }
        11 => {
            l.v16 = (l.v14 as u64);
            return Some(12);
        }
        12 => {
            return Some(if ((l.v13 & 9223372036854775807_i64) == 0_i64) { 13 } else { 14 });
        }
        13 => {
            l.v16 = (l.v14 as u64);
            return Some(14);
        }
        14 => {
            l.v91 = (((l.a1.wrapping_add(1076_i64)) & (if ((l.v16 as i64) < 0_i64) { 1_i64 } else { 0_i64 })) as i8);
            l.v112 = l.a1;
            return Some(if ((l.v91 as i64) == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(145);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v17 = (0_i64.wrapping_add((2696_i64.wrapping_mul((l.v16 as i64)))));
            l.v9 = (1_i64 as u64);
            l.v130 = l.v11;
            l.v109 = ((l.a5 as i64) as f64);
            l.v106 = ((l.a4 as i64) as f64);
            l.v103 = ((l.a3 as i64) as f64);
            l.v126 = (l.v13 as f64);
            return Some(if ((l.v17.wrapping_add(2016_i64)) == -1_i64) { 18 } else { 20 });
        }
        18 => {
            l.v121 = (0_i64 as i32);
            return Some(22);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v121 = (0_i64 as i32);
            let _ = (0_i64, (l.v17.wrapping_add(2032_i64)));
            return Some(if (0_i64 == 0_i64) { 21 } else { 24 });
        }
        21 => {
            return Some(22);
        }
        22 => {
            let _ = (0_i64, 0_i64);
            return Some(29);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v19 = (l.v17.wrapping_add(2024_i64));
            l.v20 = malloc(&[(l.v17.wrapping_add(2032_i64))]);
            return Some(if (l.v20 == 0_i64) { 25 } else { 28 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_16c973(&[1_i64, 0_i64]);
            return Some(202);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v9 = (l.v20 as u64);
            let _ = memcpy(&[l.v20, l.v19, 0_i64]);
            l.a1 = l.v112;
            return Some(29);
        }
        29 => {
            let _ = (0_i64, 0_i64);
            l.v201 = (l.v9 as i64);
            let _ = (0_i64, 0_i64);
            l.v101 = ((l.v17.wrapping_add(2648_i64)) as i8);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v148, 0_i64, 0_i64]);
            l.v141 = (l.v148.wrapping_add(0_i64));
            l.v140 = (l.v148.wrapping_add(1_i64));
            l.v139 = (l.v148.wrapping_add(2_i64));
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v149, 0_i64, 0_i64]);
            let _ = (0_i64, (l.v149.wrapping_add(0_i64)));
            l.v21 = (l.v149.wrapping_add(1_i64));
            return Some(if ((l.v11.wrapping_add(1018_i64)) == 0_i64) { 30 } else { 32 });
        }
        30 => {
            l.v22 = (l.v149.wrapping_add(2_i64));
            return Some(38);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v22 = 0_i64;
            l.v23 = malloc(&[7_i64]);
            return Some(if (l.v23 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(26);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v24 = l.v23;
            let _ = ((l.v23.wrapping_add(3_i64)), 1953264993_i64);
            let _ = (l.v23, 1634100580_i64);
            l.v121 = (1_i64 as i32);
            return Some(if ((0_i64.wrapping_sub(1_i64)) <= -3_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = free(&[l.v21]);
            return Some(37);
        }
        37 => {
            let _ = (0_i64, 0_i64);
            l.v21 = l.v24;
            return Some(38);
        }
        38 => {
            l.v25 = ((l.a8 as i64) as f64);
            l.v129 = ((l.v17.wrapping_add(1016_i64)) as f64);
            return Some(if ((l.v129 as i64) == ((0.0_f64).to_bits() as i64)) { 39 } else { 40 });
        }
        39 => {
            l.v129 = (((60.0_f64).to_bits() as i64) as f64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xfacee0 | source=crates/kr-sim/src/world/manager.rs:1281 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_facee0_part1(l: &mut LocalsFACEE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v17.wrapping_add(1008_i64)) == 0_i64) { 41 } else { 42 });
        }
        41 => {
            l.v129 = (((60.0_f64).to_bits() as i64) as f64);
            return Some(42);
        }
        42 => {
            l.v26 = (l.v17.wrapping_add(2624_i64));
            l.v138 = l.v22;
            l.v137 = l.v21;
            let _ = (0_i64, 0_i64);
            return Some(if (l.v26 == 0_i64) { 43 } else { 53 });
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v38 = (0_i64 as i8);
            l.v39 = ((l.v101 as i64) as i8);
            return Some(if ((l.v17.wrapping_add(288_i64)) == 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(106);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v40 = ((l.v17.wrapping_add(296_i64)) as f64);
            return Some(if ((l.a6 as i64) != ((0.0_f64).to_bits() as i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(110);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(108);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.i = (l.v17.wrapping_add(2632_i64));
            return Some(54);
        }
        54 => {
            return Some(if true { 55 } else { 102 });
        }
        55 => {
            l.v27 = (l.v26.wrapping_add(360_i64));
            l.v117 = l.v26;
            l.v131 = (l.v26.wrapping_add(626_i64));
            l.v28 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v131))));
            l.v29 = -1_i64;
            return Some(57);
        }
        56 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(54);
        }
        57 => {
            return Some(if (l.v28 == 0_i64) { 58 } else { 60 });
        }
        58 => {
            l.v29 = l.v131;
            return Some(98);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v30 = (l.v27.wrapping_add(24_i64));
            l.v31 = ((l.v27.wrapping_add(16_i64)) as u64);
            l.v32 = (((l.v31 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v31 as i64) >= 10_i64) { 61 } else { 62 });
        }
        61 => {
            l.v31 = (10_i64 as u64);
            return Some(62);
        }
        62 => {
            l.v33 = ((l.v32 as i64).wrapping_neg());
            l.v34 = (memcmp(&[0_i64, (l.v27.wrapping_add(8_i64)), (l.v31 as i64)]) as i32);
            l.v25 = ((l.a8 as i64) as f64);
            return Some(if ((l.v34 as i64) != 0_i64) { 63 } else { 64 });
        }
        63 => {
            l.v33 = (l.v34 as i64);
            return Some(64);
        }
        64 => {
            l.v35 = (((if (l.v33 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v33 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            l.v28 = (l.v28 as i64).wrapping_sub(24_i64);
            l.v27 = l.v30;
            return Some(if ((l.v35 as i64) == 1_i64) { 57 } else { 65 });
        }
        65 => {
            return Some(if ((l.v35 as i64) == 0_i64) { 66 } else { 97 });
        }
        66 => {
            l.v36 = (32_i64.wrapping_mul(l.v29));
            l.v37 = (l.v36.wrapping_add(l.v117));
            l.a1 = l.v112;
            return Some(match (l.v117.wrapping_add(l.v36)) {
                0_i64 => 68, /* unrecovered variant at 0xfacee0 */
                1_i64 => 70, /* unrecovered variant at 0xfacee0 */
                2_i64 => 75, /* unrecovered variant at 0xfacee0 */
                3_i64 => 86, /* unrecovered variant at 0xfacee0 */
                _ => 91, /* unrecovered default arm at 0xfacee0 */
            });
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(44);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v38 = ((l.v37.wrapping_add(1_i64)) as i8);
            l.v39 = ((l.v101 as i64) as i8);
            return Some(if ((l.v17.wrapping_add(288_i64)) != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(48);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(106);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v86 = (l.v37.wrapping_add(8_i64));
            l.v39 = ((l.v101 as i64) as i8);
            return Some(if (l.v86 != 0_i64) { 76 } else { 80 });
        }
        76 => {
            return Some(if (l.v86 == 1_i64) { 77 } else { 78 });
        }
        77 => {
            l.v87 = ((l.v37.wrapping_add(16_i64)) as f64);
            return Some(79);
        }
        78 => {
            l.v87 = ((l.v37.wrapping_add(16_i64)) as f64);
            return Some(79);
        }
        79 => {
            return Some(81);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xfacee0 | source=crates/kr-sim/src/world/manager.rs:1281 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_facee0_part2(l: &mut LocalsFACEE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v89 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v37.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v87 = (((_mm_unpackhi_pd(&[(l.v89 as i64), (l.v89 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v89 as i64).wrapping_add(0_i64)))) as f64);
            return Some(81);
        }
        81 => {
            l.v38 = ((if ((l.v87 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v17.wrapping_add(288_i64)) == 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(106);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(48);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v38 = ((if ((l.v37.wrapping_add(24_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            l.v39 = ((l.v101 as i64) as i8);
            return Some(if ((l.v17.wrapping_add(288_i64)) != 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(48);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(106);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v38 = (1_i64 as i8);
            l.a1 = l.v112;
            l.v39 = ((l.v101 as i64) as i8);
            return Some(if ((l.v17.wrapping_add(288_i64)) != 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(48);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(106);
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
            l.a1 = l.v112;
            return Some(if (l.i == 0_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(102);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v26 = (l.v117.wrapping_add(((8_i64.wrapping_mul(l.v29)).wrapping_add(632_i64))));
            return Some(54);
        }
        102 => {
            l.v38 = (0_i64 as i8);
            l.v39 = ((l.v101 as i64) as i8);
            return Some(if ((l.v17.wrapping_add(288_i64)) != 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(48);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v40 = (0_i64 as f64);
            return Some(if ((l.a6 as i64) == ((0.0_f64).to_bits() as i64)) { 107 } else { 109 });
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.a6 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(if ((l.a7 as i64) == ((0.0_f64).to_bits() as i64)) { 111 } else { 115 });
        }
        111 => {
            l.a7 = (((0.0_f64).to_bits() as i64) as f64);
            l.v41 = ((if ((l.v39 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v39 as i64) != 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(117);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(127);
        }
        115 => {
            l.v41 = ((if ((l.v39 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v39 as i64) != 0_i64) { 116 } else { 126 });
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v40 = (((l.v40 as i64).wrapping_add((l.v40 as i64))) as f64);
            return Some(if (!((l.v41 as i64) != 0_i64)) { 118 } else { 120 });
        }
        118 => {
            return Some(131);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xfacee0 | source=crates/kr-sim/src/world/manager.rs:1281 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_facee0_part3(l: &mut LocalsFACEE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let asin = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.a7 = (((l.a7 as i64).wrapping_add(((-1.570796326794897_f64).to_bits() as i64))) as f64);
            l.v42 = (((0.0_f64).to_bits() as i64) as f64);
            l.v118 = ((l.v40 as i64) as f64);
            return Some(if ((l.v25 as i64) != ((0.0_f64).to_bits() as i64)) { 122 } else { 124 });
        }
        122 => {
            return Some(135);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(133);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(if ((l.v41 as i64) != 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(121);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v42 = (((1.570796326794897_f64).to_bits() as i64) as f64);
            l.v118 = ((l.v40 as i64) as f64);
            return Some(if ((l.v25 as i64) == ((0.0_f64).to_bits() as i64)) { 132 } else { 134 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v25 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v98 = (((l.v25 as i64).wrapping_sub((l.v42 as i64))) as f64);
            l.v8 = ((l.v17.wrapping_add(2664_i64)) as u64);
            let _ = sincos(&[(l.a6 as i64), (l.sinx as i64), (l.cosx as i64)]);
            l.v123 = ((l.sinx as i64) as f64);
            l.xb = ((l.cosx as i64) as f64);
            let _ = sincos(&[(l.a7 as i64), (l.v143 as i64), (l.v142 as i64)]);
            l.v93 = ((l.v143 as i64) as f64);
            l.v119 = ((l.v142 as i64) as f64);
            let _ = sincos(&[(l.v98 as i64), (l.v145 as i64), (l.v144 as i64)]);
            l.v43 = ((((l.v123 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.xb as i64).wrapping_add(((0.0_f64).to_bits() as i64))))) as f64);
            l.v113 = (((((0.0_f64).to_bits() as i64).wrapping_sub((l.v123 as i64))).wrapping_add(((l.xb as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))) as f64);
            l.v44 = ((((l.v123 as i64).wrapping_mul((l.v93 as i64))).wrapping_add((((l.xb as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v119 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))))) as f64);
            l.v45 = (((l.v93 as i64).wrapping_mul(((-0.0_f64).to_bits() as i64))) as f64);
            l.v46 = ((((l.v123 as i64).wrapping_mul((l.v119 as i64))).wrapping_add((((l.xb as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v93 as i64).wrapping_mul(((-0.0_f64).to_bits() as i64))))))) as f64);
            l.v102 = ((((l.v93 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v119 as i64).wrapping_add(((0.0_f64).to_bits() as i64))))) as f64);
            l.v132 = (((((0.0_f64).to_bits() as i64).wrapping_sub((l.v93 as i64))).wrapping_add(((l.v119 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))) as f64);
            l.v94 = ((((l.v93 as i64).wrapping_mul((l.xb as i64))).wrapping_add((((l.v119 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v123 as i64).wrapping_mul(((-0.0_f64).to_bits() as i64))))))) as f64);
            l.v99 = ((l.v145 as i64) as f64);
            l.xa = ((((l.xb as i64).wrapping_mul((l.v119 as i64))).wrapping_add((((l.v123 as i64).wrapping_mul(((-0.0_f64).to_bits() as i64))).wrapping_add((l.v45 as i64))))) as f64);
            l.v135 = ((l.v43 as i64) as f64);
            l.v134 = ((l.v44 as i64) as f64);
            l.v133 = ((l.v46 as i64) as f64);
            l.v124 = (((((0.0_f64).to_bits() as i64).wrapping_mul((l.v44 as i64))).wrapping_add((((l.v43 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((l.v46 as i64))))) as f64);
            l.v120 = ((l.v144 as i64) as f64);
            l.v47 = (asin(&[fmin(&[((1.0_f64).to_bits() as i64), fmax(&[((-1.0_f64).to_bits() as i64), (l.v124 as i64)])])]) as f64);
            l.v48 = (fabs(&[(l.v124 as i64)]) as f64);
            l.v125 = ((l.v47 as i64) as f64);
            return Some(if ((l.v48 as i64) >= ((0.9999999000000001_f64).to_bits() as i64)) { 136 } else { 137 });
        }
        136 => {
            l.v53 = (atan2(&[(((l.xa as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((((l.v94 as i64).wrapping_mul((l.v120 as i64))).wrapping_sub(((l.v113 as i64).wrapping_mul((l.v99 as i64))))))), (((l.v132 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((((l.v102 as i64).wrapping_mul((l.v120 as i64))).wrapping_sub(((l.v99 as i64).wrapping_mul(((0.0_f64).to_bits() as i64)))))))]) as f64);
            l.v52 = (((0.0_f64).to_bits() as i64) as f64);
            l.v51 = ((l.v53 as i64) as f64);
            return Some(138);
        }
        137 => {
            l.v95 = (atan2(&[(((l.v132 as i64).wrapping_add((((l.v102 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((0.0_f64).to_bits() as i64))))).wrapping_neg()), ((l.xa as i64).wrapping_add((((l.v94 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v113 as i64).wrapping_mul(((0.0_f64).to_bits() as i64)))))))]) as f64);
            l.v49 = (atan2(&[(((((l.v120 as i64).wrapping_mul((l.v134 as i64))).wrapping_sub(((l.v135 as i64).wrapping_mul((l.v99 as i64))))).wrapping_add(((l.v133 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))).wrapping_neg()), (((l.v99 as i64).wrapping_mul((l.v134 as i64))).wrapping_add((((l.v135 as i64).wrapping_mul((l.v120 as i64))).wrapping_add(((l.v133 as i64).wrapping_mul(((0.0_f64).to_bits() as i64)))))))]) as f64);
            l.v51 = ((l.v95 as i64) as f64);
            l.v52 = ((l.v49 as i64) as f64);
            return Some(138);
        }
        138 => {
            l.v11 = l.v130;
            l.a4 = ((l.v106 as i64) as f64);
            l.v54 = (((l.v106 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v55 = (l.a1.wrapping_add(808_i64));
            l.a5 = ((l.v109 as i64) as f64);
            l.a3 = ((l.v103 as i64) as f64);
            l.v15 = -1_i64;
            let _ = (l.v13, (l.v126 as i64));
            return Some(if (l.v55 == (l.a1.wrapping_add(792_i64))) { 139 } else { 140 });
        }
        139 => {
            l.v100 = ((l.v52 as i64) as f64);
            l.v96 = ((l.v51 as i64) as f64);
            let _ = sub_1c9730(&[(l.a1.wrapping_add(792_i64)), (l.v103 as i64), (l.v106 as i64), (l.v109 as i64), (l.v50 as i64), (l.v126 as i64), (l.v52 as i64)]);
            l.v54 = (((l.v106 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v51 = ((l.v96 as i64) as f64);
            l.v52 = ((l.v100 as i64) as f64);
            let _ = (l.v13, (l.v126 as i64));
            l.v15 = -1_i64;
            l.a3 = ((l.v103 as i64) as f64);
            l.a4 = ((l.v106 as i64) as f64);
            l.a5 = ((l.v109 as i64) as f64);
            return Some(140);
        }
        140 => {
            l.v56 = (l.a1.wrapping_add(800_i64));
            l.v57 = (1320_i64.wrapping_mul(l.v55));
            let _ = ((l.v56.wrapping_add(l.v57)), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(64_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(80_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(96_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(112_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(144_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(160_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(176_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(192_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(208_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(224_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(240_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(256_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(272_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(288_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(304_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(320_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(336_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(352_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(368_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(400_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(416_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(432_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(448_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(464_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(480_i64)))), 1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(488_i64)))), (l.v129 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(496_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(512_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(528_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(544_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(560_i64)))), l.v141);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(568_i64)))), l.v140);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(576_i64)))), l.v139);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(584_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(592_i64)))), l.v137);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(600_i64)))), l.v138);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(608_i64)))), -1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(632_i64)))), -1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(776_i64)))), -1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(848_i64)))), -1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(872_i64)))), -1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(896_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(904_i64)))), (l.v121 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(908_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(912_i64)))), (l.v8 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(916_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(928_i64)))), 11585730115534849_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(936_i64)))), -1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(968_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(984_i64)))), 4607182418800017408_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1120_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1104_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1088_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1072_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1056_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1040_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1024_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1008_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(992_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1136_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1144_i64)))), 4294967295_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1152_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1154_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1156_i64)))), (l.v38 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1157_i64)))), 16777216_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1161_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1163_i64)))), 1_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1164_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1169_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1177_i64)))), 2207613190145_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1192_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1224_i64)))), (l.a3 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1232_i64)))), (l.v54 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1240_i64)))), (l.a5 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1248_i64)))), (l.v51 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1256_i64)))), (l.v125 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1264_i64)))), (l.v52 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1272_i64)))), (l.v118 as i64));
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1280_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1288_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1296_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v56.wrapping_add((l.v57.wrapping_add(1312_i64)))), 2817_i64);
            l.v9 = ((l.v55.wrapping_add(1_i64)) as u64);
            let _ = ((l.a1.wrapping_add(808_i64)), (l.v9 as i64));
            l.v10 = (((l.v9 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v9 as i64) <= (l.v10 as i64)) { 141 } else { 142 });
        }
        141 => {
            let _ = sub_172658(&[((l.v9 as i64).wrapping_sub(1_i64)), (l.v9 as i64), 0_i64]);
            return Some(142);
        }
        142 => {
            let _ = (((l.a1.wrapping_add(800_i64)).wrapping_add(((1320_i64.wrapping_mul((l.v10 as i64))).wrapping_add(1312_i64)))), 0_i64);
            return Some(if (0_i64 != 0_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = free(&[l.v201]);
            let _ = (l.v13, (l.v126 as i64));
            l.v15 = -1_i64;
            l.a3 = ((l.v103 as i64) as f64);
            l.a4 = ((l.v106 as i64) as f64);
            l.a5 = ((l.v109 as i64) as f64);
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(if (((l.v11.wrapping_add(360_i64)) != 3_i64) || (({ l.v9 = ((l.v11.wrapping_add(384_i64)) as u64); (l.v9 as i64) }) == 0_i64)) { 146 } else { 159 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v61 = (fmin(&[fmax(&[l.v13, ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v62 = (((l.v11.wrapping_add(1015_i64)) ^ 1_i64) as i8);
            l.v63 = ((l.v11.wrapping_add(995_i64)) as i8);
            l.v64 = (l.v11.wrapping_add(640_i64));
            l.v65 = (fmin(&[fmax(&[(l.v11.wrapping_add(648_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v66 = (fmin(&[fmax(&[(l.v11.wrapping_add(656_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v67 = ((l.v11.wrapping_add(1016_i64)) as i16);
            l.v169 = (l.a1.wrapping_add(16_i64));
            l.v170 = ((l.a3 as i64) as f64);
            l.v171 = (((l.a4 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v172 = ((l.a5 as i64) as f64);
            l.v173 = (0_i64 as i128);
            l.v174 = 4616189618054758400_i64;
            let _ = (0_i64, 0_i64);
            l.v152 = 0_i64;
            l.v153 = 0_i64;
            l.v154 = 0_i64;
            l.v159 = -1_i64;
            l.v155 = 0_i64;
            l.v184 = (0_i64 as i32);
            l.v175 = l.v64;
            l.v156 = 0_i64;
            l.v157 = 0_i64;
            l.v176 = (0_i64 as i128);
            l.v177 = 0_i64;
            l.v185 = ((l.v66 as i64) as i32);
            l.v189 = (0_i64 as i128);
            l.v160 = -1_i64;
            l.v186 = 0_i64;
            l.v178 = (0_i64 as i128);
            l.v179 = (0_i64 as i128);
            l.v190 = 0_i64;
            l.v167 = (1_i64 as i32);
            l.v168 = ((l.v61 as i64) as i32);
            l.v191 = ((l.v62 as i64) as i8);
            l.v192 = ((l.v67 as i64) as i16);
            l.v193 = ((l.v63 as i64) as i8);
            l.v187 = ((l.v65 as i64) as i32);
            l.v194 = (0_i64 as i16);
            l.v161 = -1_i64;
            l.v180 = (0_i64 as i128);
            l.v158 = 0_i64;
            l.v181 = (0_i64 as i128);
            l.v182 = 0_i64;
            let _ = memset(&[l.v195, 0_i64, 0_i64]);
            l.v162 = -1_i64;
            l.v188 = (0_i64 as i128);
            l.v196 = (0_i64 as i128);
            l.v163 = l.v15;
            l.v164 = ((l.v8 as i64) as u64);
            l.v165 = ((l.v9 as i64) as u64);
            l.v183 = (0_i64 as i128);
            l.v197 = (0_i64 as i32);
            l.v198 = (0_i64 as i8);
            l.v166 = -1_i64;
            l.v199 = (-16776704_i64 as i32);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1072_i64))]); 0_i64 });
            let _ = sub_fb4c00(&[0_i64, 0_i64]);
            l.v68 = (l.a1.wrapping_add(16_i64));
            return Some(if (l.v68 == l.a1) { 148 } else { 149 });
        }
        148 => {
            let _ = sub_1c96c0(&[l.a1]);
            return Some(149);
        }
        149 => {
            l.v69 = (l.a1.wrapping_add(8_i64));
            let _ = memcpy(&[(l.v69.wrapping_add((792_i64.wrapping_mul(l.v68)))), 0_i64, 792_i64]);
            l.v72 = ((l.v68.wrapping_add(1_i64)) as u64);
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v72 as i64));
            l.v73 = (((l.v72 as i64).wrapping_sub(1_i64)) as u32);
            return Some(if ((l.v91 as i64) != 0_i64) { 150 } else { 155 });
        }
        150 => {
            return Some(if ((l.v72 as i64) <= (l.v73 as i64)) { 151 } else { 152 });
        }
        151 => {
            let _ = sub_172658(&[(l.v73 as i64), (l.v72 as i64), 0_i64]);
            return Some(152);
        }
        152 => {
            l.v74 = (792_i64.wrapping_mul((l.v73 as i64)));
            let _ = ((l.v69.wrapping_add((l.v74.wrapping_add(224_i64)))), 1_i64);
            let _ = ((l.v69.wrapping_add((l.v74.wrapping_add(228_i64)))), (l.v10 as i64));
            l.v75 = ((l.a1.wrapping_add(808_i64)) as u64);
            return Some(if ((l.v75 as i64) <= (l.v10 as i64)) { 153 } else { 154 });
        }
        153 => {
            let _ = sub_172658(&[(l.v10 as i64), (l.v75 as i64), 0_i64]);
            return Some(154);
        }
        154 => {
            l.v76 = (l.a1.wrapping_add(800_i64));
            l.v77 = (1320_i64.wrapping_mul((l.v10 as i64)));
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1288_i64)))), 1_i64);
            let _ = ((l.v76.wrapping_add((l.v77.wrapping_add(1292_i64)))), (l.v73 as i64));
            return Some(155);
        }
        155 => {
            l.v78 = (l.a1.wrapping_add(400_i64));
            return Some(if (l.v78 == (l.a1.wrapping_add(384_i64))) { 156 } else { 157 });
        }
        156 => {
            let _ = sub_44f42a(&[(l.a1.wrapping_add(384_i64)), (l.v70 as i64), (l.v71 as i64)]);
            return Some(157);
        }
        157 => {
            l.result = (l.a1.wrapping_add(392_i64));
            let _ = ((l.result.wrapping_add((4_i64.wrapping_mul(l.v78)))), (l.v73 as i64));
            let _ = ((l.a1.wrapping_add(400_i64)), (l.v78.wrapping_add(1_i64)));
            l._ret = l.result;
            return None;
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v58 = (l.v11.wrapping_add(376_i64));
            return Some(if ((l.v9 as i64) == 1_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xfacee0 | source=crates/kr-sim/src/world/manager.rs:1281 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_facee0_part4(l: &mut LocalsFACEE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb6270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v59 = 0_i64;
            l.v60 = (0_i64 as u64);
            return Some(185);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v59 = 0_i64;
            l.v60 = (0_i64 as u64);
            return Some(163);
        }
        163 => {
            l.v81 = ((l.v58.wrapping_add(l.v59)) as i8);
            l.v80 = 1_i64;
            l.v82 = 1_i64;
            return Some(if ((l.v81 as i64) < 0_i64) { 164 } else { 174 });
        }
        164 => {
            return Some(if ((l.v81 as i64) >= 192_i64) { 165 } else { 169 });
        }
        165 => {
            l.v82 = (2_i64.wrapping_sub((if ((l.v81 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            l.v83 = ((l.v58.wrapping_add((l.v59.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v83 as i64) >= 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(182);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(173);
        }
        169 => {
            l.v82 = 0_i64;
            l.v83 = ((l.v58.wrapping_add((l.v59.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v83 as i64) >= 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(182);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(178);
        }
        174 => {
            l.v83 = ((l.v58.wrapping_add((l.v59.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v83 as i64) >= 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(182);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(if ((l.v83 as i64) >= 192_i64) { 179 } else { 180 });
        }
        179 => {
            l.v80 = (2_i64.wrapping_sub((if ((l.v83 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(181);
        }
        180 => {
            l.v80 = 0_i64;
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v60 = ((l.v60 as i64).wrapping_add((l.v80.wrapping_add(l.v82))) as u64);
            l.v59 = (l.v59 as i64).wrapping_add(2_i64);
            return Some(if (((l.v9 as i64) & 9223372036854775806_i64) != l.v59) { 163 } else { 183 });
        }
        183 => {
            return Some(if (((l.v9 as i64) & 1_i64) != 0_i64) { 184 } else { 191 });
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v84 = ((l.v58.wrapping_add(l.v59)) as i8);
            l.v85 = 1_i64;
            return Some(if ((l.v84 as i64) < 0_i64) { 186 } else { 190 });
        }
        186 => {
            return Some(if ((l.v84 as i64) >= 192_i64) { 187 } else { 188 });
        }
        187 => {
            l.v85 = (2_i64.wrapping_sub((if ((l.v84 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(189);
        }
        188 => {
            l.v85 = 0_i64;
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v60 = ((l.v60 as i64).wrapping_add(l.v85) as u64);
            return Some(191);
        }
        191 => {
            return Some(if ((l.v60 as i64) > 70_i64) { 192 } else { 194 });
        }
        192 => {
            l.a1 = l.v112;
            return Some(147);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v127 = l.v13;
            l.v104 = ((l.a3 as i64) as f64);
            l.v107 = ((l.a4 as i64) as f64);
            l.v110 = ((l.a5 as i64) as f64);
            return Some(if (sub_fb6270(&[l.v58, (l.v9 as i64)]) == 0_i64) { 195 } else { 198 });
        }
        195 => {
            l.a1 = l.v112;
            l.a5 = ((l.v110 as i64) as f64);
            l.a4 = ((l.v107 as i64) as f64);
            l.a3 = ((l.v104 as i64) as f64);
            l.v15 = -1_i64;
            return Some(196);
        }
        196 => {
            l.v13 = l.v127;
            return Some(147);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v88 = malloc(&[(l.v9 as i64)]);
            return Some(if (l.v88 != 0_i64) { 199 } else { 201 });
        }
        199 => {
            l.v8 = (l.v88 as u64);
            let _ = memcpy(&[l.v88, l.v58, (l.v9 as i64)]);
            l.v15 = (l.v9 as i64);
            l.a1 = l.v112;
            l.a5 = ((l.v110 as i64) as f64);
            l.a4 = ((l.v107 as i64) as f64);
            l.a3 = ((l.v104 as i64) as f64);
            return Some(196);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xfacee0 | source=crates/kr-sim/src/world/manager.rs:1281 | blocks=200..204
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_facee0_part5(l: &mut LocalsFACEE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_fae3d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v90 = (sub_16c973(&[1_i64, (l.v9 as i64)]) as f64);
            l._ret = sub_fae3d0(&[(l.v90 as i64)]);
            return None;
        }
        203 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfacee0 | size=5345B | source=crates/kr-sim/src/world/manager.rs:1281
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_facee0(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64) -> i64 {
    let mut l = LocalsFACEE0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        cosx: 0.0_f64,
        i: 0_i64,
        result: 0_i64,
        sinx: 0.0_f64,
        v10: 0_u64,
        v100: 0.0_f64,
        v101: 0_i8,
        v102: 0.0_f64,
        v103: 0.0_f64,
        v104: 0.0_f64,
        v105: 0.0_f64,
        v106: 0.0_f64,
        v107: 0.0_f64,
        v108: 0.0_f64,
        v109: 0.0_f64,
        v11: 0_i64,
        v110: 0.0_f64,
        v111: 0.0_f64,
        v112: 0_i64,
        v113: 0.0_f64,
        v117: 0_i64,
        v118: 0.0_f64,
        v119: 0.0_f64,
        v120: 0.0_f64,
        v121: 0_i32,
        v123: 0.0_f64,
        v124: 0.0_f64,
        v125: 0.0_f64,
        v126: 0.0_f64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0.0_f64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0.0_f64,
        v133: 0.0_f64,
        v134: 0.0_f64,
        v135: 0.0_f64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0.0_f64,
        v143: 0.0_f64,
        v144: 0.0_f64,
        v145: 0.0_f64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_u64,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_i32,
        v168: 0_i32,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0.0_f64,
        v171: 0.0_f64,
        v172: 0.0_f64,
        v173: 0_i128,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i128,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i128,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_i128,
        v184: 0_i32,
        v185: 0_i32,
        v186: 0_i64,
        v187: 0_i32,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i8,
        v192: 0_i16,
        v193: 0_i8,
        v194: 0_i16,
        v195: 0_i64,
        v196: 0_i128,
        v197: 0_i32,
        v198: 0_i8,
        v199: 0_i32,
        v20: 0_i64,
        v201: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i32,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i8,
        v39: 0_i8,
        v40: 0.0_f64,
        v41: false,
        v42: 0.0_f64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0.0_f64,
        v46: 0.0_f64,
        v47: 0.0_f64,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v50: 0.0_f64,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_u64,
        v61: 0_i32,
        v62: 0_i8,
        v63: 0_i8,
        v64: 0_i64,
        v65: 0_i32,
        v66: 0_i32,
        v67: 0_i16,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0.0_f64,
        v71: 0.0_f64,
        v72: 0_u64,
        v73: 0_u32,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i8,
        v82: 0_i64,
        v83: 0_i8,
        v84: 0_i8,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0.0_f64,
        v88: 0_i64,
        v89: 0_i128,
        v9: 0_u64,
        v90: 0.0_f64,
        v91: 0_i8,
        v93: 0.0_f64,
        v94: 0.0_f64,
        v95: 0.0_f64,
        v96: 0.0_f64,
        v98: 0.0_f64,
        v99: 0.0_f64,
        xa: 0.0_f64,
        xb: 0.0_f64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_facee0_part0(&mut l, _pc),
            1 => sub_facee0_part1(&mut l, _pc),
            2 => sub_facee0_part2(&mut l, _pc),
            3 => sub_facee0_part3(&mut l, _pc),
            4 => sub_facee0_part4(&mut l, _pc),
            5 => sub_facee0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xfaf460 | size=1899B | source=crates/kr-sim/src/world/manager.rs:1353
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_faf460(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: i128, mut a8: i128, mut a9: f64, mut a10: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: i64 = 0_i64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i32 = 0_i32;
    let mut v22: f64 = 0.0_f64;
    let mut v23: i64 = 0_i64;
    let mut v24: i8 = 0_i8;
    let mut v25: u64 = 0_u64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: i64 = 0_i64;
    let mut v28: bool = false;
    let mut v29: u64 = 0_u64;
    let mut v30: u64 = 0_u64;
    let mut v31: u64 = 0_u64;
    let mut v32: bool = false;
    let mut v33: bool = false;
    let mut v34: u64 = 0_u64;
    let mut v35: u64 = 0_u64;
    let mut v36: bool = false;
    let mut v37: u64 = 0_u64;
    let mut v38: i8 = 0_i8;
    let mut v39: u64 = 0_u64;
    let mut v40: f64 = 0.0_f64;
    let mut v41: f64 = 0.0_f64;
    let mut v42: i128 = 0_i128;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v47: f64 = 0.0_f64;
    let mut v48: f64 = 0.0_f64;
    let mut v49: f64 = 0.0_f64;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v49 = ((a10 as i64) as f64);
                v51 = ((a7 as i64) as i128);
                v48 = ((a6 as i64) as f64);
                v47 = ((a5 as i64) as f64);
                v50 = ((a8 as i64) as i128);
                _pc = if ((a1.wrapping_add(1076_i64)) != 0_i64) { 1 } else { 13 };
            }
            1 => {
                v13 = malloc(&[11_i64]);
                _pc = if (v13 != 0_i64) { 2 } else { 11 };
            }
            2 => {
                let _ = qmemcpy(&[v13, ("objective_4".as_ptr() as i64), 11_i64]);
                v15 = (a1.wrapping_add(808_i64));
                a10 = ((v49 as i64) as f64);
                a7 = ((v51 as i64) as i128);
                a6 = ((v48 as i64) as f64);
                a5 = ((v47 as i64) as f64);
                v16 = ((a4 as i64) as f64);
                a8 = ((v50 as i64) as i128);
                _pc = if (v15 == (a1.wrapping_add(792_i64))) { 3 } else { 4 };
            }
            3 => {
                v45 = v13;
                let _ = sub_1c9730(&[(a1.wrapping_add(792_i64)), (v14 as i64), (v47 as i64), (v48 as i64), ((v51 as i64).wrapping_add(0_i64)), ((v50 as i64).wrapping_add(0_i64)), (a4 as i64)]);
                a8 = ((v50 as i64) as i128);
                v16 = ((a4 as i64) as f64);
                a5 = ((v47 as i64) as f64);
                a6 = ((v48 as i64) as f64);
                a7 = ((v51 as i64) as i128);
                a10 = ((v49 as i64) as f64);
                v13 = v45;
                _pc = 4;
            }
            4 => {
                v17 = (a1.wrapping_add(800_i64));
                v18 = (1320_i64.wrapping_mul(v15));
                let _ = ((v17.wrapping_add(v18)), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(32_i64)))), 1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(80_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(96_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(112_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(128_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(160_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(176_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(192_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(208_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(224_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(40_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(240_i64)))), 1_i64);
                a2 = 4607182418800017408_i64;
                let _ = ((v17.wrapping_add((v18.wrapping_add(248_i64)))), 4607182418800017408_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(256_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(272_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(288_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(304_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(320_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(336_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(352_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(368_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(400_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(416_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(432_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(448_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(464_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(480_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(496_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(512_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(528_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(544_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(560_i64)))), 11_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(568_i64)))), v13);
                let _ = ((v17.wrapping_add((v18.wrapping_add(576_i64)))), 11_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(584_i64)))), -1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(608_i64)))), -1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(632_i64)))), -1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(776_i64)))), -1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(848_i64)))), -1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(872_i64)))), -1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(896_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(904_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(912_i64)))), 72010598505775105_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(920_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(928_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(936_i64)))), -1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(968_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(984_i64)))), 4607182418800017408_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1120_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1104_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1088_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1072_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1056_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1040_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1024_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1008_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(992_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1136_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1144_i64)))), 4294967295_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1152_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1154_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1156_i64)))), 1_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1157_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1161_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1163_i64)))), 65793_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1167_i64)))), 257_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1175_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1169_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1183_i64)))), 513_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1192_i64)))), 2_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1200_i64)))), (v16 as i64));
                let _ = ((v17.wrapping_add((v18.wrapping_add(1208_i64)))), (a5 as i64));
                let _ = ((v17.wrapping_add((v18.wrapping_add(1216_i64)))), (a6 as i64));
                let _ = ((v17.wrapping_add((v18.wrapping_add(1224_i64)))), ((a7 as i64).wrapping_add(0_i64)));
                let _ = ((v17.wrapping_add((v18.wrapping_add(1232_i64)))), 4617315517961601024_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1240_i64)))), ((a8 as i64).wrapping_add(0_i64)));
                let _ = ((v17.wrapping_add((v18.wrapping_add(1248_i64)))), 257_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1252_i64)))), 257_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1288_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1296_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1304_i64)))), 0_i64);
                let _ = ((v17.wrapping_add((v18.wrapping_add(1312_i64)))), 1025_i64);
                v11 = ((v15.wrapping_add(1_i64)) as u64);
                let _ = ((a1.wrapping_add(808_i64)), (v11 as i64));
                v10 = (((v11 as i64).wrapping_sub(1_i64)) as u64);
                _pc = if ((v11 as i64) > (v10 as i64)) { 5 } else { 10 };
            }
            5 => {
                v19 = (a1.wrapping_add(800_i64));
                v20 = (1320_i64.wrapping_mul((v10 as i64)));
                let _ = ((v19.wrapping_add((v20.wrapping_add(1312_i64)))), 0_i64);
                a3 = ((a1.wrapping_add(256_i64)) as u64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1296_i64)))), 1_i64);
                let _ = ((v19.wrapping_add((v20.wrapping_add(1300_i64)))), (a3 as i64));
                v21 = (1_i64 as i32);
                v22 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = if ((a10 as i64) == ((0.0_f64).to_bits() as i64)) { 6 } else { 8 };
            }
            6 => {
                _pc = 15;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 38;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 12;
            }
            11 => {
                let _ = sub_16c973(&[1_i64, 11_i64]);
                _pc = 12;
            }
            12 => {
                let _ = sub_172658(&[(v10 as i64), (v11 as i64), 0_i64]);
                _pc = 13;
            }
            13 => {
                v16 = ((a4 as i64) as f64);
                v21 = (0_i64 as i32);
                v22 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = if ((a10 as i64) == ((0.0_f64).to_bits() as i64)) { 14 } else { 37 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v23 = (a1.wrapping_add(256_i64));
                _pc = if (v23 == 0_i64) { 16 } else { 18 };
            }
            16 => {
                v23 = 0_i64;
                v25 = (0_i64 as u64);
                _pc = 45;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                a2 = (a1.wrapping_add(248_i64));
                _pc = if (((80_i64.wrapping_mul(v23)).wrapping_sub(80_i64)) >= 80_i64) { 19 } else { 29 };
            }
            19 => {
                a3 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((80_i64.wrapping_mul(v23)).wrapping_sub(80_i64)).wrapping_div(_d) } }) as u64);
                v29 = ((((a3 as i64).wrapping_add(1_i64)) & -2_i64) as u64);
                v24 = (0_i64 as i8);
                v25 = (0_i64 as u64);
                _pc = 20;
            }
            20 => {
                v30 = ((a2.wrapping_add(8_i64)) as u64);
                v31 = (((v25 as i64).wrapping_add((if ((v30 as i64) == (v25 as i64)) { 1_i64 } else { 0_i64 }))) as u64);
                v32 = ((if ((v30 as i64) <= (v25 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v33 = ((if ((v30 as i64) > (v25 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v34 = (((v30 as i64).wrapping_add(1_i64)) as u64);
                _pc = if (!((v32 as i64) != 0_i64)) { 21 } else { 22 };
            }
            21 => {
                v31 = ((v34 as i64) as u64);
                _pc = 22;
            }
            22 => {
                v35 = ((a2.wrapping_add(88_i64)) as u64);
                v25 = (((v31 as i64).wrapping_add((if ((v35 as i64) == (v31 as i64)) { 1_i64 } else { 0_i64 }))) as u64);
                v32 = ((if ((v35 as i64) <= (v31 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v36 = ((if ((v35 as i64) > (v31 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
                v37 = (((v35 as i64).wrapping_add(1_i64)) as u64);
                _pc = if (!((v32 as i64) != 0_i64)) { 23 } else { 24 };
            }
            23 => {
                v25 = ((v37 as i64) as u64);
                _pc = 24;
            }
            24 => {
                a2 = (a2 as i64).wrapping_add(160_i64);
                v24 = (((v24 as i64) | (if (((v36 as i64) != 0_i64) || ((v33 as i64) != 0_i64)) { 1_i64 } else { 0_i64 })) as i8);
                v29 = ((v29 as i64).wrapping_sub(2_i64) as u64);
                _pc = if ((v29 as i64) != 0_i64) { 20 } else { 25 };
            }
            25 => {
                _pc = if (((a3 as i64) & 1_i64) != 0_i64) { 26 } else { 28 };
            }
            26 => {
                _pc = 33;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 30;
            }
            29 => {
                v24 = (0_i64 as i8);
                v25 = (0_i64 as u64);
                _pc = 30;
            }
            30 => {
                v38 = ((v24 as i64) as i8);
                v39 = ((a2.wrapping_add(8_i64)) as u64);
                a3 = (((v39 as i64).wrapping_add(1_i64)) as u64);
                a2 = ((v25 as i64).wrapping_add((if ((v39 as i64) == (v25 as i64)) { 1_i64 } else { 0_i64 })));
                _pc = if ((v39 as i64) > (v25 as i64)) { 31 } else { 32 };
            }
            31 => {
                a2 = ((v39 as i64).wrapping_add(1_i64));
                _pc = 32;
            }
            32 => {
                v24 = (((v38 as i64) | (if ((v39 as i64) > (v25 as i64)) { 1_i64 } else { 0_i64 })) as i8);
                v25 = (a2 as u64);
                _pc = 33;
            }
            33 => {
                _pc = if (((v24 as i64) & 1_i64) == 0_i64) { 34 } else { 35 };
            }
            34 => {
                v25 = ((a1.wrapping_add(256_i64)) as u64);
                _pc = 35;
            }
            35 => {
                _pc = 45;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                v26 = (sub_1fa2550(&[(a10 as i64)]) as f64);
                a8 = ((v50 as i64) as i128);
                v16 = ((a4 as i64) as f64);
                a5 = ((v47 as i64) as f64);
                a6 = ((v48 as i64) as f64);
                a7 = ((v51 as i64) as i128);
                v22 = (fmin(&[((10.0_f64).to_bits() as i64), fmax(&[((1.0_f64).to_bits() as i64), (v26 as i64)])]) as f64);
                a3 = ((v22 as i64) as u64);
                _pc = if ((v22 as i64) < ((0.0_f64).to_bits() as i64)) { 39 } else { 40 };
            }
            39 => {
                a3 = (0_i64 as u64);
                _pc = 40;
            }
            40 => {
                v27 = -1_i64;
                _pc = if ((v22 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 41 } else { 42 };
            }
            41 => {
                v27 = (a3 as i64);
                _pc = 42;
            }
            42 => {
                v28 = ((if (v27 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v25 = ((v27.wrapping_sub(1_i64)) as u64);
                _pc = if ((v28 as i64) != 0_i64) { 43 } else { 44 };
            }
            43 => {
                v25 = (0_i64 as u64);
                _pc = 44;
            }
            44 => {
                v23 = (a1.wrapping_add(256_i64));
                _pc = 45;
            }
            45 => {
                _pc = if (v23 == (a1.wrapping_add(240_i64))) { 46 } else { 47 };
            }
            46 => {
                let _ = sub_1cb820(&[(a1.wrapping_add(240_i64)), a2, (a3 as i64), (v22 as i64), (a5 as i64), (a6 as i64), ((a7 as i64).wrapping_add(0_i64)), ((a8 as i64).wrapping_add(0_i64)), (v16 as i64)]);
                a8 = ((v50 as i64) as i128);
                v16 = ((a4 as i64) as f64);
                a5 = ((v47 as i64) as f64);
                a6 = ((v48 as i64) as f64);
                a7 = ((v51 as i64) as i128);
                _pc = 47;
            }
            47 => {
                v40 = ((v49 as i64) as f64);
                v41 = (((a5 as i64).wrapping_add(((a9 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))) as f64);
                v42 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(a7 as i64), (a8 as i64)]), 0_i64]) as i128);
                _pc = if ((v49 as i64) == ((0.0_f64).to_bits() as i64)) { 48 } else { 49 };
            }
            48 => {
                v40 = (((0.0_f64).to_bits() as i64) as f64);
                _pc = 49;
            }
            49 => {
                result = (a1.wrapping_add(248_i64));
                v44 = (80_i64.wrapping_mul(v23));
                let _ = ((result.wrapping_add(v44)), (v21 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(4_i64)))), (v10 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(8_i64)))), (v25 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(16_i64)))), (v16 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(24_i64)))), (v41 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(32_i64)))), (a6 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(40_i64)))), (v42 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(56_i64)))), ((a9 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))));
                let _ = ((result.wrapping_add((v44.wrapping_add(64_i64)))), (v40 as i64));
                let _ = ((result.wrapping_add((v44.wrapping_add(72_i64)))), 0_i64);
                let _ = ((a1.wrapping_add(256_i64)), (v23.wrapping_add(1_i64)));
                return result;
            }
            50 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf9bb80 | size=1447B | source=crates/kr-sim/src/world/manager.rs:1410
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f9bb80(mut a1: i64, mut a2: f64, mut a3: f64, mut a4: f64, mut a5: i128, mut a6: i128, mut a7: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i32 = 0_i32;
    let mut v20: f64 = 0.0_f64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v7: u64 = 0_u64;
    let mut v8: u64 = 0_u64;
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a1.wrapping_add(1076_i64)) == 0_i64) { 1 } else { 6 };
            }
            1 => {
                v18 = (a1.wrapping_add(352_i64));
                v19 = (0_i64 as i32);
                _pc = if (v18 != (a1.wrapping_add(336_i64))) { 2 } else { 4 };
            }
            2 => {
                _pc = 18;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 16;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v32 = ((a6 as i64) as i128);
                v30 = ((a2 as i64) as f64);
                v24 = ((a3 as i64) as f64);
                v26 = ((a4 as i64) as f64);
                v34 = ((a5 as i64) as i128);
                v28 = ((a7 as i64) as f64);
                v10 = malloc(&[11_i64]);
                _pc = if (v10 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                let _ = sub_16c973(&[1_i64, 11_i64]);
                _pc = 13;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = qmemcpy(&[v10, ("objective_b".as_ptr() as i64), 11_i64]);
                a3 = ((v24 as i64) as f64);
                v12 = (((v24 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                v13 = (a1.wrapping_add(808_i64));
                a7 = ((v28 as i64) as f64);
                a5 = ((v34 as i64) as i128);
                a4 = ((v26 as i64) as f64);
                a6 = ((v32 as i64) as i128);
                _pc = if (v13 == (a1.wrapping_add(792_i64))) { 10 } else { 11 };
            }
            10 => {
                v23 = v10;
                let _ = sub_1c9730(&[(a1.wrapping_add(792_i64)), (v11 as i64), (v24 as i64), (v26 as i64), ((v34 as i64).wrapping_add(0_i64)), ((v32 as i64).wrapping_add(0_i64)), (v28 as i64)]);
                v12 = (((v24 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
                a6 = ((v32 as i64) as i128);
                a3 = ((v24 as i64) as f64);
                a4 = ((v26 as i64) as f64);
                a5 = ((v34 as i64) as i128);
                a7 = ((v28 as i64) as f64);
                v10 = v23;
                _pc = 11;
            }
            11 => {
                v14 = (a1.wrapping_add(800_i64));
                v15 = (1320_i64.wrapping_mul(v13));
                let _ = ((v14.wrapping_add(v15)), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(16_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(32_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(48_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(64_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(80_i64)))), 1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(88_i64)))), 4543979261917470057_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(96_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(112_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(128_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(144_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(160_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(176_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(192_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(208_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(224_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(240_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(256_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(272_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(288_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(304_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(320_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(336_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(352_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(368_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(400_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(416_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(432_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(448_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(464_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(480_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(496_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(512_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(528_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(544_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(560_i64)))), 11_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(568_i64)))), v10);
                let _ = ((v14.wrapping_add((v15.wrapping_add(576_i64)))), 11_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(584_i64)))), -1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(608_i64)))), -1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(632_i64)))), -1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(776_i64)))), -1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(848_i64)))), -1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(872_i64)))), -1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(896_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(904_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(912_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(920_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(928_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(936_i64)))), -1_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(968_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(984_i64)))), 4607182418800017408_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1120_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1104_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1088_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1072_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1056_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1040_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1024_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1008_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(992_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1136_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1144_i64)))), 4294967295_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1152_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1154_i64)))), 281474976776192_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1162_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1166_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1182_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1184_i64)))), 2_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1192_i64)))), 2_i64);
                a2 = ((v30 as i64) as f64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1200_i64)))), (v30 as i64));
                let _ = ((v14.wrapping_add((v15.wrapping_add(1208_i64)))), (v12 as i64));
                let _ = ((v14.wrapping_add((v15.wrapping_add(1216_i64)))), (a4 as i64));
                let _ = ((v14.wrapping_add((v15.wrapping_add(1224_i64)))), ((a5 as i64).wrapping_add(0_i64)));
                let _ = ((v14.wrapping_add((v15.wrapping_add(1232_i64)))), (a7 as i64));
                let _ = ((v14.wrapping_add((v15.wrapping_add(1240_i64)))), ((a6 as i64).wrapping_add(0_i64)));
                let _ = ((v14.wrapping_add((v15.wrapping_add(1248_i64)))), 257_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1252_i64)))), 257_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1288_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1296_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1304_i64)))), 0_i64);
                let _ = ((v14.wrapping_add((v15.wrapping_add(1312_i64)))), 1537_i64);
                v7 = ((v13.wrapping_add(1_i64)) as u64);
                let _ = ((a1.wrapping_add(808_i64)), (v7 as i64));
                v8 = (((v7 as i64).wrapping_sub(1_i64)) as u64);
                _pc = if ((v7 as i64) <= (v8 as i64)) { 12 } else { 14 };
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = sub_172658(&[(v8 as i64), (v7 as i64), 0_i64]);
                _pc = 14;
            }
            14 => {
                v16 = (a1.wrapping_add(800_i64));
                v17 = (1320_i64.wrapping_mul((v8 as i64)));
                let _ = ((v16.wrapping_add((v17.wrapping_add(1312_i64)))), 0_i64);
                v18 = (a1.wrapping_add(352_i64));
                let _ = ((v16.wrapping_add((v17.wrapping_add(1296_i64)))), 1_i64);
                let _ = ((v16.wrapping_add((v17.wrapping_add(1300_i64)))), v18);
                v19 = (1_i64 as i32);
                _pc = if (v18 == (a1.wrapping_add(336_i64))) { 15 } else { 17 };
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v29 = ((a7 as i64) as f64);
                v35 = ((a5 as i64) as i128);
                v27 = ((a4 as i64) as f64);
                v25 = ((a3 as i64) as f64);
                v31 = ((a2 as i64) as f64);
                v33 = ((a6 as i64) as i128);
                let _ = sub_1cb470(&[(a1.wrapping_add(336_i64))]);
                a6 = ((v33 as i64) as i128);
                a2 = ((v31 as i64) as f64);
                a3 = ((v25 as i64) as f64);
                a4 = ((v27 as i64) as f64);
                a5 = ((v35 as i64) as i128);
                a7 = ((v29 as i64) as f64);
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v20 = (((a7 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
                result = (a1.wrapping_add(344_i64));
                v22 = (56_i64.wrapping_mul(v18));
                let _ = ((result.wrapping_add(v22)), (v19 as i64));
                let _ = ((result.wrapping_add((v22.wrapping_add(4_i64)))), (v8 as i64));
                let _ = ((result.wrapping_add((v22.wrapping_add(8_i64)))), (a2 as i64));
                let _ = ((result.wrapping_add((v22.wrapping_add(16_i64)))), ((a3 as i64).wrapping_add((v20 as i64))));
                let _ = ((result.wrapping_add((v22.wrapping_add(24_i64)))), (a4 as i64));
                let _ = ((result.wrapping_add((v22.wrapping_add(32_i64)))), _mm_mul_pd(&[_mm_unpacklo_pd(&[(a5 as i64), (a6 as i64)]), 0_i64]));
                let _ = ((result.wrapping_add((v22.wrapping_add(48_i64)))), (v20 as i64));
                let _ = ((a1.wrapping_add(352_i64)), (v18.wrapping_add(1_i64)));
                return result;
            }
            19 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=296 | chunks=8
#[allow(dead_code)]
struct LocalsFAFBD0 {
    a1: i64,
    a10: f64,
    a11: f64,
    a2: i64,
    a3: i64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: f64,
    a9: f64,
    ptr: i64,
    ptra: i64,
    s2: i64,
    src: i64,
    v100: i64,
    v101: i8,
    v102: bool,
    v103: i128,
    v104: f64,
    v105: f64,
    v106: f64,
    v107: i64,
    v108: bool,
    v109: i64,
    v11: i64,
    v110: i8,
    v111: i64,
    v112: bool,
    v113: i128,
    v114: f64,
    v115: f64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: f64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: u32,
    v125: u64,
    v126: u64,
    v127: i64,
    v128: i64,
    v129: i64,
    v130: i64,
    v132: f64,
    v133: f64,
    v134: f64,
    v135: f64,
    v136: f64,
    v137: i128,
    v138: i128,
    v139: i128,
    v140: f64,
    v141: u64,
    v142: f64,
    v144: i64,
    v15: i64,
    v153: i64,
    v154: i32,
    v155: i64,
    v156: f64,
    v157: f64,
    v158: f64,
    v159: f64,
    v16: i64,
    v160: f64,
    v161: f64,
    v162: i64,
    v163: f64,
    v164: f64,
    v165: i128,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i128,
    v17: i64,
    v170: u64,
    v171: i128,
    v172: i128,
    v173: i32,
    v174: i32,
    v175: i32,
    v176: i128,
    v177: i32,
    v178: i32,
    v179: i32,
    v18: f64,
    v180: i8,
    v181: i8,
    v182: i8,
    v183: i8,
    v184: i8,
    v185: i8,
    v186: bool,
    v187: i32,
    v188: i16,
    v189: i8,
    v19: f64,
    v190: i16,
    v191: i8,
    v192: i8,
    v193: i8,
    v194: i32,
    v195: i16,
    v196: i8,
    v197: i32,
    v198: i16,
    v199: i8,
    v20: f64,
    v200: i128,
    v201: i16,
    v202: u8,
    v203: i8,
    v204: i32,
    v205: i8,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: f64,
    v210: i64,
    v211: i64,
    v212: f64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: f64,
    v220: i64,
    v221: i64,
    v222: f64,
    v223: i64,
    v224: i32,
    v225: i8,
    v226: i8,
    v227: bool,
    v228: i8,
    v229: i8,
    v23: u64,
    v230: i8,
    v231: i8,
    v232: bool,
    v233: i64,
    v235: u64,
    v24: f64,
    v25: i64,
    v26: f64,
    v27: f64,
    v28: f64,
    v29: f64,
    v30: f64,
    v31: f64,
    v32: f64,
    v33: f64,
    v34: f64,
    v35: f64,
    v36: f64,
    v37: f64,
    v38: f64,
    v39: f64,
    v40: f64,
    v41: f64,
    v42: f64,
    v43: i128,
    v44: f64,
    v45: i128,
    v46: f64,
    v47: i64,
    v48: f64,
    v49: i128,
    v50: i64,
    v51: f64,
    v52: i128,
    v53: i128,
    v54: f64,
    v55: i128,
    v56: f64,
    v57: i128,
    v58: i128,
    v59: f64,
    v60: u64,
    v61: f64,
    v62: i8,
    v63: u8,
    v64: i64,
    v65: u64,
    v66: i64,
    v67: f64,
    v68: i8,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i8,
    v73: bool,
    v74: i8,
    v75: i64,
    v76: f64,
    v77: f64,
    v78: i64,
    v79: i64,
    v80: i8,
    v81: i64,
    v82: i64,
    v83: f64,
    v84: f64,
    v85: i64,
    v86: i8,
    v87: i8,
    v88: i8,
    v89: i8,
    v90: f64,
    v91: f64,
    v92: i8,
    v93: i32,
    v94: i64,
    v95: i64,
    v96: f64,
    v97: bool,
    v98: f64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part0(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v15 = (l.a2.wrapping_add(160_i64));
            return Some(if ((l.v15 == -1_i64) || ((l.a2.wrapping_add(176_i64)) == 0_i64)) { 1 } else { 7 });
        }
        1 => {
            l.v16 = malloc(&[6_i64]);
            return Some(if (l.v16 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            let _ = sub_16c973(&[1_i64, 6_i64]);
            return Some(171);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v17 = l.v16;
            let _ = ((l.v16.wrapping_add(2_i64)), 12383_i64);
            let _ = (l.v16, 1819042167_i64);
            return Some(if (l.v15 > 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = free(&[(l.a2.wrapping_add(168_i64))]);
            return Some(6);
        }
        6 => {
            let _ = ((l.a2.wrapping_add(160_i64)), 6_i64);
            let _ = ((l.a2.wrapping_add(168_i64)), l.v17);
            let _ = ((l.a2.wrapping_add(176_i64)), 6_i64);
            return Some(7);
        }
        7 => {
            l.v18 = ((l.a2.wrapping_add(528_i64)) as f64);
            l.v19 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v18 as i64) == ((0.0_f64).to_bits() as i64)) { 8 } else { 9 });
        }
        8 => {
            l.v18 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(9);
        }
        9 => {
            return Some(if ((l.v18 as i64) >= ((0.0_f64).to_bits() as i64)) { 10 } else { 13 });
        }
        10 => {
            l.v19 = ((l.v18 as i64) as f64);
            return Some(if ((l.v18 as i64) > ((1.0_f64).to_bits() as i64)) { 11 } else { 12 });
        }
        11 => {
            l.v19 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v20 = (((l.v19 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v20 as i64) != 0_i64) { 14 } else { 17 });
        }
        14 => {
            l.v132 = ((l.v20 as i64) as f64);
            l.v21 = (sub_1fa22b0(&[(l.v20 as i64)]) as f64);
            l.v20 = ((l.v21 as i64) as f64);
            return Some(if (((l.v132 as i64).wrapping_sub((l.v21 as i64))) >= ((0.5_f64).to_bits() as i64)) { 15 } else { 16 });
        }
        15 => {
            l.v20 = (((l.v21 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = ((l.a2.wrapping_add(528_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v20 as i64).wrapping_div(_d) } }));
            l.v22 = ((l.a2.wrapping_add(704_i64)) as f64);
            l.v23 = (-4597049319638433792_i64 as u64);
            return Some(if ((l.v22 as i64) >= ((-20.0_f64).to_bits() as i64)) { 18 } else { 21 });
        }
        18 => {
            l.v23 = ((l.a2.wrapping_add(704_i64)) as u64);
            return Some(if ((l.v22 as i64) > ((20.0_f64).to_bits() as i64)) { 19 } else { 20 });
        }
        19 => {
            l.v23 = (4626322717216342016_i64 as u64);
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = ((l.a2.wrapping_add(704_i64)), (l.v23 as i64));
            l.v24 = ((l.a2.wrapping_add(776_i64)) as f64);
            l.v25 = 4613937818241073152_i64;
            return Some(if ((l.v24 as i64) >= ((3.0_f64).to_bits() as i64)) { 22 } else { 25 });
        }
        22 => {
            l.v25 = (l.a2.wrapping_add(776_i64));
            return Some(if ((l.v24 as i64) > ((64.0_f64).to_bits() as i64)) { 23 } else { 24 });
        }
        23 => {
            l.v25 = 4634204016564240384_i64;
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = ((l.a2.wrapping_add(776_i64)), l.v25);
            l.v26 = ((l.a2.wrapping_add(784_i64)) as f64);
            l.v27 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v26 as i64) == ((0.0_f64).to_bits() as i64)) { 26 } else { 27 });
        }
        26 => {
            l.v26 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(27);
        }
        27 => {
            return Some(if ((l.v26 as i64) >= ((0.0_f64).to_bits() as i64)) { 28 } else { 31 });
        }
        28 => {
            l.v27 = ((l.v26 as i64) as f64);
            return Some(if ((l.v26 as i64) > ((1.0_f64).to_bits() as i64)) { 29 } else { 30 });
        }
        29 => {
            l.v27 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v28 = (((l.v27 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v28 as i64) != 0_i64) { 32 } else { 35 });
        }
        32 => {
            l.v133 = ((l.v28 as i64) as f64);
            l.v29 = (sub_1fa22b0(&[(l.v28 as i64)]) as f64);
            l.v28 = ((l.v29 as i64) as f64);
            return Some(if (((l.v133 as i64).wrapping_sub((l.v29 as i64))) >= ((0.5_f64).to_bits() as i64)) { 33 } else { 34 });
        }
        33 => {
            l.v28 = (((l.v29 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = ((l.a2.wrapping_add(784_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v28 as i64).wrapping_div(_d) } }));
            l.v30 = ((l.a2.wrapping_add(792_i64)) as f64);
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v30 as i64) == ((0.0_f64).to_bits() as i64)) { 36 } else { 37 });
        }
        36 => {
            l.v30 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(37);
        }
        37 => {
            return Some(if ((l.v30 as i64) >= ((0.0_f64).to_bits() as i64)) { 38 } else { 41 });
        }
        38 => {
            l.v31 = ((l.v30 as i64) as f64);
            return Some(if ((l.v30 as i64) > ((1.0_f64).to_bits() as i64)) { 39 } else { 40 });
        }
        39 => {
            l.v31 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part1(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v32 = (((l.v31 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v32 as i64) != 0_i64) { 42 } else { 45 });
        }
        42 => {
            l.v134 = ((l.v32 as i64) as f64);
            l.v33 = (sub_1fa22b0(&[(l.v32 as i64)]) as f64);
            l.v32 = ((l.v33 as i64) as f64);
            return Some(if (((l.v134 as i64).wrapping_sub((l.v33 as i64))) >= ((0.5_f64).to_bits() as i64)) { 43 } else { 44 });
        }
        43 => {
            l.v32 = (((l.v33 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = ((l.a2.wrapping_add(792_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v32 as i64).wrapping_div(_d) } }));
            l.v34 = ((l.a2.wrapping_add(800_i64)) as f64);
            l.v35 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v34 as i64) == ((0.0_f64).to_bits() as i64)) { 46 } else { 47 });
        }
        46 => {
            l.v34 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v34 as i64) >= ((0.0_f64).to_bits() as i64)) { 48 } else { 51 });
        }
        48 => {
            l.v35 = ((l.v34 as i64) as f64);
            return Some(if ((l.v34 as i64) > ((360.0_f64).to_bits() as i64)) { 49 } else { 50 });
        }
        49 => {
            l.v35 = (((360.0_f64).to_bits() as i64) as f64);
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v36 = (((l.v35 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v36 as i64) != 0_i64) { 52 } else { 55 });
        }
        52 => {
            l.v135 = ((l.v36 as i64) as f64);
            l.v37 = (sub_1fa22b0(&[(l.v36 as i64)]) as f64);
            l.v36 = ((l.v37 as i64) as f64);
            return Some(if (((l.v135 as i64).wrapping_sub((l.v37 as i64))) >= ((0.5_f64).to_bits() as i64)) { 53 } else { 54 });
        }
        53 => {
            l.v36 = (((l.v37 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = ((l.a2.wrapping_add(800_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v36 as i64).wrapping_div(_d) } }));
            l.v38 = ((l.a2.wrapping_add(808_i64)) as f64);
            return Some(if ((l.v38 as i64) == ((0.0_f64).to_bits() as i64)) { 56 } else { 57 });
        }
        56 => {
            l.v38 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(57);
        }
        57 => {
            l.v39 = (((0.1_f64).to_bits() as i64) as f64);
            return Some(if ((l.v38 as i64) >= ((0.1_f64).to_bits() as i64)) { 58 } else { 61 });
        }
        58 => {
            l.v39 = ((l.v38 as i64) as f64);
            return Some(if ((l.v38 as i64) > ((360.0_f64).to_bits() as i64)) { 59 } else { 60 });
        }
        59 => {
            l.v39 = (((360.0_f64).to_bits() as i64) as f64);
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v40 = (((l.v39 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v40 as i64) != 0_i64) { 62 } else { 65 });
        }
        62 => {
            l.v136 = ((l.v40 as i64) as f64);
            l.v41 = (sub_1fa22b0(&[(l.v40 as i64)]) as f64);
            l.v40 = ((l.v41 as i64) as f64);
            return Some(if (((l.v136 as i64).wrapping_sub((l.v41 as i64))) >= ((0.5_f64).to_bits() as i64)) { 63 } else { 64 });
        }
        63 => {
            l.v40 = (((l.v41 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = ((l.a2.wrapping_add(808_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v40 as i64).wrapping_div(_d) } }));
            l.v42 = ((l.a2.wrapping_add(584_i64)) as f64);
            l.v43 = (0_i64 as i128);
            return Some(if ((l.v42 as i64) >= ((0.0_f64).to_bits() as i64)) { 66 } else { 69 });
        }
        66 => {
            l.v43 = ((l.a2.wrapping_add(584_i64)) as i128);
            return Some(if ((l.v42 as i64) > ((1.0_f64).to_bits() as i64)) { 67 } else { 68 });
        }
        67 => {
            l.v43 = (0_i64 as i128);
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = (((l.v43 as i64).wrapping_add(0_i64)), (((l.v43 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if (((((l.v43 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 70 } else { 76 });
        }
        70 => {
            l.v137 = ((l.v43 as i64) as i128);
            let _ = (((l.v43 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((l.v43 as i64).wrapping_add(0_i64))]));
            return Some(if ((((l.v137 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v43 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 71 } else { 72 });
        }
        71 => {
            let _ = (((l.v43 as i64).wrapping_add(0_i64)), (((l.v43 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(75);
        }
        72 => {
            return Some(if (((if (((l.v43 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v137 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = (((l.v43 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = ((l.a2.wrapping_add(584_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v43 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v44 = ((l.a2.wrapping_add(592_i64)) as f64);
            l.v45 = (0_i64 as i128);
            return Some(if ((l.v44 as i64) >= ((0.0_f64).to_bits() as i64)) { 77 } else { 80 });
        }
        77 => {
            l.v45 = ((l.a2.wrapping_add(592_i64)) as i128);
            return Some(if ((l.v44 as i64) > ((1.0_f64).to_bits() as i64)) { 78 } else { 79 });
        }
        78 => {
            l.v45 = (0_i64 as i128);
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part2(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = (((l.v45 as i64).wrapping_add(0_i64)), (((l.v45 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if (((((l.v45 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 81 } else { 87 });
        }
        81 => {
            l.v138 = ((l.v45 as i64) as i128);
            let _ = (((l.v45 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((l.v45 as i64).wrapping_add(0_i64))]));
            return Some(if ((((l.v138 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v45 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 82 } else { 83 });
        }
        82 => {
            let _ = (((l.v45 as i64).wrapping_add(0_i64)), (((l.v45 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(86);
        }
        83 => {
            return Some(if (((if (((l.v45 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v138 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 84 } else { 85 });
        }
        84 => {
            let _ = (((l.v45 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = ((l.a2.wrapping_add(592_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v45 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v46 = ((l.a2.wrapping_add(600_i64)) as f64);
            l.v47 = 0_i64;
            return Some(if ((l.v46 as i64) >= ((0.0_f64).to_bits() as i64)) { 88 } else { 91 });
        }
        88 => {
            l.v47 = (l.a2.wrapping_add(600_i64));
            return Some(if ((l.v46 as i64) > ((360.0_f64).to_bits() as i64)) { 89 } else { 90 });
        }
        89 => {
            l.v47 = 4645040803167600640_i64;
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = ((l.a2.wrapping_add(600_i64)), l.v47);
            return Some(if ((l.a2.wrapping_add(64_i64)) == 1_i64) { 92 } else { 124 });
        }
        92 => {
            l.v48 = ((l.a2.wrapping_add(72_i64)) as f64);
            return Some(if ((l.v48 as i64) != ((0.0_f64).to_bits() as i64)) { 93 } else { 123 });
        }
        93 => {
            let _ = (((l.v49 as i64).wrapping_add(0_i64)), sub_1fa2550(&[(l.v48 as i64)]));
            l.v50 = 0_i64;
            let _ = ((l.v51 as i64), ((!(_mm_cmpeq_sd(&[(l.v49 as i64), 0_i64]).wrapping_add(0_i64))) & ((l.v49 as i64).wrapping_add(0_i64))));
            return Some(if ((l.v51 as i64) >= ((0.0_f64).to_bits() as i64)) { 94 } else { 97 });
        }
        94 => {
            l.v50 = (l.v51 as i64);
            return Some(if ((l.v51 as i64) > ((100.0_f64).to_bits() as i64)) { 95 } else { 96 });
        }
        95 => {
            l.v50 = 4636737291354636288_i64;
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = ((l.a2.wrapping_add(64_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(72_i64)), l.v50);
            l.v52 = ((l.a2.wrapping_add(88_i64)) as i128);
            l.v53 = (0_i64 as i128);
            return Some(if (((l.v52 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 98 } else { 117 });
        }
        98 => {
            l.v52 = (0_i64 as i128);
            return Some(if ((l.a2.wrapping_add(80_i64)) != 0_i64) { 99 } else { 116 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(if (((l.v52 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 101 } else { 111 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (((l.v53 as i64).wrapping_add(0_i64)).wrapping_mul(((10.0_f64).to_bits() as i64))));
            return Some(if (((((l.v53 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 103 } else { 109 });
        }
        103 => {
            l.v139 = ((l.v53 as i64) as i128);
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((l.v53 as i64).wrapping_add(0_i64))]));
            return Some(if ((((l.v139 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v53 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 104 } else { 105 });
        }
        104 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), (((l.v53 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(108);
        }
        105 => {
            return Some(if (((if (((l.v53 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v139 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 106 } else { 107 });
        }
        106 => {
            let _ = (((l.v53 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = ((l.a2.wrapping_add(80_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(88_i64)), (({ let _d = ((10.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v53 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(125);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v53 = ((l.v52 as i64) as i128);
            return Some(if (((l.v52 as i64).wrapping_add(0_i64)) > ((10.0_f64).to_bits() as i64)) { 113 } else { 114 });
        }
        113 => {
            l.v53 = (0_i64 as i128);
            return Some(114);
        }
        114 => {
            return Some(102);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(121);
        }
        117 => {
            return Some(if ((l.a2.wrapping_add(80_i64)) != 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(100);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part3(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v52 = (0_i64 as i128);
            return Some(112);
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
            l.v54 = ((l.a2.wrapping_add(616_i64)) as f64);
            return Some(if (0_i64 != 0_i64) { 126 } else { 130 });
        }
        126 => {
            let _ = ((l.v153.wrapping_add(0_i64)), 0_i64);
            l.v233 = l.v153;
            l.v142 = ((l.v54 as i64) as f64);
            let _ = sub_225270(&[0_i64, 1_i64, l.v233, 0_i64, 0_i64]);
            l.v54 = ((l.v142 as i64) as f64);
            l.v55 = (0_i64 as i128);
            l.v56 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v142 as i64) < ((0.0_f64).to_bits() as i64)) { 127 } else { 129 });
        }
        127 => {
            return Some(137);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(134);
        }
        130 => {
            l.v55 = (0_i64 as i128);
            l.v56 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v54 as i64) < ((0.0_f64).to_bits() as i64)) { 131 } else { 133 });
        }
        131 => {
            return Some(137);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v56 = ((0_i64.wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v54 as i64) <= (l.v56 as i64)) { 135 } else { 136 });
        }
        135 => {
            l.v56 = ((l.v54 as i64) as f64);
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            let _ = ((l.a2.wrapping_add(616_i64)), (l.v56 as i64));
            l.v57 = ((l.a2.wrapping_add(544_i64)) as i128);
            return Some(if (((l.v55 as i64).wrapping_add(0_i64)) == ((l.v57 as i64).wrapping_add(0_i64))) { 138 } else { 139 });
        }
        138 => {
            l.v57 = (0_i64 as i128);
            return Some(139);
        }
        139 => {
            return Some(if (((l.v55 as i64).wrapping_add(0_i64)) <= ((l.v57 as i64).wrapping_add(0_i64))) { 140 } else { 143 });
        }
        140 => {
            l.v55 = ((l.v57 as i64) as i128);
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) > ((100.0_f64).to_bits() as i64)) { 141 } else { 142 });
        }
        141 => {
            l.v55 = (0_i64 as i128);
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = (((l.v55 as i64).wrapping_add(0_i64)), (((l.v55 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if (((l.v55 as i64).wrapping_add(0_i64)) != 0_i64) { 144 } else { 147 });
        }
        144 => {
            l.v140 = (((l.v55 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((l.v55 as i64).wrapping_add(0_i64))]));
            l.v55 = ((l.v58 as i64) as i128);
            return Some(if (((l.v140 as i64).wrapping_sub(((l.v58 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 145 } else { 146 });
        }
        145 => {
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), (((l.v58 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v55 = ((l.v58 as i64) as i128);
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = (((l.v55 as i64).wrapping_add(0_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v55 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v59 = (((0.0_f64).to_bits() as i64) as f64);
            l.v60 = (((!(_mm_cmpeq_sd(&[(l.v55 as i64), 0_i64]).wrapping_add(0_i64))) & ((l.v55 as i64).wrapping_add(0_i64))) as u64);
            let _ = ((l.a2.wrapping_add(544_i64)), (l.v60 as i64));
            l.v61 = ((l.a2.wrapping_add(536_i64)) as f64);
            l.v144 = l.a1;
            return Some(if ((l.v61 as i64) != ((0.0_f64).to_bits() as i64)) { 148 } else { 153 });
        }
        148 => {
            let _ = ((l.a2.wrapping_add(979_i64)), 1_i64);
            l.v62 = (1_i64 as i8);
            l.v63 = ((l.a2.wrapping_add(994_i64)) as u8);
            return Some(if (((l.v63 as i64) & 1_i64) == 0_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(157);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(155);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v62 = ((l.a2.wrapping_add(979_i64)) as i8);
            l.v63 = ((l.a2.wrapping_add(994_i64)) as u8);
            return Some(if (((l.v62 as i64) & (l.v63 as i64)) != 0_i64) { 154 } else { 156 });
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = ((l.a2.wrapping_add(994_i64)), 0_i64);
            l.v63 = (0_i64 as u8);
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v11 = 0_i64;
            l.v12 = (l.a2.wrapping_add(168_i64));
            return Some(if ((l.a2.wrapping_add(160_i64)) == -1_i64) { 158 } else { 159 });
        }
        158 => {
            l.v12 = (0_i64.wrapping_add(1_i64));
            return Some(159);
        }
        159 => {
            l.v15 = (l.a2.wrapping_add(176_i64));
            return Some(if ((l.a2.wrapping_add(160_i64)) != -1_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part4(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v11 = (l.a2.wrapping_add(176_i64));
            return Some(161);
        }
        161 => {
            return Some(if (l.v11 < 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(163);
        }
        163 => {
            return Some(if (l.v11 != 0_i64) { 164 } else { 173 });
        }
        164 => {
            l.v64 = malloc(&[l.v11]);
            return Some(if (l.v64 != 0_i64) { 165 } else { 170 });
        }
        165 => {
            l.src = l.v64;
            let _ = memcpy(&[l.v64, l.v12, l.v11]);
            l.v65 = (l.v15 as u64);
            l.v141 = (l.v15 as u64);
            return Some(if ((l.a2.wrapping_add(988_i64)) != 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(175);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(181);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = sub_16c973(&[1_i64, l.v15]);
            return Some(189);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.src = (0_i64.wrapping_add(1_i64));
            l.v65 = (0_i64 as u64);
            l.v141 = (0_i64 as u64);
            return Some(if ((l.a2.wrapping_add(988_i64)) != 0_i64) { 174 } else { 180 });
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v66 = l.v144;
            l.v67 = (((0.0_f64).to_bits() as i64) as f64);
            l.v68 = (1_i64 as i8);
            return Some(if ((l.v61 as i64) != ((0.0_f64).to_bits() as i64)) { 176 } else { 178 });
        }
        176 => {
            return Some(229);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(225);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v69 = (l.v144.wrapping_add(16_i64));
            return Some(if ((l.v65 as i64) == 0_i64) { 182 } else { 187 });
        }
        182 => {
            l.v71 = 1_i64;
            l.v72 = ((l.a2.wrapping_add(990_i64)) as i8);
            return Some(if ((l.a2.wrapping_add(978_i64)) != 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(193);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(196);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v12 = (l.v65 as i64);
            l.v70 = malloc(&[(l.v65 as i64)]);
            return Some(if (l.v70 == 0_i64) { 188 } else { 191 });
        }
        188 => {
            return Some(189);
        }
        189 => {
            let _ = sub_16c973(&[1_i64, l.v12]);
            return Some(290);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v71 = l.v70;
            let _ = memcpy(&[l.v70, l.src, l.v12]);
            l.v72 = ((l.a2.wrapping_add(990_i64)) as i8);
            return Some(if ((l.a2.wrapping_add(978_i64)) != 0_i64) { 192 } else { 195 });
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v73 = (1_i64 != 0_i64);
            return Some(207);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.ptr = l.v69;
            l.v74 = ((l.v72 as i64) as i8);
            let _ = sub_30bae0(&[l.v233, l.src, (l.v141 as i64), (l.v59 as i64)]);
            l.v75 = l.s2;
            return Some(if ((l.v235 as i64) < 5_i64) { 197 } else { 202 });
        }
        197 => {
            l.v73 = (0_i64 != 0_i64);
            return Some(if (l.v233 == 0_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(206);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part5(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(204);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v73 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v233 != 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(204);
        }
        204 => {
            let _ = free(&[l.v75]);
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v61 = ((l.a2.wrapping_add(536_i64)) as f64);
            l.v60 = ((l.a2.wrapping_add(544_i64)) as u64);
            l.v62 = ((l.a2.wrapping_add(979_i64)) as i8);
            l.v63 = ((l.a2.wrapping_add(994_i64)) as u8);
            l.v72 = ((l.v74 as i64) as i8);
            l.v69 = l.ptr;
            return Some(207);
        }
        207 => {
            l.v76 = ((_mm_cmpunord_sd(&[(l.a8 as i64), (l.a8 as i64)]).wrapping_add(0_i64)) as f64);
            l.v77 = (fmin(&[(l.a7 as i64), (l.a8 as i64)]) as f64);
            return Some(if ((l.v61 as i64) == ((0.0_f64).to_bits() as i64)) { 208 } else { 209 });
        }
        208 => {
            l.v61 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(209);
        }
        209 => {
            l.v78 = ((l.v76 as i64) & (l.a7 as i64));
            l.v79 = ((!(l.v76 as i64)) & (l.v77 as i64));
            l.v80 = ((l.a2.wrapping_add(986_i64)) as i8);
            return Some(if ((l.v62 as i64) == 0_i64) { 210 } else { 211 });
        }
        210 => {
            l.v80 = (0_i64 as i8);
            return Some(211);
        }
        211 => {
            l.v81 = (l.a2.wrapping_add(552_i64));
            l.v82 = 0_i64;
            return Some(if (l.v81 >= 0_i64) { 212 } else { 213 });
        }
        212 => {
            l.v82 = (l.a2.wrapping_add(552_i64));
            return Some(213);
        }
        213 => {
            let _ = ((l.v83 as i64), (l.v79 | l.v78));
            return Some(if ((((l.v81 & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) >= 1023_i64) { 214 } else { 215 });
        }
        214 => {
            l.v82 = 0_i64;
            return Some(215);
        }
        215 => {
            l.v84 = (((l.v83 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            l.v85 = (l.a2.wrapping_add(704_i64));
            l.v86 = ((l.a2.wrapping_add(982_i64)) as i8);
            l.v87 = ((l.a2.wrapping_add(983_i64)) as i8);
            l.v88 = ((l.a2.wrapping_add(984_i64)) as i8);
            l.v89 = ((l.a2.wrapping_add(985_i64)) as i8);
            l.v90 = ((l.a2.wrapping_add(104_i64)) as f64);
            l.v91 = (fmax(&[(l.a2.wrapping_add(528_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(if ((l.v81.wrapping_sub(1_i64)) >= 4503599627370495_i64) { 216 } else { 217 });
        }
        216 => {
            l.v81 = l.v82;
            return Some(217);
        }
        217 => {
            l.v92 = ((l.a2.wrapping_add(987_i64)) as i8);
            l.v93 = (fmin(&[fmax(&[(l.v90 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            return Some(if ((l.v90 as i64) == ((0.0_f64).to_bits() as i64)) { 218 } else { 219 });
        }
        218 => {
            l.v93 = (0_i64 as i32);
            return Some(219);
        }
        219 => {
            return Some(if ((l.a2.wrapping_add(96_i64)) == 0_i64) { 220 } else { 221 });
        }
        220 => {
            l.v93 = (0_i64 as i32);
            return Some(221);
        }
        221 => {
            l.v155 = l.v69;
            l.v156 = ((l.a4 as i64) as f64);
            l.v157 = (((l.a5 as i64).wrapping_add(((l.a9 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))) as f64);
            l.v158 = ((l.a6 as i64) as f64);
            l.v159 = ((l.v84 as i64) as f64);
            l.v160 = ((l.v84 as i64) as f64);
            l.v161 = (((l.a9 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            let _ = ((l.v153.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v153.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v153.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v153.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v153.wrapping_add(19_i64)), (l.v141 as i64));
            let _ = ((l.v153.wrapping_add(20_i64)), l.v71);
            let _ = ((l.v153.wrapping_add(21_i64)), (l.v141 as i64));
            let _ = ((l.v153.wrapping_add(8_i64)), 0_i64);
            l.v179 = (256_i64 as i32);
            l.v180 = ((l.v87 as i64) as i8);
            l.v173 = (0_i64 as i32);
            l.v181 = (0_i64 as i8);
            l.v162 = 0_i64;
            l.v182 = (0_i64 as i8);
            l.v183 = ((l.v72 as i64) as i8);
            l.v184 = (1_i64 as i8);
            l.v163 = ((l.v91 as i64) as f64);
            l.v164 = ((l.v61 as i64) as f64);
            l.v185 = ((l.v62 as i64) as i8);
            l.v186 = ((l.v73 as i64) != 0_i64);
            let _ = ((l.v153.wrapping_add(13_i64)), 0_i64);
            let _ = ((l.v153.wrapping_add(15_i64)), 0_i64);
            l.v174 = (0_i64 as i32);
            l.v187 = (0_i64 as i32);
            l.v188 = (0_i64 as i16);
            let _ = ((l.v153.wrapping_add(22_i64)), -1_i64);
            l.v165 = (0_i64 as i128);
            l.v166 = l.v81;
            l.v189 = ((l.v92 as i64) as i8);
            l.v175 = ((l.v93 as i64) as i32);
            l.v190 = (0_i64 as i16);
            l.v167 = l.v85;
            l.v191 = (0_i64 as i8);
            l.v192 = ((l.v86 as i64) as i8);
            l.v193 = ((l.v89 as i64) as i8);
            l.v168 = 0_i64;
            l.v154 = (0_i64 as i32);
            l.v194 = (0_i64 as i32);
            l.v195 = (0_i64 as i16);
            let _ = ((l.v153.wrapping_add(25_i64)), -1_i64);
            l.v196 = (0_i64 as i8);
            l.v169 = (0_i64 as i128);
            l.v205 = (-1_i64 as i8);
            let _ = ((l.v153.wrapping_add(17_i64)), 0_i64);
            l.v176 = (0_i64 as i128);
            l.v177 = (0_i64 as i32);
            l.v198 = (0_i64 as i16);
            l.v197 = (0_i64 as i32);
            l.v199 = ((l.v80 as i64) as i8);
            l.v170 = ((l.v60 as i64) as u64);
            l.v171 = (0_i64 as i128);
            let _ = ((l.v153.wrapping_add(28_i64)), -1_i64);
            l.v178 = (0_i64 as i32);
            l.v200 = (0_i64 as i128);
            let _ = ((l.v153.wrapping_add(31_i64)), -1_i64);
            l.v201 = (0_i64 as i16);
            l.v202 = ((l.v63 as i64) as u8);
            l.v203 = ((l.v88 as i64) as i8);
            l.v172 = (0_i64 as i128);
            let _ = ((l.v153.wrapping_add(34_i64)), -1_i64);
            l.v204 = (131072_i64 as i32);
            l.v66 = l.v144;
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v144.wrapping_add(1072_i64))]); 0_i64 });
            let _ = sub_fb4c00(&[l.v233, l.v153]);
            l.v94 = (l.v144.wrapping_add(16_i64));
            return Some(if (l.v94 == l.v144) { 222 } else { 223 });
        }
        222 => {
            let _ = sub_1c96c0(&[l.v144]);
            return Some(223);
        }
        223 => {
            let _ = memcpy(&[((l.v144.wrapping_add(8_i64)).wrapping_add((792_i64.wrapping_mul(l.v94)))), l.v233, 792_i64]);
            l.v95 = (l.v94.wrapping_add(1_i64));
            let _ = ((l.v144.wrapping_add(16_i64)), l.v95);
            let _ = sub_fb5830(&[l.v144, l.a2, (l.v95.wrapping_sub(1_i64))]);
            l.v62 = ((l.a2.wrapping_add(979_i64)) as i8);
            l.v65 = ((l.v141 as i64) as u64);
            l.v67 = (((0.0_f64).to_bits() as i64) as f64);
            l.v68 = (1_i64 as i8);
            return Some(if ((l.a2.wrapping_add(536_i64)) == ((0.0_f64).to_bits() as i64)) { 224 } else { 228 });
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(if ((l.v62 as i64) == 0_i64) { 226 } else { 227 });
        }
        226 => {
            l.v96 = ((l.a2.wrapping_add(104_i64)) as f64);
            let _ = (((l.v55 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v97 = ((if ((l.v96 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v67 = (fmin(&[fmax(&[(l.v96 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as f64);
            l.v68 = (((l.a2.wrapping_add(96_i64)) & (if (((l.v97 as i64) != 0_i64) && ((l.v67 as i64) != 0_i64)) { 1_i64 } else { 0_i64 })) as i8);
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(if (((l.v66.wrapping_add(1076_i64)) != 1_i64) || ((l.a2.wrapping_add(990_i64)) != 0_i64)) { 230 } else { 232 });
        }
        230 => {
            return Some(292);
        }
        231 => {
            return Some(232);
        }
        232 => {
            let _ = sub_fb5950(&[l.v206, l.a2]);
            l.v99 = 0_i64;
            return Some(if ((l.a2.wrapping_add(160_i64)) != -1_i64) { 233 } else { 234 });
        }
        233 => {
            l.v99 = (l.a2.wrapping_add(176_i64));
            return Some(234);
        }
        234 => {
            l.v100 = 1_i64;
            return Some(if ((l.a2.wrapping_add(160_i64)) != -1_i64) { 235 } else { 236 });
        }
        235 => {
            l.v100 = (l.a2.wrapping_add(168_i64));
            return Some(236);
        }
        236 => {
            l.v101 = (1_i64 as i8);
            return Some(if ((l.a2.wrapping_add(993_i64)) == 0_i64) { 237 } else { 251 });
        }
        237 => {
            let _ = sub_30bae0(&[l.v233, l.v100, l.v99, (l.v98 as i64)]);
            l.ptra = l.s2;
            return Some(if ((l.v235 as i64) >= 5_i64) { 238 } else { 242 });
        }
        238 => {
            l.v102 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v233 == 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(244);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part6(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(249);
        }
        242 => {
            l.v102 = (0_i64 != 0_i64);
            return Some(if (l.v233 == 0_i64) { 243 } else { 248 });
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if (!((l.v102 as i64) != 0_i64)) { 245 } else { 246 });
        }
        245 => {
            let _ = (((l.v103 as i64).wrapping_add(0_i64)), (l.a2.wrapping_add(520_i64)));
            l.v98 = ((_mm_cmpneq_sd(&[0_i64, (l.v103 as i64)]).wrapping_add(0_i64)) as f64);
            l.v101 = (((((l.v98 as i64) as u8) as i64) & 1_i64) as i8);
            return Some(246);
        }
        246 => {
            return Some(252);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            let _ = free(&[l.ptra]);
            return Some(244);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v225 = ((l.v101 as i64) as i8);
            let _ = sub_30bae0(&[l.v233, l.v100, l.v99, (l.v98 as i64)]);
            l.v107 = l.s2;
            return Some(if ((l.v235 as i64) < 5_i64) { 253 } else { 258 });
        }
        253 => {
            l.v108 = (0_i64 != 0_i64);
            return Some(if (l.v233 == 0_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(262);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(260);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v108 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v233 != 0_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = free(&[l.v107]);
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if ((l.v108 as i64) != 0_i64) { 263 } else { 267 });
        }
        263 => {
            l.v232 = ((if ((l.a2.wrapping_add(520_i64)) == ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v101 as i64) != 0_i64) { 264 } else { 265 });
        }
        264 => {
            l.v109 = 4581421828931458171_i64;
            return Some(266);
        }
        265 => {
            l.v109 = 0_i64;
            return Some(266);
        }
        266 => {
            l.v223 = l.v109;
            return Some(267);
        }
        267 => {
            l.v110 = ((l.a2.wrapping_add(1006_i64)) as i8);
            return Some(if ((l.v110 as i64) != 0_i64) { 268 } else { 269 });
        }
        268 => {
            l.v207 = 1_i64;
            l.v208 = 4611686018427387904_i64;
            return Some(269);
        }
        269 => {
            l.v228 = (1_i64 as i8);
            l.v226 = (1_i64 as i8);
            return Some(if ((l.a2.wrapping_add(128_i64)) != 0_i64) { 270 } else { 271 });
        }
        270 => {
            l.v111 = (l.a2.wrapping_add(136_i64));
            return Some(272);
        }
        271 => {
            l.v111 = 0_i64;
            return Some(272);
        }
        272 => {
            l.v112 = ((if ((l.a2.wrapping_add(520_i64)) == ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v209 = 1_i64;
            l.v210 = l.v111;
            l.v227 = ((l.v112 as i64) != 0_i64);
            l.v113 = ((l.a2.wrapping_add(704_i64)) as i128);
            l.v114 = ((((0.0002_f64).to_bits() as i64).wrapping_mul(((l.v113 as i64).wrapping_add(0_i64)))) as f64);
            l.v112 = ((if (((l.v113 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v115 as i64), ((!(_mm_cmpunord_sd(&[(l.v113 as i64), (l.v113 as i64)]).wrapping_add(0_i64))) & (((0.0002_f64).to_bits() as i64).wrapping_mul(((l.v113 as i64).wrapping_add(0_i64))))));
            l.v211 = 1_i64;
            l.v212 = ((l.v115 as i64) as f64);
            l.v224 = (121_i64 as i32);
            return Some(if (!((l.v112 as i64) != 0_i64)) { 273 } else { 274 });
        }
        273 => {
            l.v229 = (1_i64 as i8);
            return Some(274);
        }
        274 => {
            l.v116 = (l.a2.wrapping_add(776_i64));
            l.v213 = 1_i64;
            l.v214 = l.v116;
            l.v231 = ((l.v110 as i64) as i8);
            l.v117 = (l.a2.wrapping_add(784_i64));
            l.v215 = 1_i64;
            l.v216 = l.v117;
            l.v118 = (l.a2.wrapping_add(792_i64));
            l.v217 = 1_i64;
            l.v218 = l.v118;
            l.v119 = (l.a2.wrapping_add(800_i64));
            l.v219 = 1_i64;
            l.v220 = l.v119;
            l.v120 = ((l.a2.wrapping_add(808_i64)) as f64);
            l.v221 = 1_i64;
            l.v222 = ((l.v120 as i64) as f64);
            l.v230 = ((l.v68 as i64) as i8);
            l.v121 = (l.v144.wrapping_add(808_i64));
            return Some(if (l.v121 == (l.v144.wrapping_add(792_i64))) { 275 } else { 276 });
        }
        275 => {
            let _ = sub_1c9730(&[(l.v144.wrapping_add(792_i64)), (l.v120 as i64), (l.v115 as i64), (l.v114 as i64), (l.v104 as i64), (l.v105 as i64), (l.v106 as i64)]);
            return Some(276);
        }
        276 => {
            l.v122 = (l.v144.wrapping_add(800_i64));
            l.v123 = (1320_i64.wrapping_mul(l.v121));
            let _ = memcpy(&[(l.v122.wrapping_add((1320_i64.wrapping_mul(l.v121)))), l.v206, 1192_i64]);
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1192_i64)))), 7_i64);
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1200_i64)))), (l.a4 as i64));
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1208_i64)))), (l.a5 as i64));
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1216_i64)))), (l.a6 as i64));
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1224_i64)))), (l.a7 as i64));
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1232_i64)))), (l.a9 as i64));
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1240_i64)))), (l.a8 as i64));
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1288_i64)))), 0_i64);
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1296_i64)))), 0_i64);
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v122.wrapping_add((l.v123.wrapping_add(1312_i64)))), 1_i64);
            l.v11 = (l.v121.wrapping_add(1_i64));
            let _ = ((l.v144.wrapping_add(808_i64)), l.v11);
            l.v67 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.a2.wrapping_add(536_i64)) != ((0.0_f64).to_bits() as i64)) { 277 } else { 282 });
        }
        277 => {
            l.v65 = ((l.v141 as i64) as u64);
            return Some(if ((l.a2.wrapping_add(988_i64)) != 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(292);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0xfafbd0 | source=crates/kr-sim/src/world/manager.rs:1908 | blocks=280..296
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fafbd0_part7(l: &mut LocalsFAFBD0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_f99ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(284);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v65 = ((l.v141 as i64) as u64);
            return Some(if (((l.a2.wrapping_add(979_i64)) == 1_i64) && ((l.a2.wrapping_add(988_i64)) == 0_i64)) { 283 } else { 291 });
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v124 = ((l.v11.wrapping_sub(1_i64)) as u32);
            l.v125 = ((l.v144.wrapping_add(16_i64)) as u64);
            l.v126 = (((l.v125 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v125 as i64) > (l.v126 as i64)) { 285 } else { 286 });
        }
        285 => {
            l.v127 = (l.v144.wrapping_add(8_i64));
            l.v128 = (792_i64.wrapping_mul((l.v126 as i64)));
            let _ = ((l.v127.wrapping_add((l.v128.wrapping_add(224_i64)))), 1_i64);
            let _ = ((l.v127.wrapping_add((l.v128.wrapping_add(228_i64)))), (l.v124 as i64));
            return Some(286);
        }
        286 => {
            l.v129 = (l.v124 as i64);
            return Some(if (l.v11 > (l.v124 as i64)) { 287 } else { 289 });
        }
        287 => {
            l.v130 = (1320_i64.wrapping_mul((l.v124 as i64)));
            let _ = ((l.v122.wrapping_add((l.v130.wrapping_add(1288_i64)))), 1_i64);
            let _ = ((l.v122.wrapping_add((l.v130.wrapping_add(1292_i64)))), (l.v126 as i64));
            let _ = ((l.v122.wrapping_add((l.v130.wrapping_add(1313_i64)))), 1_i64);
            return Some(292);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            let _ = sub_172658(&[l.v129, l.v11, 0_i64]);
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(if ((l.v65 as i64) != 0_i64) { 293 } else { 294 });
        }
        293 => {
            let _ = free(&[l.src]);
            return Some(294);
        }
        294 => {
            l._ret = sub_f99ed0(&[l.a2, (l.v67 as i64), ((l.v55 as i64).wrapping_add(0_i64)), (l.v54 as i64), (l.a7 as i64), (l.a8 as i64), (l.a9 as i64), (l.a10 as i64), (l.a11 as i64)]);
            return None;
        }
        295 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfafbd0 | size=4948B | source=crates/kr-sim/src/world/manager.rs:1908
// attributed_module=kr_sim::world::manager | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/manager.rs:1908 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fafbd0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: f64) -> i64 {
    let mut l = LocalsFAFBD0 {
        a1,
        a10,
        a11,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        ptr: 0_i64,
        ptra: 0_i64,
        s2: 0_i64,
        src: 0_i64,
        v100: 0_i64,
        v101: 0_i8,
        v102: false,
        v103: 0_i128,
        v104: 0.0_f64,
        v105: 0.0_f64,
        v106: 0.0_f64,
        v107: 0_i64,
        v108: false,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i8,
        v111: 0_i64,
        v112: false,
        v113: 0_i128,
        v114: 0.0_f64,
        v115: 0.0_f64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0.0_f64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_u32,
        v125: 0_u64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v130: 0_i64,
        v132: 0.0_f64,
        v133: 0.0_f64,
        v134: 0.0_f64,
        v135: 0.0_f64,
        v136: 0.0_f64,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v140: 0.0_f64,
        v141: 0_u64,
        v142: 0.0_f64,
        v144: 0_i64,
        v15: 0_i64,
        v153: 0_i64,
        v154: 0_i32,
        v155: 0_i64,
        v156: 0.0_f64,
        v157: 0.0_f64,
        v158: 0.0_f64,
        v159: 0.0_f64,
        v16: 0_i64,
        v160: 0.0_f64,
        v161: 0.0_f64,
        v162: 0_i64,
        v163: 0.0_f64,
        v164: 0.0_f64,
        v165: 0_i128,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i32,
        v174: 0_i32,
        v175: 0_i32,
        v176: 0_i128,
        v177: 0_i32,
        v178: 0_i32,
        v179: 0_i32,
        v18: 0.0_f64,
        v180: 0_i8,
        v181: 0_i8,
        v182: 0_i8,
        v183: 0_i8,
        v184: 0_i8,
        v185: 0_i8,
        v186: false,
        v187: 0_i32,
        v188: 0_i16,
        v189: 0_i8,
        v19: 0.0_f64,
        v190: 0_i16,
        v191: 0_i8,
        v192: 0_i8,
        v193: 0_i8,
        v194: 0_i32,
        v195: 0_i16,
        v196: 0_i8,
        v197: 0_i32,
        v198: 0_i16,
        v199: 0_i8,
        v20: 0.0_f64,
        v200: 0_i128,
        v201: 0_i16,
        v202: 0_u8,
        v203: 0_i8,
        v204: 0_i32,
        v205: 0_i8,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0.0_f64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0.0_f64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0.0_f64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0.0_f64,
        v223: 0_i64,
        v224: 0_i32,
        v225: 0_i8,
        v226: 0_i8,
        v227: false,
        v228: 0_i8,
        v229: 0_i8,
        v23: 0_u64,
        v230: 0_i8,
        v231: 0_i8,
        v232: false,
        v233: 0_i64,
        v235: 0_u64,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0.0_f64,
        v27: 0.0_f64,
        v28: 0.0_f64,
        v29: 0.0_f64,
        v30: 0.0_f64,
        v31: 0.0_f64,
        v32: 0.0_f64,
        v33: 0.0_f64,
        v34: 0.0_f64,
        v35: 0.0_f64,
        v36: 0.0_f64,
        v37: 0.0_f64,
        v38: 0.0_f64,
        v39: 0.0_f64,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0.0_f64,
        v43: 0_i128,
        v44: 0.0_f64,
        v45: 0_i128,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_i128,
        v50: 0_i64,
        v51: 0.0_f64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0.0_f64,
        v55: 0_i128,
        v56: 0.0_f64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0.0_f64,
        v60: 0_u64,
        v61: 0.0_f64,
        v62: 0_i8,
        v63: 0_u8,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0.0_f64,
        v68: 0_i8,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i8,
        v73: false,
        v74: 0_i8,
        v75: 0_i64,
        v76: 0.0_f64,
        v77: 0.0_f64,
        v78: 0_i64,
        v79: 0_i64,
        v80: 0_i8,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0.0_f64,
        v84: 0.0_f64,
        v85: 0_i64,
        v86: 0_i8,
        v87: 0_i8,
        v88: 0_i8,
        v89: 0_i8,
        v90: 0.0_f64,
        v91: 0.0_f64,
        v92: 0_i8,
        v93: 0_i32,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0.0_f64,
        v97: false,
        v98: 0.0_f64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fafbd0_part0(&mut l, _pc),
            1 => sub_fafbd0_part1(&mut l, _pc),
            2 => sub_fafbd0_part2(&mut l, _pc),
            3 => sub_fafbd0_part3(&mut l, _pc),
            4 => sub_fafbd0_part4(&mut l, _pc),
            5 => sub_fafbd0_part5(&mut l, _pc),
            6 => sub_fafbd0_part6(&mut l, _pc),
            7 => sub_fafbd0_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0xf7b5a0 | size=108228B | source=crates/kr-sim/src/world/manager.rs:2032 | panic_locs=6
// attributed_module=kr_sim::world::manager | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/manager.rs:2032 | confidence=high
pub fn sub_f7b5a0() {
    // IDA 0xf7b5a0 (disasm fallback from linux-krunker/krunker.i64, range=0xf7b5a0..0xf95c64,
    // size=108,228 B, 19,126 insns, 817 calls, 116 unique callees):
    // Full call stream preserved in _meta/ida-playable/0xf7b5a0_kr_sim_world_manager_sub_f7b5a0.c.
}

// split-locals | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=455 | chunks=12
#[allow(dead_code)]
struct LocalsFA0E10 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: f64,
    a9: f64,
    dest: i64,
    ptr: i64,
    size: u64,
    src: i64,
    v100: i32,
    v101: u8,
    v102: i32,
    v103: i64,
    v104: u8,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: bool,
    v109: i64,
    v11: f64,
    v110: i8,
    v111: i128,
    v112: i8,
    v113: i8,
    v114: i64,
    v115: i64,
    v116: i128,
    v117: i64,
    v118: i8,
    v119: f64,
    v12: f64,
    v120: i64,
    v121: i128,
    v122: i8,
    v123: f64,
    v124: i64,
    v125: f64,
    v126: f64,
    v127: i64,
    v128: i64,
    v129: u64,
    v13: f64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i8,
    v138: i8,
    v139: f64,
    v14: f64,
    v140: f64,
    v141: i8,
    v142: f64,
    v143: i8,
    v144: f64,
    v145: f64,
    v146: f64,
    v147: f64,
    v148: f64,
    v149: f64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: u32,
    v155: u64,
    v156: u64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v163: f64,
    v164: i8,
    v165: i8,
    v166: i8,
    v167: i8,
    v168: i8,
    v169: i8,
    v17: i64,
    v170: i8,
    v171: bool,
    v172: u8,
    v173: u8,
    v174: i16,
    v175: i8,
    v176: i8,
    v177: i8,
    v178: i8,
    v179: i8,
    v18: i64,
    v180: i8,
    v181: u8,
    v182: u8,
    v183: i8,
    v184: i128,
    v185: i64,
    v186: f64,
    v187: f64,
    v188: f64,
    v189: u64,
    v19: u64,
    v190: f64,
    v191: i64,
    v192: f64,
    v193: i64,
    v194: i64,
    v196: i64,
    v197: f64,
    v198: i64,
    v199: f64,
    v20: u64,
    v200: i32,
    v201: i64,
    v202: i64,
    v203: f64,
    v204: f64,
    v205: f64,
    v206: f64,
    v207: i128,
    v208: f64,
    v209: i64,
    v21: i64,
    v210: i128,
    v211: i128,
    v212: i64,
    v213: i128,
    v214: i64,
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
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: u64,
    v241: i64,
    v242: u64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i32,
    v248: f64,
    v249: f64,
    v25: i128,
    v250: f64,
    v251: f64,
    v252: f64,
    v253: f64,
    v254: f64,
    v255: i128,
    v256: f64,
    v257: i128,
    v258: i64,
    v259: i128,
    v26: i128,
    v260: i128,
    v261: f64,
    v262: i128,
    v263: i128,
    v264: i64,
    v265: i32,
    v266: i128,
    v267: i32,
    v268: i64,
    v269: i8,
    v27: f64,
    v270: i16,
    v271: i8,
    v272: i8,
    v273: u8,
    v274: i8,
    v275: i64,
    v276: i8,
    v277: i8,
    v278: i8,
    v279: i32,
    v28: f64,
    v280: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i32,
    v289: i32,
    v29: f64,
    v290: i32,
    v291: i32,
    v292: i32,
    v293: i32,
    v294: i32,
    v295: i8,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: i64,
    v300: i128,
    v301: i128,
    v302: i128,
    v303: i128,
    v304: i128,
    v305: i128,
    v306: i128,
    v307: i64,
    v308: i128,
    v309: i128,
    v31: f64,
    v310: i32,
    v311: i32,
    v312: i8,
    v313: i8,
    v314: i8,
    v315: i8,
    v316: i64,
    v317: i8,
    v318: i32,
    v319: i64,
    v32: i64,
    v320: i32,
    v321: i8,
    v322: i16,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: u8,
    v33: f64,
    v34: i128,
    v35: f64,
    v36: f64,
    v37: f64,
    v38: f64,
    v39: f64,
    v40: f64,
    v41: i128,
    v42: i32,
    v43: i32,
    v44: i64,
    v45: i64,
    v46: f64,
    v47: i64,
    v48: f64,
    v49: i64,
    v50: f64,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: u64,
    v57: i128,
    v58: i128,
    v59: i128,
    v60: f64,
    v61: i128,
    v62: u8,
    v63: u8,
    v64: f64,
    v65: u64,
    v66: i64,
    v67: u64,
    v68: i8,
    v69: i64,
    v70: u64,
    v71: i64,
    v72: u64,
    v73: i8,
    v74: i8,
    v75: i8,
    v76: i8,
    v77: i8,
    v78: i8,
    v79: i8,
    v80: i32,
    v81: i8,
    v82: i64,
    v83: i64,
    v84: i8,
    v85: i64,
    v86: i8,
    v87: i8,
    v88: i64,
    v89: i8,
    v9: f64,
    v90: i64,
    v91: i64,
    v92: u64,
    v93: f64,
    v94: i64,
    v95: i64,
    v96: f64,
    v97: i32,
    v98: i32,
    v99: i32,
    _ret: i64,
}

// split-helper 1/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part0(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc0f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v9 = (l.a3 as f64);
            l.v206 = ((l.a9 as i64) as f64);
            l.v190 = ((l.a8 as i64) as f64);
            l.v205 = ((l.a7 as i64) as f64);
            l.v219 = l.a2;
            l.v204 = ((l.a6 as i64) as f64);
            l.v192 = ((l.a5 as i64) as f64);
            l.v203 = ((l.a4 as i64) as f64);
            l.v11 = ((l.a3.wrapping_add(696_i64)) as f64);
            return Some(if ((l.v11 as i64) != ((0.0_f64).to_bits() as i64)) { 1 } else { 10 });
        }
        1 => {
            l.v12 = (((0.01_f64).to_bits() as i64) as f64);
            return Some(if ((l.v11 as i64) >= ((0.01_f64).to_bits() as i64)) { 2 } else { 5 });
        }
        2 => {
            l.v12 = ((l.a3.wrapping_add(696_i64)) as f64);
            return Some(if ((l.v11 as i64) > ((100.0_f64).to_bits() as i64)) { 3 } else { 4 });
        }
        3 => {
            l.v12 = (((100.0_f64).to_bits() as i64) as f64);
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v13 = (((l.v12 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v13 as i64) != 0_i64) { 6 } else { 9 });
        }
        6 => {
            let _ = (((l.v184 as i64).wrapping_add(0_i64)), (l.v13 as i64));
            l.v14 = (sub_1fa22b0(&[(l.v13 as i64)]) as f64);
            l.v13 = ((l.v14 as i64) as f64);
            return Some(if ((((l.v184 as i64).wrapping_add(0_i64)).wrapping_sub((l.v14 as i64))) >= ((0.5_f64).to_bits() as i64)) { 7 } else { 8 });
        }
        7 => {
            l.v13 = (((l.v14 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = (((l.v9 as i64).wrapping_add(696_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v13 as i64).wrapping_div(_d) } }));
            return Some(10);
        }
        10 => {
            return Some(if (0_i64 != 2_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_1c9520(&[]);
            return Some(12);
        }
        12 => {
            let _ = ((l.v199 as i64), 2_i64);
            return Some(if (0_i64 != 0_i64) { 13 } else { 23 });
        }
        13 => {
            l.v15 = 0_i64;
            l.v16 = (152_i64.wrapping_mul(0_i64));
            return Some(14);
        }
        14 => {
            return Some(if (((l.v15.wrapping_add(96_i64)) != 12_i64) || (bcmp(&[(l.v15.wrapping_add(88_i64)), 0_i64, 12_i64]) != 0_i64)) { 15 } else { 19 });
        }
        15 => {
            l.v15 = (l.v15 as i64).wrapping_add(152_i64);
            l.v16 = (l.v16 as i64).wrapping_sub(152_i64);
            return Some(if (l.v16 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(24);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(14);
        }
        19 => {
            let _ = sub_fc0f60(&[l.dest, l.v15]);
            l.v199 = ((l.dest.wrapping_add(0_i64)) as f64);
            l.v217 = l.v325;
            l.v202 = l.v326;
            l.v201 = l.v327;
            l.v196 = l.v328;
            l.v172 = ((l.v329 as i64) as u8);
            l.v171 = ((if (l.v324 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v17 = (((((l.v17 as i64) >> 32) << 32) | ((((l.v9 as i64).wrapping_add(296_i64)) as u32) as i64)));
            return Some(if (l.v17 == 2_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(26);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(29);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v17 = (((((l.v17 as i64) >> 32) << 32) | ((((l.v9 as i64).wrapping_add(296_i64)) as u32) as i64)));
            return Some(if (l.v17 == 2_i64) { 25 } else { 28 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v193 = -1_i64;
            l.v18 = (0_i64.wrapping_add(1_i64));
            l.v17 = (((((l.v17 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v185 = (((((l.v185 as i64) >> 32) << 32) | ((l.v17 as u32) as i64)));
            l.v19 = (0_i64 as u64);
            return Some(49);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if (l.v17 == 3_i64) { 30 } else { 41 });
        }
        30 => {
            l.v20 = (((l.v9 as i64).wrapping_add(320_i64)) as u64);
            return Some(if ((l.v20 as i64) != 0_i64) { 31 } else { 35 });
        }
        31 => {
            l.v21 = ((l.v9 as i64).wrapping_add(312_i64));
            l.v22 = malloc(&[((l.v9 as i64).wrapping_add(320_i64))]);
            return Some(if (l.v22 == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(259);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v23 = l.v22;
            l.v17 = memcpy(&[l.v22, l.v21, (l.v20 as i64)]);
            return Some(36);
        }
        35 => {
            l.v23 = (0_i64.wrapping_add(1_i64));
            return Some(36);
        }
        36 => {
            l.v193 = (l.v20 as i64);
            l.v194 = l.v23;
            l.size = ((l.v20 as i64) as u64);
            return Some(if ((l.v20 as i64) != -1_i64) { 37 } else { 40 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v18 = l.v194;
            l.v19 = ((l.size as i64) as u64);
            l.v185 = (((((l.v185 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(49);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part1(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb6840 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(48);
        }
        41 => {
            return Some(if (l.v17 == 255_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(26);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v17 = sub_a06f70(&[l.v193, ((l.v9 as i64).wrapping_add(296_i64))]);
            return Some(if (l.v193 != -1_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(38);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v19 = (0_i64 as u64);
            l.v18 = (0_i64.wrapping_add(1_i64));
            l.v17 = (((((l.v17 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v185 = (((((l.v185 as i64) >> 32) << 32) | ((l.v17 as u32) as i64)));
            return Some(49);
        }
        49 => {
            let _ = sub_fb6840(&[(l.v173 as i64), l.v18, (l.v19 as i64)]);
            l.v24 = ((((l.v9 as i64).wrapping_add(728_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64);
            let _ = sub_1fa2550(&[]);
            return Some(if (l.v24 < 2047_i64) { 50 } else { 58 });
        }
        50 => {
            l.v26 = (0_i64 as i128);
            return Some(if (((l.v25 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 51 } else { 57 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (((l.v26 as i64).wrapping_add(0_i64)) > ((l.v25 as i64).wrapping_add(0_i64))) { 53 } else { 55 });
        }
        53 => {
            return Some(68);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(64);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(62);
        }
        58 => {
            l.v25 = (0_i64 as i128);
            l.v26 = (0_i64 as i128);
            return Some(if (((0.0_f64).to_bits() as i64) != 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(52);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v25 = (0_i64 as i128);
            return Some(if (((l.v26 as i64).wrapping_add(0_i64)) <= ((0.0_f64).to_bits() as i64)) { 63 } else { 67 });
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v26 = ((l.v25 as i64) as i128);
            return Some(if (((l.v25 as i64).wrapping_add(0_i64)) > ((1.0_f64).to_bits() as i64)) { 65 } else { 66 });
        }
        65 => {
            l.v26 = (0_i64 as i128);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = (((l.v26 as i64).wrapping_add(0_i64)), (((l.v26 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if (((((l.v26 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 69 } else { 75 });
        }
        69 => {
            l.v184 = ((l.v26 as i64) as i128);
            l.v27 = (sub_1fa22b0(&[((l.v26 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if ((((l.v184 as i64).wrapping_add(0_i64)).wrapping_sub((l.v27 as i64))) >= ((0.5_f64).to_bits() as i64)) { 70 } else { 71 });
        }
        70 => {
            let _ = (((l.v26 as i64).wrapping_add(0_i64)), ((l.v27 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(74);
        }
        71 => {
            let _ = (((l.v26 as i64).wrapping_add(0_i64)), (l.v27 as i64));
            return Some(if (((if ((l.v27 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v184 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = (((l.v26 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            let _ = (((l.v9 as i64).wrapping_add(728_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v26 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v28 = (((l.v9 as i64).wrapping_add(616_i64)) as f64);
            return Some(if (0_i64 != 0_i64) { 76 } else { 80 });
        }
        76 => {
            let _ = ((l.v221.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(0_i64)), l.v221);
            let _ = (((l.v184 as i64).wrapping_add(0_i64)), (l.v28 as i64));
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            l.v28 = (((l.v184 as i64).wrapping_add(0_i64)) as f64);
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v184 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(87);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(84);
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part2(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v29 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v28 as i64) < ((0.0_f64).to_bits() as i64)) { 81 } else { 83 });
        }
        81 => {
            return Some(87);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v29 = ((0_i64.wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v28 as i64) <= (l.v29 as i64)) { 85 } else { 86 });
        }
        85 => {
            l.v29 = ((l.v28 as i64) as f64);
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = (((l.v9 as i64).wrapping_add(616_i64)), (l.v29 as i64));
            l.v30 = ((((l.v9 as i64).wrapping_add(736_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64);
            let _ = sub_1fa2550(&[]);
            return Some(if (l.v30 < 2047_i64) { 88 } else { 96 });
        }
        88 => {
            l.v32 = 0_i64;
            return Some(if ((l.v31 as i64) != ((0.0_f64).to_bits() as i64)) { 89 } else { 95 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if ((l.v31 as i64) < ((0.0_f64).to_bits() as i64)) { 91 } else { 93 });
        }
        91 => {
            return Some(104);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(101);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(100);
        }
        96 => {
            l.v31 = (0_i64 as f64);
            l.v32 = 0_i64;
            return Some(if (((0.0_f64).to_bits() as i64) != 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(90);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(101);
        }
        101 => {
            l.v32 = (l.v31 as i64);
            return Some(if ((l.v31 as i64) > ((2.0_f64).to_bits() as i64)) { 102 } else { 103 });
        }
        102 => {
            l.v32 = 4611686018427387904_i64;
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = (((l.v9 as i64).wrapping_add(736_i64)), l.v32);
            l.v33 = (((l.v9 as i64).wrapping_add(704_i64)) as f64);
            l.v34 = (-4597049319638433792_i64 as i128);
            return Some(if ((l.v33 as i64) >= ((-20.0_f64).to_bits() as i64)) { 105 } else { 108 });
        }
        105 => {
            l.v34 = (((l.v9 as i64).wrapping_add(704_i64)) as i128);
            return Some(if ((l.v33 as i64) > ((20.0_f64).to_bits() as i64)) { 106 } else { 107 });
        }
        106 => {
            l.v34 = (0_i64 as i128);
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v184 = ((l.v34 as i64) as i128);
            let _ = (((l.v9 as i64).wrapping_add(704_i64)), ((l.v34 as i64).wrapping_add(0_i64)));
            l.v35 = (sub_1fa1e30(&[]) as f64);
            let _ = (((l.v9 as i64).wrapping_add(712_i64)), (l.v35 as i64));
            l.v36 = (((l.v9 as i64).wrapping_add(744_i64)) as f64);
            l.v37 = (((0.1_f64).to_bits() as i64) as f64);
            l.v38 = (((0.1_f64).to_bits() as i64) as f64);
            return Some(if ((l.v36 as i64) >= ((0.1_f64).to_bits() as i64)) { 109 } else { 112 });
        }
        109 => {
            l.v38 = (((l.v9 as i64).wrapping_add(744_i64)) as f64);
            return Some(if ((l.v36 as i64) > ((10.0_f64).to_bits() as i64)) { 110 } else { 111 });
        }
        110 => {
            l.v38 = (((10.0_f64).to_bits() as i64) as f64);
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            let _ = (((l.v9 as i64).wrapping_add(744_i64)), (l.v38 as i64));
            l.v39 = (((l.v9 as i64).wrapping_add(752_i64)) as f64);
            return Some(if ((l.v39 as i64) >= ((0.1_f64).to_bits() as i64)) { 113 } else { 116 });
        }
        113 => {
            l.v37 = (((l.v9 as i64).wrapping_add(752_i64)) as f64);
            return Some(if ((l.v39 as i64) > ((10.0_f64).to_bits() as i64)) { 114 } else { 115 });
        }
        114 => {
            l.v37 = (((10.0_f64).to_bits() as i64) as f64);
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            let _ = (((l.v9 as i64).wrapping_add(752_i64)), (l.v37 as i64));
            l.v40 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v184 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 117 } else { 128 });
        }
        117 => {
            l.v41 = (0_i64 as i128);
            let _ = (((l.v41 as i64).wrapping_add(0_i64)), (((0.0002_f64).to_bits() as i64).wrapping_mul(((l.v184 as i64).wrapping_add(0_i64)))));
            l.v184 = (_mm_andn_pd(&[_mm_cmpunord_sd(&[(l.v184 as i64), (l.v184 as i64)]), (l.v41 as i64)]) as i128);
            return Some(if ((l.v35 as i64) >= ((0.0_f64).to_bits() as i64)) { 118 } else { 121 });
        }
        118 => {
            l.v40 = ((l.v35 as i64) as f64);
            return Some(if ((l.v35 as i64) > ((2.0_f64).to_bits() as i64)) { 119 } else { 120 });
        }
        119 => {
            l.v40 = (((2.0_f64).to_bits() as i64) as f64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part3(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v42 = (fmin(&[fmax(&[(l.v40 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v43 = (120_i64 as i32);
            return Some(if ((l.v42 as i64) != 1_i64) { 122 } else { 123 });
        }
        122 => {
            l.v43 = (((if ((l.v42 as i64) == 2_i64) { 1_i64 } else { 0_i64 }).wrapping_add(121_i64)) as i32);
            return Some(123);
        }
        123 => {
            l.v44 = 1_i64;
            l.v45 = ((l.v9 as i64).wrapping_add(96_i64));
            l.v46 = (((l.v9 as i64).wrapping_add(104_i64)) as f64);
            return Some(if (l.v45 != 1_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(138);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(130);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v43 = (-1_i64 as i32);
            l.v44 = 0_i64;
            l.v45 = ((l.v9 as i64).wrapping_add(96_i64));
            l.v46 = (((l.v9 as i64).wrapping_add(104_i64)) as f64);
            return Some(if (l.v45 == 1_i64) { 129 } else { 137 });
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = (l.v47, ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v46 as i64) != ((0.0_f64).to_bits() as i64)) { 131 } else { 136 });
        }
        131 => {
            return Some(if ((l.v46 as i64) >= ((0.0_f64).to_bits() as i64)) { 132 } else { 135 });
        }
        132 => {
            let _ = (l.v47, (l.v46 as i64));
            return Some(if ((l.v46 as i64) > ((2000.0_f64).to_bits() as i64)) { 133 } else { 134 });
        }
        133 => {
            let _ = (l.v47, ((2000.0_f64).to_bits() as i64));
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = (((l.v9 as i64).wrapping_add(96_i64)), 1_i64);
            let _ = (((l.v9 as i64).wrapping_add(104_i64)), l.v47);
            l.v45 = 1_i64;
            l.v46 = (l.v47 as f64);
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if (((l.v9 as i64).wrapping_add(112_i64)) == 1_i64) { 139 } else { 146 });
        }
        139 => {
            l.v48 = (((l.v9 as i64).wrapping_add(120_i64)) as f64);
            l.v49 = 0_i64;
            return Some(if ((l.v48 as i64) != ((0.0_f64).to_bits() as i64)) { 140 } else { 145 });
        }
        140 => {
            return Some(if ((l.v48 as i64) >= ((0.0_f64).to_bits() as i64)) { 141 } else { 144 });
        }
        141 => {
            l.v49 = ((l.v9 as i64).wrapping_add(120_i64));
            return Some(if ((l.v48 as i64) > ((2000.0_f64).to_bits() as i64)) { 142 } else { 143 });
        }
        142 => {
            l.v49 = 4656510908468559872_i64;
            return Some(143);
        }
        143 => {
            return Some(144);
        }
        144 => {
            let _ = (((l.v9 as i64).wrapping_add(112_i64)), 1_i64);
            let _ = (((l.v9 as i64).wrapping_add(120_i64)), l.v49);
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            let _ = (((l.v211 as i64).wrapping_add(0_i64)), (l.v46 as i64));
            l.v50 = (((l.v9 as i64).wrapping_add(536_i64)) as f64);
            return Some(if ((l.v50 as i64) != ((0.0_f64).to_bits() as i64)) { 147 } else { 148 });
        }
        147 => {
            let _ = (((l.v9 as i64).wrapping_add(979_i64)), 1_i64);
            return Some(148);
        }
        148 => {
            l.v51 = (0_i64.wrapping_add(1_i64));
            l.v108 = ((if (((l.v9 as i64).wrapping_add(392_i64)) == 3_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v218 = l.v44;
            l.v197 = (l.v45 as f64);
            return Some(if ((!((l.v108 as i64) != 0_i64)) || (({ l.v52 = (((l.v9 as i64).wrapping_add(416_i64)) as u64); (l.v52 as i64) }) == 0_i64)) { 149 } else { 154 });
        }
        149 => {
            l.v56 = (0_i64 as u64);
            l.v57 = (((l.v9 as i64).wrapping_add(544_i64)) as i128);
            l.v58 = (0_i64 as i128);
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 150 } else { 152 });
        }
        150 => {
            return Some(200);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(202);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v53 = ((l.v9 as i64).wrapping_add(408_i64));
            return Some(if ((l.v52 as i64) == 1_i64) { 155 } else { 157 });
        }
        155 => {
            l.v54 = 0_i64;
            l.v55 = (0_i64 as u64);
            return Some(180);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v54 = 0_i64;
            l.v55 = (0_i64 as u64);
            return Some(158);
        }
        158 => {
            l.v84 = ((l.v53.wrapping_add(l.v54)) as i8);
            l.v83 = 1_i64;
            l.v85 = 1_i64;
            return Some(if ((l.v84 as i64) < 0_i64) { 159 } else { 169 });
        }
        159 => {
            return Some(if ((l.v84 as i64) >= 192_i64) { 160 } else { 164 });
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part4(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_fa2de0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb6270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v85 = (2_i64.wrapping_sub((if ((l.v84 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            l.v86 = ((l.v53.wrapping_add((l.v54.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v86 as i64) >= 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(177);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(168);
        }
        164 => {
            l.v85 = 0_i64;
            l.v86 = ((l.v53.wrapping_add((l.v54.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v86 as i64) >= 0_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(177);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(173);
        }
        169 => {
            l.v86 = ((l.v53.wrapping_add((l.v54.wrapping_add(1_i64)))) as i8);
            return Some(if ((l.v86 as i64) >= 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(177);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(if ((l.v86 as i64) >= 192_i64) { 174 } else { 175 });
        }
        174 => {
            l.v83 = (2_i64.wrapping_sub((if ((l.v86 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(176);
        }
        175 => {
            l.v83 = 0_i64;
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v55 = ((l.v55 as i64).wrapping_add((l.v83.wrapping_add(l.v85))) as u64);
            l.v54 = (l.v54 as i64).wrapping_add(2_i64);
            return Some(if (((l.v52 as i64) & 9223372036854775806_i64) != l.v54) { 158 } else { 178 });
        }
        178 => {
            return Some(if (((l.v52 as i64) & 1_i64) != 0_i64) { 179 } else { 186 });
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v87 = ((l.v53.wrapping_add(l.v54)) as i8);
            l.v88 = 1_i64;
            return Some(if ((l.v87 as i64) < 0_i64) { 181 } else { 185 });
        }
        181 => {
            return Some(if ((l.v87 as i64) >= 192_i64) { 182 } else { 183 });
        }
        182 => {
            l.v88 = (2_i64.wrapping_sub((if ((l.v87 as i64) < 240_i64) { 1_i64 } else { 0_i64 })));
            return Some(184);
        }
        183 => {
            l.v88 = 0_i64;
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v55 = ((l.v55 as i64).wrapping_add(l.v88) as u64);
            return Some(186);
        }
        186 => {
            return Some(if ((l.v55 as i64) <= 32_i64) { 187 } else { 198 });
        }
        187 => {
            l.v186 = ((l.v38 as i64) as f64);
            l.v187 = ((l.v50 as i64) as f64);
            l.v188 = ((l.v37 as i64) as f64);
            return Some(if (sub_fb6270(&[l.v53, (l.v52 as i64)]) != 0_i64) { 188 } else { 192 });
        }
        188 => {
            l.v128 = malloc(&[(l.v52 as i64)]);
            l.v129 = ((l.v52 as i64) as u64);
            return Some(if (l.v128 == 0_i64) { 189 } else { 191 });
        }
        189 => {
            l.v163 = (sub_16c973(&[1_i64, (l.v52 as i64)]) as f64);
            l._ret = sub_fa2de0(&[(l.v163 as i64)]);
            return None;
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v130 = l.v128;
            let _ = memcpy(&[l.v128, l.v53, (l.v129 as i64)]);
            l.v51 = l.v130;
            l.v56 = ((l.v129 as i64) as u64);
            return Some(193);
        }
        192 => {
            l.v56 = (0_i64 as u64);
            l.v51 = (0_i64.wrapping_add(1_i64));
            return Some(193);
        }
        193 => {
            l.v37 = ((l.v188 as i64) as f64);
            l.v50 = ((l.v187 as i64) as f64);
            l.v38 = ((l.v186 as i64) as f64);
            l.v57 = (((l.v9 as i64).wrapping_add(544_i64)) as i128);
            l.v58 = (0_i64 as i128);
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 194 } else { 196 });
        }
        194 => {
            return Some(200);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(202);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v56 = (0_i64 as u64);
            l.v51 = (0_i64.wrapping_add(1_i64));
            l.v57 = (((l.v9 as i64).wrapping_add(544_i64)) as i128);
            l.v58 = (0_i64 as i128);
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 199 } else { 201 });
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part5(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v57 = (0_i64 as i128);
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(if (((l.v58 as i64).wrapping_add(0_i64)) <= ((l.v57 as i64).wrapping_add(0_i64))) { 203 } else { 206 });
        }
        203 => {
            l.v58 = ((l.v57 as i64) as i128);
            return Some(if (((l.v57 as i64).wrapping_add(0_i64)) > ((100.0_f64).to_bits() as i64)) { 204 } else { 205 });
        }
        204 => {
            l.v58 = (0_i64 as i128);
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), (((l.v58 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
            l.v189 = ((l.v56 as i64) as u64);
            l.v200 = ((l.v43 as i64) as i32);
            return Some(if (((l.v58 as i64).wrapping_add(0_i64)) != 0_i64) { 207 } else { 210 });
        }
        207 => {
            l.v188 = ((l.v37 as i64) as f64);
            l.v187 = ((l.v50 as i64) as f64);
            l.v186 = ((l.v38 as i64) as f64);
            l.v210 = ((l.v58 as i64) as i128);
            let _ = (((l.v59 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((l.v58 as i64).wrapping_add(0_i64))]));
            l.v38 = ((l.v186 as i64) as f64);
            l.v50 = ((l.v187 as i64) as f64);
            l.v37 = ((l.v188 as i64) as f64);
            l.v58 = ((l.v59 as i64) as i128);
            return Some(if ((((l.v210 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v59 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 208 } else { 209 });
        }
        208 => {
            let _ = (((l.v59 as i64).wrapping_add(0_i64)), (((l.v59 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v58 = ((l.v59 as i64) as i128);
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v58 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            l.v60 = (((0.0_f64).to_bits() as i64) as f64);
            l.v61 = (_mm_andn_pd(&[_mm_cmpeq_sd(&[(l.v58 as i64), 0_i64]), (l.v58 as i64)]) as i128);
            let _ = (((l.v9 as i64).wrapping_add(544_i64)), ((l.v61 as i64).wrapping_add(0_i64)));
            l.v62 = (((l.v9 as i64).wrapping_add(979_i64)) as u8);
            l.v63 = (((l.v9 as i64).wrapping_add(994_i64)) as u8);
            return Some(if (((l.v62 as i64) & (l.v63 as i64)) == 0_i64) { 211 } else { 274 });
        }
        211 => {
            l.v64 = ((l.v190 as i64) as f64);
            return Some(if ((l.v38 as i64) != ((0.0_f64).to_bits() as i64)) { 212 } else { 214 });
        }
        212 => {
            return Some(278);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v108 = ((if (((l.v9 as i64).wrapping_add(988_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v198 = l.a1;
            l.v191 = l.v51;
            return Some(if (!((l.v108 as i64) != 0_i64)) { 216 } else { 218 });
        }
        216 => {
            return Some(282);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(if ((l.v37 as i64) == ((0.0_f64).to_bits() as i64)) { 220 } else { 221 });
        }
        220 => {
            l.v37 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(221);
        }
        221 => {
            return Some(if ((l.v50 as i64) == ((0.0_f64).to_bits() as i64)) { 222 } else { 223 });
        }
        222 => {
            l.v50 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(223);
        }
        223 => {
            l.v68 = (((l.v9 as i64).wrapping_add(986_i64)) as i8);
            return Some(if (((l.v62 as i64) & 1_i64) == 0_i64) { 224 } else { 225 });
        }
        224 => {
            l.v68 = (0_i64 as i8);
            return Some(225);
        }
        225 => {
            l.v69 = ((l.v9 as i64).wrapping_add(552_i64));
            l.v70 = ((((l.v69 & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) as u64);
            l.v71 = 0_i64;
            return Some(if (l.v69 < 0_i64) { 226 } else { 265 });
        }
        226 => {
            l.v72 = ((l.v69.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v70 as i64) < 1023_i64) { 227 } else { 264 });
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(if ((l.v72 as i64) < 4503599627370495_i64) { 229 } else { 261 });
        }
        229 => {
            return Some(230);
        }
        230 => {
            let _ = (((l.v210 as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(16_i64)));
            l.v73 = (((l.v9 as i64).wrapping_add(990_i64)) as i8);
            l.v74 = (((l.v9 as i64).wrapping_add(991_i64)) as i8);
            l.v75 = (((l.v9 as i64).wrapping_add(981_i64)) as i8);
            l.v76 = (((l.v9 as i64).wrapping_add(982_i64)) as i8);
            l.v77 = (((l.v9 as i64).wrapping_add(984_i64)) as i8);
            l.v78 = (((l.v9 as i64).wrapping_add(985_i64)) as i8);
            l.v79 = (((l.v9 as i64).wrapping_add(987_i64)) as i8);
            l.v80 = (fmin(&[fmax(&[((l.v211 as i64).wrapping_add(0_i64)), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            return Some(if (((l.v211 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 231 } else { 232 });
        }
        231 => {
            l.v80 = (0_i64 as i32);
            return Some(232);
        }
        232 => {
            return Some(if ((l.v197 as i64) == ((0.0_f64).to_bits() as i64)) { 233 } else { 234 });
        }
        233 => {
            l.v80 = (0_i64 as i32);
            return Some(234);
        }
        234 => {
            l.v186 = ((((((l.v186 as i64) >> 8) << 8) | ((((l.v9 as i64).wrapping_add(983_i64)) as u8) as i64))) as f64);
            return Some(if (l.v185 != 0_i64) { 235 } else { 237 });
        }
        235 => {
            l.v20 = (-1_i64 as u64);
            return Some(239);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v20 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) == 0_i64) { 238 } else { 255 });
        }
        238 => {
            l.v185 = 1_i64;
            l.v20 = (0_i64 as u64);
            return Some(239);
        }
        239 => {
            l.v89 = (1_i64 as i8);
            return Some(if ((((l.v181 as i64) | (l.v182 as i64)) & 1_i64) == 0_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part6(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v89 = ((l.v183 as i64) as i8);
            return Some(241);
        }
        241 => {
            l.v248 = (((l.v210 as i64).wrapping_add(0_i64)) as f64);
            l.v249 = ((l.v203 as i64) as f64);
            l.v250 = (((l.v192 as i64).wrapping_add((l.v64 as i64))) as f64);
            l.v251 = ((l.v204 as i64) as f64);
            l.v252 = (((l.v205 as i64).wrapping_mul((l.v37 as i64))) as f64);
            l.v253 = (((l.v37 as i64).wrapping_mul((l.v206 as i64))) as f64);
            l.v254 = ((l.v64 as i64) as f64);
            let _ = ((l.v221.wrapping_add(0_i64)), 0_i64);
            l.v222 = 0_i64;
            l.v223 = 0_i64;
            l.v224 = 0_i64;
            l.v234 = -1_i64;
            l.v225 = 0_i64;
            l.v269 = ((((l.v186 as i64) as u8) as i64) as i8);
            l.v264 = 0_i64;
            l.v270 = (0_i64 as i16);
            l.v271 = ((l.v73 as i64) as i8);
            l.v272 = (1_i64 as i8);
            l.v255 = (0_i64 as i128);
            l.v256 = ((l.v50 as i64) as f64);
            l.v273 = ((l.v62 as i64) as u8);
            l.v274 = (0_i64 as i8);
            l.v228 = 0_i64;
            l.v230 = 1_i64;
            l.v231 = 0_i64;
            let _ = (l.v275, 0_i64);
            let _ = ((l.v275.wrapping_add(4_i64)), 0_i64);
            l.v236 = -1_i64;
            let _ = ((l.v275.wrapping_add(5_i64)), (l.v74 as i64));
            l.v257 = (0_i64 as i128);
            l.v258 = l.v69;
            let _ = ((l.v275.wrapping_add(6_i64)), (l.v79 as i64));
            l.v265 = ((l.v80 as i64) as i32);
            let _ = ((l.v275.wrapping_add(7_i64)), 0_i64);
            l.v276 = ((l.v75 as i64) as i8);
            l.v277 = ((l.v76 as i64) as i8);
            l.v278 = ((l.v78 as i64) as i8);
            l.v259 = (0_i64 as i128);
            l.v247 = (0_i64 as i32);
            let _ = memset(&[l.v280, 0_i64, 9_i64]);
            l.v279 = (0_i64 as i32);
            l.v238 = -1_i64;
            l.v260 = (0_i64 as i128);
            let _ = ((l.ptr.wrapping_add(24_i64)), -1_i64);
            l.v232 = 0_i64;
            l.v266 = (0_i64 as i128);
            l.v267 = (0_i64 as i32);
            let _ = ((l.v280.wrapping_add(9_i64)), (l.v68 as i64));
            l.v261 = (((l.v61 as i64).wrapping_add(0_i64)) as f64);
            l.v262 = (0_i64 as i128);
            l.v240 = ((l.v20 as i64) as u64);
            l.v241 = l.v185;
            l.v242 = ((l.v20 as i64) as u64);
            l.v268 = 0_i64;
            let _ = (l.ptr, 0_i64);
            l.v243 = -1_i64;
            let _ = ((l.ptr.wrapping_add(16_i64)), (l.v89 as i64));
            let _ = ((l.ptr.wrapping_add(17_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(18_i64)), (l.v63 as i64));
            let _ = ((l.ptr.wrapping_add(19_i64)), (l.v77 as i64));
            l.v263 = (0_i64 as i128);
            l.v245 = -1_i64;
            let _ = ((l.ptr.wrapping_add(20_i64)), 131072_i64);
            l.a1 = l.v198;
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v198.wrapping_add(1072_i64))]); 0_i64 });
            let _ = sub_fb4c00(&[l.dest, l.v221]);
            l.v90 = (l.a1.wrapping_add(16_i64));
            return Some(if (l.v90 == l.a1) { 242 } else { 243 });
        }
        242 => {
            let _ = sub_1c96c0(&[l.a1]);
            return Some(243);
        }
        243 => {
            let _ = memcpy(&[((l.a1.wrapping_add(8_i64)).wrapping_add((792_i64.wrapping_mul(l.v90)))), l.dest, 792_i64]);
            l.v91 = (l.v90.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(16_i64)), l.v91);
            let _ = sub_fb5830(&[l.a1, (l.v9 as i64), (l.v91.wrapping_sub(1_i64))]);
            l.v51 = l.v191;
            return Some(if (((if ((l.v199 as i64) != 2_i64) { 1_i64 } else { 0_i64 }) & (l.v172 as i64)) != 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(286);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v65 = ((l.v189 as i64) as u64);
            return Some(if ((l.a1.wrapping_add(1076_i64)) == 1_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(293);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v103 = l.v196;
            return Some(if ((l.v65 as i64) != 0_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = free(&[l.v51]);
            return Some(253);
        }
        253 => {
            return Some(425);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v164 = ((l.v73 as i64) as i8);
            l.v165 = ((l.v79 as i64) as i8);
            l.v166 = ((l.v74 as i64) as i8);
            l.v167 = ((l.v78 as i64) as i8);
            l.v168 = ((l.v76 as i64) as i8);
            l.v169 = ((l.v75 as i64) as i8);
            l.v170 = ((l.v77 as i64) as i8);
            l.v216 = l.v69;
            l.v197 = ((l.v64 as i64) as f64);
            l.v81 = ((l.v68 as i64) as i8);
            l.v211 = ((l.v61 as i64) as i128);
            l.v187 = ((l.v50 as i64) as f64);
            l.v188 = ((l.v37 as i64) as f64);
            l.src = l.v194;
            l.v82 = malloc(&[(l.size as i64)]);
            return Some(if (l.v82 != 0_i64) { 256 } else { 258 });
        }
        256 => {
            l.v185 = l.v82;
            let _ = memcpy(&[l.v82, l.src, (l.v20 as i64)]);
            l.v37 = ((l.v188 as i64) as f64);
            l.v50 = ((l.v187 as i64) as f64);
            let _ = (((l.v61 as i64).wrapping_add(0_i64)), ((l.v211 as i64).wrapping_add(0_i64)));
            l.v68 = ((l.v81 as i64) as i8);
            l.v64 = ((l.v197 as i64) as f64);
            l.v69 = l.v216;
            l.v77 = ((l.v170 as i64) as i8);
            l.v75 = ((l.v169 as i64) as i8);
            l.v76 = ((l.v168 as i64) as i8);
            l.v78 = ((l.v167 as i64) as i8);
            l.v74 = ((l.v166 as i64) as i8);
            l.v79 = ((l.v165 as i64) as i8);
            l.v73 = ((l.v164 as i64) as i8);
            return Some(239);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = sub_16c973(&[1_i64, (l.v20 as i64)]);
            return Some(423);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v69 = l.v71;
            return Some(230);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(269);
        }
        265 => {
            l.v71 = ((l.v9 as i64).wrapping_add(552_i64));
            l.v72 = ((l.v69.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v70 as i64) < 1023_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(228);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.v71 = 0_i64;
            return Some(if ((l.v72 as i64) < 4503599627370495_i64) { 270 } else { 272 });
        }
        270 => {
            return Some(230);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(262);
        }
        273 => {
            return Some(274);
        }
        274 => {
            let _ = (((l.v9 as i64).wrapping_add(994_i64)), 0_i64);
            l.v63 = (0_i64 as u8);
            l.v64 = ((l.v190 as i64) as f64);
            return Some(if ((l.v38 as i64) == ((0.0_f64).to_bits() as i64)) { 275 } else { 277 });
        }
        275 => {
            return Some(215);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v38 = (((l.v38 as i64).wrapping_mul((l.v190 as i64))) as f64);
            l.v64 = ((l.v38 as i64) as f64);
            l.v108 = ((if (((l.v9 as i64).wrapping_add(988_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v198 = l.a1;
            l.v191 = l.v51;
            return Some(if ((l.v108 as i64) != 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(219);
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part7(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(if (((if ((l.v199 as i64) != 2_i64) { 1_i64 } else { 0_i64 }) & (l.v172 as i64)) == 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(247);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v65 = ((l.v189 as i64) as u64);
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 287 } else { 288 });
        }
        287 => {
            l.v66 = __readfsqword(&[4294965408_i64]);
            l.v67 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(289);
        }
        288 => {
            l.v66 = sub_a6f8f0(&[(l.v60 as i64), ((l.v58 as i64).wrapping_add(0_i64)), (l.v46 as i64), (l.v50 as i64), (l.v37 as i64), (l.v38 as i64), ((l.v61 as i64).wrapping_add(0_i64)), (l.v64 as i64)]);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(289);
        }
        289 => {
            let _ = __writefsqword(&[4294965408_i64, (l.v67 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v66 ^ ((l.v66.wrapping_shl((23_i64 as u32))) ^ ((l.v67 as i64) ^ (((l.v67 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v66 ^ (l.v66.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            l.v60 = ((((((l.v67 as i64).wrapping_add(l.v66)).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((0.02_f64).to_bits() as i64))))).wrapping_add(((-0.01_f64).to_bits() as i64))) as f64);
            let _ = (((l.v58 as i64).wrapping_add(0_i64)), ((l.v192 as i64).wrapping_add((l.v60 as i64))));
            l.v192 = (((l.v192 as i64).wrapping_add((l.v60 as i64))) as f64);
            return Some(if ((l.a1.wrapping_add(1076_i64)) != 1_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(251);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(if (((l.v9 as i64).wrapping_add(990_i64)) != 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(251);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v92 = (0_i64 as u64);
            return Some(if (l.v193 != -1_i64) { 297 } else { 298 });
        }
        297 => {
            l.v92 = ((l.size as i64) as u64);
            return Some(298);
        }
        298 => {
            let _ = ((l.v93 as i64), 1_i64);
            l.v94 = l.v194;
            return Some(if (l.v193 == -1_i64) { 299 } else { 300 });
        }
        299 => {
            l.v94 = (0_i64.wrapping_add(1_i64));
            return Some(300);
        }
        300 => {
            let _ = ((l.dest.wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = ((l.dest.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.dest.wrapping_add(2_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v92 as i64) != 0_i64) { 301 } else { 327 });
        }
        301 => {
            l.v95 = (l.v94.wrapping_add((l.v92 as i64)));
            l.v96 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(302);
        }
        302 => {
            l.v97 = (l.v94 as i32);
            return Some(if (((l.v97 as i64) & 128_i64) != 0_i64) { 303 } else { 321 });
        }
        303 => {
            l.v98 = (((l.v97 as i64) & 31_i64) as i32);
            l.v99 = (((l.v94.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v97 as i64) <= 223_i64) { 304 } else { 308 });
        }
        304 => {
            l.v94 = (l.v94 as i64).wrapping_add(2_i64);
            l.v97 = (((l.v99 as i64) | ((l.v98 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(if (((l.v97 as i64).wrapping_sub(48_i64)) <= 9_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(311);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(320);
        }
        308 => {
            l.v100 = ((((l.v99 as i64).wrapping_shl((6_i64 as u32))) | ((l.v94.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v97 as i64) < 240_i64) { 309 } else { 315 });
        }
        309 => {
            l.v94 = (l.v94 as i64).wrapping_add(3_i64);
            l.v102 = ((((l.v98 as i64).wrapping_shl((12_i64 as u32))) | (l.v100 as i64)) as i32);
            l.v97 = ((((((l.v97 as i64) >> 8) << 8) | (((l.v102 as i64) as u8) as i64))) as i32);
            return Some(if (((l.v102 as i64).wrapping_sub(48_i64)) <= 9_i64) { 310 } else { 314 });
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(if ((l.dest.wrapping_add(0_i64)) == (l.v96 as i64)) { 312 } else { 313 });
        }
        312 => {
            let _ = sub_1c9350(&[l.dest, (l.v96 as i64), 1_i64, 1_i64, 1_i64, (l.v60 as i64), ((l.v58 as i64).wrapping_add(0_i64)), (l.v46 as i64), (l.v50 as i64), (l.v37 as i64), (l.v38 as i64), ((l.v61 as i64).wrapping_add(0_i64)), (l.v64 as i64)]);
            l.v93 = ((l.dest.wrapping_add(1_i64)) as f64);
            return Some(313);
        }
        313 => {
            let _ = (((l.v93 as i64).wrapping_add(0_i64)), (l.v97 as i64));
            let _ = ((l.dest.wrapping_add(2_i64)), (l.v96 as i64));
            return Some(314);
        }
        314 => {
            return Some(319);
        }
        315 => {
            l.v101 = ((l.v94.wrapping_add(3_i64)) as u8);
            l.v94 = (l.v94 as i64).wrapping_add(4_i64);
            l.v97 = (((((l.v98 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v100 as i64).wrapping_shl((6_i64 as u32))) | ((l.v101 as i64) & 63_i64))) as i32);
            return Some(if (((l.v97 as i64).wrapping_sub(48_i64)) <= 9_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(311);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part8(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(325);
        }
        321 => {
            l.v94 = (l.v94 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v97 as i64).wrapping_sub(48_i64)) <= 9_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(311);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(if (l.v94 != l.v95) { 302 } else { 326 });
        }
        326 => {
            return Some(327);
        }
        327 => {
            let _ = qmemcpy(&[l.v212, l.dest, 24_i64]);
            let _ = ((l.ptr.wrapping_add(7_i64)), -1_i64);
            l.v282 = -1_i64;
            l.v313 = (0_i64 as i8);
            let _ = ((l.v283.wrapping_add(0_i64)), -1_i64);
            l.v295 = (-1_i64 as i8);
            let _ = qmemcpy(&[l.v296, l.v209, 0_i64]);
            l.v297 = 0_i64;
            let _ = ((l.v221.wrapping_add(0_i64)), 0_i64);
            l.v288 = (0_i64 as i32);
            l.v289 = (0_i64 as i32);
            l.v291 = (0_i64 as i32);
            l.v299 = 4607182418800017408_i64;
            l.v315 = (0_i64 as i8);
            l.v222 = 0_i64;
            l.v223 = 0_i64;
            l.v224 = 0_i64;
            l.v225 = 0_i64;
            l.v226 = 0_i64;
            l.v227 = 0_i64;
            l.v229 = 0_i64;
            l.v231 = 0_i64;
            l.v312 = (0_i64 as i8);
            l.v322 = (0_i64 as i16);
            l.v233 = 0_i64;
            l.v300 = (0_i64 as i128);
            l.v301 = (0_i64 as i128);
            l.v302 = (0_i64 as i128);
            l.v316 = 0_i64;
            l.v317 = (0_i64 as i8);
            l.v310 = (-1_i64 as i32);
            l.v235 = 0_i64;
            l.v236 = 0_i64;
            l.v237 = 0_i64;
            l.v239 = 0_i64;
            l.v240 = (0_i64 as u64);
            l.v242 = (0_i64 as u64);
            l.v303 = (0_i64 as i128);
            l.v318 = (0_i64 as i32);
            let _ = ((l.v283.wrapping_add(3_i64)), -1_i64);
            let _ = ((l.v283.wrapping_add(21_i64)), -1_i64);
            l.v244 = 0_i64;
            l.v245 = 0_i64;
            l.v246 = 0_i64;
            l.v248 = (((0.0_f64).to_bits() as i64) as f64);
            l.v250 = (((0.0_f64).to_bits() as i64) as f64);
            l.v252 = (((0.0_f64).to_bits() as i64) as f64);
            l.v254 = (((0.0_f64).to_bits() as i64) as f64);
            l.v293 = (0_i64 as i32);
            let _ = (((l.v255 as i64).wrapping_add(1_i64)), 0_i64);
            l.v258 = 0_i64;
            let _ = (((l.v259 as i64).wrapping_add(1_i64)), 0_i64);
            l.v321 = (0_i64 as i8);
            l.v304 = (0_i64 as i128);
            l.v305 = (0_i64 as i128);
            l.v306 = (0_i64 as i128);
            l.v307 = 0_i64;
            l.v319 = 0_i64;
            l.v284 = -1_i64;
            let _ = (((l.v260 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v262 as i64), 0_i64);
            let _ = ((l.v263 as i64), 0_i64);
            l.v264 = 0_i64;
            l.v294 = (0_i64 as i32);
            let _ = (((l.v266 as i64).wrapping_add(4_i64)), 0_i64);
            l.v268 = 0_i64;
            let _ = ((l.v275.wrapping_add(1_i64)), 0_i64);
            l.v311 = (0_i64 as i32);
            let _ = ((l.v280.wrapping_add(1_i64)), 0_i64);
            l.v309 = (0_i64 as i128);
            l.v308 = (0_i64 as i128);
            l.v287 = -1_i64;
            l.v320 = (33554432_i64 as i32);
            l.v314 = (1_i64 as i8);
            l.v104 = ((l.v182 as i64) as u8);
            l.v105 = 3_i64;
            return Some(if ((l.v182 as i64) != 0_i64) { 328 } else { 329 });
        }
        328 => {
            l.v106 = 0_i64;
            return Some(335);
        }
        329 => {
            return Some(if ((l.v181 as i64) != 0_i64) { 330 } else { 331 });
        }
        330 => {
            l.v106 = 0_i64;
            l.v105 = 4_i64;
            return Some(334);
        }
        331 => {
            l.v106 = 0_i64;
            return Some(if ((l.v183 as i64) != 0_i64) { 332 } else { 333 });
        }
        332 => {
            l.v106 = 0_i64;
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v107 = 0_i64;
            l.v108 = ((if (((l.v9 as i64).wrapping_add(160_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v109 = 1_i64;
            return Some(if (((l.v9 as i64).wrapping_add(160_i64)) != -1_i64) { 336 } else { 337 });
        }
        336 => {
            l.v109 = ((l.v9 as i64).wrapping_add(168_i64));
            return Some(337);
        }
        337 => {
            l.v297 = l.v106;
            return Some(if (!((l.v108 as i64) != 0_i64)) { 338 } else { 339 });
        }
        338 => {
            l.v107 = ((l.v9 as i64).wrapping_add(176_i64));
            return Some(339);
        }
        339 => {
            l.v298 = l.v105;
            let _ = ((l.v220.wrapping_add(0_i64)), l.v109);
            let _ = ((l.v220.wrapping_add(1_i64)), l.v107);
            let _ = ((l.dest.wrapping_add(0_i64)), l.v212);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(2_i64)), l.v220);
            let _ = ((l.dest.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v207 as i64), 0_i64, l.dest]);
            return Some(if ((l.ptr.wrapping_add(7_i64)) > 0_i64) { 340 } else { 341 });
        }
        340 => {
            let _ = free(&[(l.ptr.wrapping_add(15_i64))]);
            return Some(341);
        }
        341 => {
            let _ = ((l.ptr.wrapping_add(23_i64)), (l.v208 as i64));
            let _ = ((l.ptr.wrapping_add(7_i64)), (l.v207 as i64));
            l.v291 = ((l.v173 as i64) as i32);
            l.v110 = ((((l.v9 as i64).wrapping_add(993_i64)) | ((l.v9 as i64).wrapping_add(978_i64))) as i8);
            l.v111 = (((l.v9 as i64).wrapping_add(520_i64)) as i128);
            l.v292 = (0_i64 as i32);
            l.v299 = ((l.v111 as i64).wrapping_add(0_i64));
            l.v315 = ((((l.v110 as i64) & 1_i64) | (if (((l.v111 as i64).wrapping_add(0_i64)) != ((1.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as i8);
            l.v112 = (((l.v9 as i64).wrapping_add(1002_i64)) as i8);
            l.v113 = (1_i64 as i8);
            l.v114 = l.v191;
            l.v115 = (l.v189 as i64);
            return Some(if (((l.v9 as i64).wrapping_add(1001_i64)) == 0_i64) { 342 } else { 346 });
        }
        342 => {
            return Some(if ((l.v112 as i64) != 0_i64) { 343 } else { 344 });
        }
        343 => {
            l.v112 = (1_i64 as i8);
            l.v113 = (0_i64 as i8);
            return Some(345);
        }
        344 => {
            let _ = (((l.v116 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
            l.v113 = (((((_mm_cmpeq_sd(&[(l.v111 as i64), (l.v116 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
            l.v112 = (0_i64 as i8);
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            let _ = (((((l.v316 as u64) >> 16) as u8) as i64), (l.v113 as i64));
            let _ = (((((l.v316 as u64) >> 24) as u8) as i64), (l.v112 as i64));
            let _ = (((((l.v316 as u64) >> 8) as u8) as i64), 1_i64);
            l.v117 = 0_i64;
            return Some(if (((l.v9 as i64).wrapping_add(280_i64)) != 0_i64) { 347 } else { 348 });
        }
        347 => {
            l.v117 = (((((l.v117 as i64) >> 32) << 32) | ((((l.v9 as i64).wrapping_add(284_i64)) as u32) as i64)));
            return Some(348);
        }
        348 => {
            l.v108 = ((if (((l.v9 as i64).wrapping_add(536_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v289 = (1_i64 as i32);
            l.v290 = (l.v117 as i32);
            l.v118 = (1_i64 as i8);
            return Some(if ((l.v108 as i64) != 0_i64) { 349 } else { 350 });
        }
        349 => {
            l.v118 = (((l.v9 as i64).wrapping_add(979_i64)) as i8);
            return Some(350);
        }
        350 => {
            let _ = (((((l.v316 as u64) >> 48) as u8) as i64), (l.v118 as i64));
            let _ = (((l.v255 as i64).wrapping_add(1_i64)), 1_i64);
            l.v256 = ((l.v205 as i64) as f64);
            let _ = ((l.v257 as i64), (l.v206 as i64));
            let _ = (((l.v257 as i64).wrapping_add(1_i64)), (l.v190 as i64));
            let _ = ((l.v319.wrapping_add(5_i64)), (l.v174 as i64));
            l.v119 = (((l.v9 as i64).wrapping_add(728_i64)) as f64);
            return Some(if ((l.v175 as i64) != 0_i64) { 351 } else { 355 });
        }
        351 => {
            l.v120 = 4581421828931458171_i64;
            return Some(if ((l.v119 as i64) != ((0.0_f64).to_bits() as i64)) { 352 } else { 354 });
        }
        352 => {
            return Some(359);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(360);
        }
        355 => {
            l.v120 = 0_i64;
            return Some(if ((l.v119 as i64) == ((0.0_f64).to_bits() as i64)) { 356 } else { 358 });
        }
        356 => {
            return Some(361);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v120 = ((l.v9 as i64).wrapping_add(728_i64));
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part9(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            let _ = ((l.v300 as i64), l.v120);
            l.v313 = (1_i64 as i8);
            let _ = qmemcpy(&[l.dest, l.v212, 24_i64]);
            return Some(if ((l.v283.wrapping_add(0_i64)) > 0_i64) { 362 } else { 363 });
        }
        362 => {
            let _ = free(&[(l.v283.wrapping_add(1_i64))]);
            return Some(363);
        }
        363 => {
            let _ = qmemcpy(&[l.v283, l.dest, 24_i64]);
            let _ = ((l.v121 as i64), (l.dest.wrapping_add(0_i64)));
            l.v122 = (((l.v9 as i64).wrapping_add(328_i64)) as i8);
            l.v123 = (((l.v184 as i64).wrapping_add(0_i64)) as f64);
            return Some(match (l.v122 as i64) {
                0_i64 => 365, /* unrecovered variant at 0xfa0e10 */
                1_i64 => 367, /* unrecovered variant at 0xfa0e10 */
                2_i64 => 369, /* unrecovered variant at 0xfa0e10 */
                3_i64 => 371, /* unrecovered variant at 0xfa0e10 */
                4_i64 => 443, /* unrecovered variant at 0xfa0e10 */
                5_i64 => 445, /* unrecovered variant at 0xfa0e10 */
                _ => 452, /* unrecovered default arm at 0xfa0e10 */
            });
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(379);
        }
        366 => {
            return Some(367);
        }
        367 => {
            let _ = ((((((l.dest.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), ((l.v9 as i64).wrapping_add(329_i64)));
            return Some(379);
        }
        368 => {
            return Some(369);
        }
        369 => {
            l.v121 = (((l.v9 as i64).wrapping_add(336_i64)) as i128);
            let _ = ((l.dest.wrapping_add(1_i64)), (l.v121 as i64));
            return Some(379);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v20 = (((l.v9 as i64).wrapping_add(352_i64)) as u64);
            return Some(if ((l.v20 as i64) == 0_i64) { 372 } else { 374 });
        }
        372 => {
            let _ = ((l.v126 as i64), 1_i64);
            return Some(378);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v124 = ((l.v9 as i64).wrapping_add(344_i64));
            l.v125 = (malloc(&[((l.v9 as i64).wrapping_add(352_i64))]) as f64);
            return Some(if ((l.v125 as i64) == ((0.0_f64).to_bits() as i64)) { 375 } else { 377 });
        }
        375 => {
            return Some(259);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v126 = ((l.v125 as i64) as f64);
            let _ = memcpy(&[(l.v125 as i64), l.v124, (l.v20 as i64)]);
            l.v123 = (((l.v184 as i64).wrapping_add(0_i64)) as f64);
            return Some(378);
        }
        378 => {
            let _ = ((l.dest.wrapping_add(1_i64)), (l.v20 as i64));
            let _ = ((l.dest.wrapping_add(2_i64)), (l.v126 as i64));
            let _ = ((l.dest.wrapping_add(3_i64)), (l.v20 as i64));
            l.v114 = l.v191;
            l.v115 = (l.v189 as i64);
            return Some(379);
        }
        379 => {
            let _ = qmemcpy(&[l.v209, (l.dest.wrapping_add(1_i64)), 31_i64]);
            return Some(380);
        }
        380 => {
            return Some(if ((l.v295 as i64) != -1_i64) { 381 } else { 382 });
        }
        381 => {
            let _ = sub_f40b00(&[(l.v295 as i64), (l.v121 as i64), (l.v123 as i64)]);
            l.v123 = (((l.v184 as i64).wrapping_add(0_i64)) as f64);
            return Some(382);
        }
        382 => {
            l.v295 = ((l.v122 as i64) as i8);
            let _ = qmemcpy(&[l.v296, l.v209, 0_i64]);
            l.v321 = ((2_i64.wrapping_sub(((l.v9 as i64).wrapping_add(1000_i64)))) as i8);
            l.v233 = l.v218;
            l.v234 = (l.v123 as i64);
            l.v310 = ((l.v200 as i64) as i32);
            l.v307 = ((l.v9 as i64).wrapping_add(720_i64));
            return Some(if (l.v284 > 0_i64) { 383 } else { 384 });
        }
        383 => {
            let _ = free(&[l.v285]);
            return Some(384);
        }
        384 => {
            l.v284 = l.v115;
            l.v285 = l.v114;
            l.v286 = l.v115;
            let _ = (l.v131, ((1.0_f64).to_bits() as i64));
            l.v132 = 4607182418800017408_i64;
            return Some(if ((l.v176 as i64) == 0_i64) { 385 } else { 386 });
        }
        385 => {
            l.v132 = 0_i64;
            return Some(386);
        }
        386 => {
            l.v258 = 1_i64;
            let _ = ((l.v259 as i64), l.v132);
            l.v133 = 4607182418800017408_i64;
            return Some(if ((l.v177 as i64) == 0_i64) { 387 } else { 388 });
        }
        387 => {
            l.v133 = 0_i64;
            return Some(388);
        }
        388 => {
            let _ = (((l.v259 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v260 as i64), l.v133);
            l.v134 = 4607182418800017408_i64;
            return Some(if ((l.v178 as i64) == 0_i64) { 389 } else { 390 });
        }
        389 => {
            l.v134 = 0_i64;
            return Some(390);
        }
        390 => {
            let _ = (((l.v305 as i64).wrapping_add(1_i64)), l.v134);
            let _ = (((((l.v319 as u64) >> 8) as u8) as i64), (l.v178 as i64));
            l.v135 = 4607182418800017408_i64;
            return Some(if ((l.v179 as i64) == 0_i64) { 391 } else { 392 });
        }
        391 => {
            l.v135 = 0_i64;
            return Some(392);
        }
        392 => {
            let _ = ((l.v306 as i64), l.v135);
            l.v136 = 4607182418800017408_i64;
            return Some(if ((l.v180 as i64) == 0_i64) { 393 } else { 394 });
        }
        393 => {
            l.v136 = 0_i64;
            return Some(394);
        }
        394 => {
            let _ = (((l.v306 as i64).wrapping_add(1_i64)), l.v136);
            l.v137 = (((l.v9 as i64).wrapping_add(979_i64)) as i8);
            l.v320 = ((((((l.v320 as i64) >> 8) << 8) | (((l.v137 as i64) as u8) as i64))) as i32);
            let _ = ((((((l.v322 as i64) as u64) >> 8) as u8) as i64), fmin(&[((255.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), ((l.v9 as i64).wrapping_add(736_i64))])]));
            l.v316 = (((((l.v316 as i64) >> 8) << 8) | ((((l.v9 as i64).wrapping_add(992_i64)) as u8) as i64)));
            l.v138 = (((l.v181 as i64) | (if ((l.v181 as i64) != (l.v104 as i64)) { 1_i64 } else { 0_i64 })) as i8);
            l.v139 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v183 as i64) & 1_i64) == 0_i64) { 395 } else { 396 });
        }
        395 => {
            l.v139 = ((l.v190 as i64) as f64);
            return Some(396);
        }
        396 => {
            l.v140 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v138 as i64) == 0_i64) { 397 } else { 398 });
        }
        397 => {
            l.v140 = ((l.v139 as i64) as f64);
            return Some(398);
        }
        398 => {
            let _ = ((l.v308 as i64), (l.v140 as i64));
            l.v141 = (((l.v137 as i64) ^ 1_i64) as i8);
            return Some(if (((l.v9 as i64).wrapping_add(536_i64)) != ((0.0_f64).to_bits() as i64)) { 399 } else { 400 });
        }
        399 => {
            l.v141 = (0_i64 as i8);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part10(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = (((l.v302 as i64).wrapping_add(1_i64)), ((l.v9 as i64).wrapping_add(616_i64)));
            l.v108 = ((if (((l.v9 as i64).wrapping_add(704_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v142 = (((l.v9 as i64).wrapping_add(696_i64)) as f64);
            l.v213 = (0_i64 as i128);
            l.v214 = 0_i64;
            return Some(if (!((l.v108 as i64) != 0_i64)) { 401 } else { 402 });
        }
        401 => {
            l.v141 = (0_i64 as i8);
            return Some(402);
        }
        402 => {
            return Some(if ((l.v142 as i64) != ((0.0_f64).to_bits() as i64)) { 403 } else { 404 });
        }
        403 => {
            let _ = (l.v131, (l.v142 as i64));
            return Some(404);
        }
        404 => {
            l.v190 = (l.v131 as f64);
            return Some(if (l.v219 == 1_i64) { 405 } else { 406 });
        }
        405 => {
            l.v214 = (l.v219.wrapping_add(24_i64));
            l.v213 = ((l.v219.wrapping_add(8_i64)) as i128);
            return Some(406);
        }
        406 => {
            let _ = (((l.v184 as i64).wrapping_add(0_i64)), (l.v9 as i64));
            l.v191 = (((((l.v191 as i64) >> 8) << 8) | (((l.v183 as i64) as u8) as i64)));
            l.v143 = (1_i64 as i8);
            return Some(if ((l.v138 as i64) == 0_i64) { 407 } else { 408 });
        }
        407 => {
            l.v143 = ((l.v183 as i64) as i8);
            return Some(408);
        }
        408 => {
            l.v189 = ((((((l.v189 as i64) >> 8) << 8) | ((((l.v181 as i64) | (if ((l.v181 as i64) != (l.v104 as i64)) { 1_i64 } else { 0_i64 })) as u8) as i64))) as u64);
            let _ = memcpy(&[l.dest, l.v221, 1192_i64]);
            l.v150 = l.v198;
            l.v151 = (l.v198.wrapping_add(808_i64));
            return Some(if (l.v151 == (l.v198.wrapping_add(792_i64))) { 409 } else { 410 });
        }
        409 => {
            let _ = sub_1c9730(&[(l.v198.wrapping_add(792_i64)), (l.v144 as i64), (l.v145 as i64), (l.v146 as i64), (l.v147 as i64), (l.v148 as i64), (l.v149 as i64)]);
            return Some(410);
        }
        410 => {
            l.v152 = (l.v150.wrapping_add(800_i64));
            l.v153 = (1320_i64.wrapping_mul(l.v151));
            let _ = memcpy(&[((1320_i64.wrapping_mul(l.v151)).wrapping_add(l.v152)), l.dest, 1192_i64]);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1192_i64)))), 0_i64);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1224_i64)))), (l.v203 as i64));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1232_i64)))), (l.v192 as i64));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1240_i64)))), (l.v204 as i64));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1248_i64)))), (l.v213 as i64));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1264_i64)))), l.v214);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1272_i64)))), (l.v190 as i64));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1280_i64)))), (l.v143 as i64));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1281_i64)))), (l.v141 as i64));
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1288_i64)))), 0_i64);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1296_i64)))), 0_i64);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v152.wrapping_add((l.v153.wrapping_add(1312_i64)))), 1_i64);
            l.v20 = ((l.v151.wrapping_add(1_i64)) as u64);
            let _ = ((l.v150.wrapping_add(808_i64)), (l.v20 as i64));
            l.v60 = (((0.0_f64).to_bits() as i64) as f64);
            l.v9 = (((l.v184 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((((((l.v184 as i64).wrapping_add(0_i64)).wrapping_add(979_i64)) & 1_i64) | ((if ((((l.v184 as i64).wrapping_add(0_i64)).wrapping_add(536_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | ((l.v189 as i64) & 1_i64))) != 0_i64) { 411 } else { 415 });
        }
        411 => {
            l.v103 = l.v196;
            return Some(if ((((l.v184 as i64).wrapping_add(0_i64)).wrapping_add(988_i64)) != 0_i64) { 412 } else { 414 });
        }
        412 => {
            return Some(425);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(419);
        }
        415 => {
            l.v103 = l.v196;
            return Some(if ((l.v191 != 1_i64) || ((((l.v184 as i64).wrapping_add(0_i64)).wrapping_add(988_i64)) != 0_i64)) { 416 } else { 418 });
        }
        416 => {
            return Some(425);
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(419);
        }
        419 => {
            l.v154 = (((l.v20 as i64).wrapping_sub(1_i64)) as u32);
            l.v155 = ((l.v198.wrapping_add(16_i64)) as u64);
            l.v156 = (((l.v155 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v155 as i64) > (l.v156 as i64)) { 420 } else { 421 });
        }
        420 => {
            l.v157 = (l.v198.wrapping_add(8_i64));
            l.v158 = (792_i64.wrapping_mul((l.v156 as i64)));
            let _ = ((l.v157.wrapping_add((l.v158.wrapping_add(224_i64)))), 1_i64);
            let _ = ((l.v157.wrapping_add((l.v158.wrapping_add(228_i64)))), (l.v154 as i64));
            return Some(421);
        }
        421 => {
            l.v159 = (l.v154 as i64);
            return Some(if ((l.v20 as i64) <= (l.v154 as i64)) { 422 } else { 424 });
        }
        422 => {
            return Some(423);
        }
        423 => {
            let _ = sub_172658(&[l.v159, (l.v20 as i64), 0_i64]);
            return Some(424);
        }
        424 => {
            l.v160 = (1320_i64.wrapping_mul((l.v154 as i64)));
            let _ = ((l.v152.wrapping_add((l.v160.wrapping_add(1288_i64)))), 1_i64);
            let _ = ((l.v152.wrapping_add((l.v160.wrapping_add(1292_i64)))), (l.v156 as i64));
            let _ = ((l.v152.wrapping_add((l.v160.wrapping_add(1313_i64)))), 1_i64);
            return Some(425);
        }
        425 => {
            return Some(if (l.v193 > 0_i64) { 426 } else { 427 });
        }
        426 => {
            let _ = free(&[l.v194]);
            return Some(427);
        }
        427 => {
            return Some(if ((l.v199 as i64) != 2_i64) { 428 } else { 441 });
        }
        428 => {
            return Some(if (!((l.v171 as i64) != 0_i64)) { 429 } else { 430 });
        }
        429 => {
            let _ = free(&[l.v217]);
            return Some(430);
        }
        430 => {
            return Some(if (l.v202 != -1_i64) { 431 } else { 440 });
        }
        431 => {
            return Some(if (l.v103 != 0_i64) { 432 } else { 437 });
        }
        432 => {
            l.v161 = (l.v201.wrapping_add(8_i64));
            return Some(433);
        }
        433 => {
            return Some(if ((l.v161.wrapping_sub(1_i64)) != 0_i64) { 434 } else { 435 });
        }
        434 => {
            return Some(435);
        }
        435 => {
            l.v161 = (l.v161 as i64).wrapping_add(5_i64);
            l.v103 = (l.v103 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v103 != 0_i64) { 433 } else { 436 });
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(if (l.v202 != 0_i64) { 438 } else { 439 });
        }
        438 => {
            let _ = free(&[l.v201]);
            return Some(439);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0xfa0e10 | source=crates/kr-sim/src/world/manager.rs:2142 | blocks=440..455
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa0e10_part11(l: &mut LocalsFA0E10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f99ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            l._ret = sub_f99ed0(&[(l.v9 as i64), (l.v60 as i64), ((l.v58 as i64).wrapping_add(0_i64)), (l.v46 as i64), (l.v50 as i64), (l.v37 as i64), (l.v38 as i64), ((l.v61 as i64).wrapping_add(0_i64)), (l.v64 as i64)]);
            return None;
        }
        442 => {
            return Some(443);
        }
        443 => {
            let _ = sub_f40200(&[(l.dest.wrapping_add(1_i64)), ((l.v9 as i64).wrapping_add(344_i64)), ((l.v9 as i64).wrapping_add(352_i64)), (l.dest.wrapping_add(0_i64)), ((l.v184 as i64).wrapping_add(0_i64))]);
            l.v123 = (((l.v184 as i64).wrapping_add(0_i64)) as f64);
            return Some(379);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(if (((l.v9 as i64).wrapping_add(352_i64)) != 0_i64) { 446 } else { 449 });
        }
        446 => {
            l.v127 = ((l.v9 as i64).wrapping_add(336_i64));
            return Some(if (l.v127 == 0_i64) { 447 } else { 448 });
        }
        447 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(448);
        }
        448 => {
            let _ = sub_f40400(&[(l.v207 as i64), l.v127, ((l.v9 as i64).wrapping_add(344_i64)), (l.dest.wrapping_add(0_i64)), ((l.v184 as i64).wrapping_add(0_i64))]);
            l.v123 = (((l.v184 as i64).wrapping_add(0_i64)) as f64);
            return Some(450);
        }
        449 => {
            let _ = ((l.v207 as i64), 0_i64);
            l.v208 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(450);
        }
        450 => {
            let _ = ((l.dest.wrapping_add(3_i64)), (l.v208 as i64));
            let _ = ((l.dest.wrapping_add(1_i64)), (l.v207 as i64));
            return Some(379);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(380);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfa0e10 | size=8131B | source=crates/kr-sim/src/world/manager.rs:2142
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fa0e10(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64) -> i64 {
    let mut l = LocalsFA0E10 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        dest: 0_i64,
        ptr: 0_i64,
        size: 0_u64,
        src: 0_i64,
        v100: 0_i32,
        v101: 0_u8,
        v102: 0_i32,
        v103: 0_i64,
        v104: 0_u8,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: false,
        v109: 0_i64,
        v11: 0.0_f64,
        v110: 0_i8,
        v111: 0_i128,
        v112: 0_i8,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i128,
        v117: 0_i64,
        v118: 0_i8,
        v119: 0.0_f64,
        v12: 0.0_f64,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i8,
        v123: 0.0_f64,
        v124: 0_i64,
        v125: 0.0_f64,
        v126: 0.0_f64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_u64,
        v13: 0.0_f64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i8,
        v138: 0_i8,
        v139: 0.0_f64,
        v14: 0.0_f64,
        v140: 0.0_f64,
        v141: 0_i8,
        v142: 0.0_f64,
        v143: 0_i8,
        v144: 0.0_f64,
        v145: 0.0_f64,
        v146: 0.0_f64,
        v147: 0.0_f64,
        v148: 0.0_f64,
        v149: 0.0_f64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_u32,
        v155: 0_u64,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v163: 0.0_f64,
        v164: 0_i8,
        v165: 0_i8,
        v166: 0_i8,
        v167: 0_i8,
        v168: 0_i8,
        v169: 0_i8,
        v17: 0_i64,
        v170: 0_i8,
        v171: false,
        v172: 0_u8,
        v173: 0_u8,
        v174: 0_i16,
        v175: 0_i8,
        v176: 0_i8,
        v177: 0_i8,
        v178: 0_i8,
        v179: 0_i8,
        v18: 0_i64,
        v180: 0_i8,
        v181: 0_u8,
        v182: 0_u8,
        v183: 0_i8,
        v184: 0_i128,
        v185: 0_i64,
        v186: 0.0_f64,
        v187: 0.0_f64,
        v188: 0.0_f64,
        v189: 0_u64,
        v19: 0_u64,
        v190: 0.0_f64,
        v191: 0_i64,
        v192: 0.0_f64,
        v193: 0_i64,
        v194: 0_i64,
        v196: 0_i64,
        v197: 0.0_f64,
        v198: 0_i64,
        v199: 0.0_f64,
        v20: 0_u64,
        v200: 0_i32,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0.0_f64,
        v204: 0.0_f64,
        v205: 0.0_f64,
        v206: 0.0_f64,
        v207: 0_i128,
        v208: 0.0_f64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i64,
        v213: 0_i128,
        v214: 0_i64,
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
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_u64,
        v241: 0_i64,
        v242: 0_u64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i32,
        v248: 0.0_f64,
        v249: 0.0_f64,
        v25: 0_i128,
        v250: 0.0_f64,
        v251: 0.0_f64,
        v252: 0.0_f64,
        v253: 0.0_f64,
        v254: 0.0_f64,
        v255: 0_i128,
        v256: 0.0_f64,
        v257: 0_i128,
        v258: 0_i64,
        v259: 0_i128,
        v26: 0_i128,
        v260: 0_i128,
        v261: 0.0_f64,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_i64,
        v265: 0_i32,
        v266: 0_i128,
        v267: 0_i32,
        v268: 0_i64,
        v269: 0_i8,
        v27: 0.0_f64,
        v270: 0_i16,
        v271: 0_i8,
        v272: 0_i8,
        v273: 0_u8,
        v274: 0_i8,
        v275: 0_i64,
        v276: 0_i8,
        v277: 0_i8,
        v278: 0_i8,
        v279: 0_i32,
        v28: 0.0_f64,
        v280: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i32,
        v289: 0_i32,
        v29: 0.0_f64,
        v290: 0_i32,
        v291: 0_i32,
        v292: 0_i32,
        v293: 0_i32,
        v294: 0_i32,
        v295: 0_i8,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i128,
        v301: 0_i128,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i128,
        v305: 0_i128,
        v306: 0_i128,
        v307: 0_i64,
        v308: 0_i128,
        v309: 0_i128,
        v31: 0.0_f64,
        v310: 0_i32,
        v311: 0_i32,
        v312: 0_i8,
        v313: 0_i8,
        v314: 0_i8,
        v315: 0_i8,
        v316: 0_i64,
        v317: 0_i8,
        v318: 0_i32,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i32,
        v321: 0_i8,
        v322: 0_i16,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_u8,
        v33: 0.0_f64,
        v34: 0_i128,
        v35: 0.0_f64,
        v36: 0.0_f64,
        v37: 0.0_f64,
        v38: 0.0_f64,
        v39: 0.0_f64,
        v40: 0.0_f64,
        v41: 0_i128,
        v42: 0_i32,
        v43: 0_i32,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_i64,
        v50: 0.0_f64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_u64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v60: 0.0_f64,
        v61: 0_i128,
        v62: 0_u8,
        v63: 0_u8,
        v64: 0.0_f64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_u64,
        v68: 0_i8,
        v69: 0_i64,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i8,
        v74: 0_i8,
        v75: 0_i8,
        v76: 0_i8,
        v77: 0_i8,
        v78: 0_i8,
        v79: 0_i8,
        v80: 0_i32,
        v81: 0_i8,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i8,
        v85: 0_i64,
        v86: 0_i8,
        v87: 0_i8,
        v88: 0_i64,
        v89: 0_i8,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u64,
        v93: 0.0_f64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0.0_f64,
        v97: 0_i32,
        v98: 0_i32,
        v99: 0_i32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fa0e10_part0(&mut l, _pc),
            1 => sub_fa0e10_part1(&mut l, _pc),
            2 => sub_fa0e10_part2(&mut l, _pc),
            3 => sub_fa0e10_part3(&mut l, _pc),
            4 => sub_fa0e10_part4(&mut l, _pc),
            5 => sub_fa0e10_part5(&mut l, _pc),
            6 => sub_fa0e10_part6(&mut l, _pc),
            7 => sub_fa0e10_part7(&mut l, _pc),
            8 => sub_fa0e10_part8(&mut l, _pc),
            9 => sub_fa0e10_part9(&mut l, _pc),
            10 => sub_fa0e10_part10(&mut l, _pc),
            11 => sub_fa0e10_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=378 | chunks=10
#[allow(dead_code)]
struct LocalsFA32A0 {
    a1: i64,
    a10: f64,
    a2: u64,
    a3: f64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: f64,
    a9: f64,
    dest: i64,
    n: u64,
    s2: i64,
    size: u64,
    v10: i64,
    v100: i128,
    v101: i64,
    v102: f64,
    v103: i64,
    v104: i8,
    v105: f64,
    v106: i32,
    v107: f64,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i8,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: u32,
    v118: i64,
    v119: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v124: i8,
    v125: i8,
    v126: i8,
    v127: i8,
    v128: f64,
    v129: f64,
    v13: f64,
    v130: f64,
    v131: i128,
    v132: i128,
    v133: f64,
    v134: u64,
    v135: i8,
    v136: f64,
    v137: f64,
    v138: i32,
    v139: i32,
    v14: f64,
    v140: i32,
    v141: u32,
    v142: u32,
    v143: i8,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i32,
    v148: i32,
    v149: i32,
    v15: f64,
    v150: i32,
    v151: i128,
    v152: f64,
    v153: f64,
    v154: f64,
    v155: i64,
    v156: i8,
    v157: f64,
    v158: f64,
    v159: i8,
    v16: f64,
    v160: f64,
    v161: i64,
    v164: f64,
    v165: f64,
    v166: i8,
    v167: i8,
    v168: i64,
    v169: i64,
    v17: f64,
    v170: i64,
    v174: i8,
    v175: i32,
    v176: i128,
    v177: f64,
    v178: f64,
    v179: i64,
    v18: f64,
    v180: i64,
    v181: u64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: f64,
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
    v20: f64,
    v200: i64,
    v204: i8,
    v205: i128,
    v206: i64,
    v207: i128,
    v208: i64,
    v209: i32,
    v21: f64,
    v210: i64,
    v211: f64,
    v212: f64,
    v213: f64,
    v214: f64,
    v215: f64,
    v216: i128,
    v217: f64,
    v218: f64,
    v219: i128,
    v22: f64,
    v220: f64,
    v221: i128,
    v222: i128,
    v223: i64,
    v224: i128,
    v225: i128,
    v226: i32,
    v227: i32,
    v228: i32,
    v229: i128,
    v23: f64,
    v230: i32,
    v231: i32,
    v232: i32,
    v233: i8,
    v234: i16,
    v235: i8,
    v236: i8,
    v237: i8,
    v238: bool,
    v239: i32,
    v24: f64,
    v240: i8,
    v241: i8,
    v242: i8,
    v243: u8,
    v244: i8,
    v245: i8,
    v246: i8,
    v247: i8,
    v248: i32,
    v249: i16,
    v25: i128,
    v250: i8,
    v251: i32,
    v252: i16,
    v253: i8,
    v254: i128,
    v255: i16,
    v256: i8,
    v257: i8,
    v258: i32,
    v259: i8,
    v26: i64,
    v261: i8,
    v262: f64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v27: f64,
    v270: i64,
    v271: i64,
    v273: i64,
    v274: i64,
    v275: u64,
    v276: i64,
    v277: i64,
    v278: u64,
    v279: i32,
    v28: i128,
    v280: i32,
    v281: i32,
    v282: i32,
    v283: f64,
    v284: f64,
    v285: f64,
    v286: i64,
    v287: i64,
    v288: i128,
    v289: i64,
    v29: i128,
    v290: i128,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: f64,
    v295: f64,
    v296: f64,
    v297: f64,
    v298: i8,
    v299: i8,
    v30: f64,
    v300: i8,
    v301: i8,
    v302: i8,
    v303: i8,
    v304: i8,
    v305: i8,
    v306: i8,
    v307: i8,
    v308: i8,
    v309: i8,
    v31: f64,
    v310: i8,
    v311: i8,
    v312: i8,
    v313: i8,
    v314: u8,
    v315: i8,
    v318: u64,
    v32: u64,
    v33: i128,
    v34: i128,
    v35: f64,
    v36: f64,
    v37: i64,
    v38: f64,
    v39: i64,
    v40: f64,
    v41: f64,
    v42: f64,
    v43: f64,
    v44: i128,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: f64,
    v49: f64,
    v50: f64,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: f64,
    v55: f64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i32,
    v60: f64,
    v61: f64,
    v62: u64,
    v63: f64,
    v64: u64,
    v65: i64,
    v66: i8,
    v67: i8,
    v68: i8,
    v69: bool,
    v70: i8,
    v71: i64,
    v72: f64,
    v73: i32,
    v74: i8,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i32,
    v79: f64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: u64,
    v90: i64,
    v91: i64,
    v92: bool,
    v93: i128,
    v94: u32,
    v95: i128,
    v96: i128,
    v97: i64,
    v98: bool,
    v99: i8,
    _ret: i64,
}

// split-helper 1/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part0(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            l.v11 = ((l.a2 as i64) as u64);
            l.v13 = (((l.a2 as i64).wrapping_add(528_i64)) as f64);
            l.v14 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v13 as i64) == ((0.0_f64).to_bits() as i64)) { 1 } else { 2 });
        }
        1 => {
            l.v13 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(2);
        }
        2 => {
            return Some(if ((l.v13 as i64) >= ((0.0_f64).to_bits() as i64)) { 3 } else { 6 });
        }
        3 => {
            l.v14 = ((l.v13 as i64) as f64);
            return Some(if ((l.v13 as i64) > ((1.0_f64).to_bits() as i64)) { 4 } else { 5 });
        }
        4 => {
            l.v14 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(5);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v15 = (((l.v14 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v15 as i64) != 0_i64) { 7 } else { 10 });
        }
        7 => {
            l.v128 = ((l.v15 as i64) as f64);
            l.v16 = (sub_1fa22b0(&[(l.v15 as i64)]) as f64);
            l.v15 = ((l.v16 as i64) as f64);
            return Some(if (((l.v128 as i64).wrapping_sub((l.v16 as i64))) >= ((0.5_f64).to_bits() as i64)) { 8 } else { 9 });
        }
        8 => {
            l.v15 = (((l.v16 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = (((l.v11 as i64).wrapping_add(528_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v15 as i64).wrapping_div(_d) } }));
            l.v17 = (((l.v11 as i64).wrapping_add(584_i64)) as f64);
            l.v18 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v17 as i64) != ((0.0_f64).to_bits() as i64)) { 11 } else { 20 });
        }
        11 => {
            return Some(if ((l.v17 as i64) >= ((0.0_f64).to_bits() as i64)) { 12 } else { 15 });
        }
        12 => {
            l.v18 = (((l.v11 as i64).wrapping_add(584_i64)) as f64);
            return Some(if ((l.v17 as i64) > ((1.0_f64).to_bits() as i64)) { 13 } else { 14 });
        }
        13 => {
            l.v18 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v19 = (((l.v18 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v19 as i64) != 0_i64) { 16 } else { 19 });
        }
        16 => {
            l.v129 = ((l.v19 as i64) as f64);
            l.v20 = (sub_1fa22b0(&[(l.v19 as i64)]) as f64);
            l.v19 = ((l.v20 as i64) as f64);
            return Some(if (((l.v129 as i64).wrapping_sub((l.v20 as i64))) >= ((0.5_f64).to_bits() as i64)) { 17 } else { 18 });
        }
        17 => {
            l.v19 = (((l.v20 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = (((l.v11 as i64).wrapping_add(584_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v19 as i64).wrapping_div(_d) } }));
            return Some(20);
        }
        20 => {
            l.v21 = (((l.v11 as i64).wrapping_add(592_i64)) as f64);
            l.v22 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v21 as i64) != ((0.0_f64).to_bits() as i64)) { 21 } else { 30 });
        }
        21 => {
            return Some(if ((l.v21 as i64) >= ((0.0_f64).to_bits() as i64)) { 22 } else { 25 });
        }
        22 => {
            l.v22 = (((l.v11 as i64).wrapping_add(592_i64)) as f64);
            return Some(if ((l.v21 as i64) > ((1.0_f64).to_bits() as i64)) { 23 } else { 24 });
        }
        23 => {
            l.v22 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v23 = (((l.v22 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v23 as i64) != 0_i64) { 26 } else { 29 });
        }
        26 => {
            l.v130 = ((l.v23 as i64) as f64);
            l.v24 = (sub_1fa22b0(&[(l.v23 as i64)]) as f64);
            l.v23 = ((l.v24 as i64) as f64);
            return Some(if (((l.v130 as i64).wrapping_sub((l.v24 as i64))) >= ((0.5_f64).to_bits() as i64)) { 27 } else { 28 });
        }
        27 => {
            l.v23 = (((l.v24 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            let _ = (((l.v11 as i64).wrapping_add(592_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v23 as i64).wrapping_div(_d) } }));
            return Some(30);
        }
        30 => {
            return Some(if ((((l.v11 as i64).wrapping_add(64_i64)) == 1_i64) && (((l.v11 as i64).wrapping_add(72_i64)) != ((0.0_f64).to_bits() as i64))) { 31 } else { 61 });
        }
        31 => {
            let _ = (((l.v25 as i64).wrapping_add(0_i64)), 0_i64);
            l.v26 = 0_i64;
            let _ = ((l.v27 as i64), ((!(_mm_cmpeq_sd(&[(l.v25 as i64), 0_i64]).wrapping_add(0_i64))) & ((l.v25 as i64).wrapping_add(0_i64))));
            return Some(if ((l.v27 as i64) >= ((0.0_f64).to_bits() as i64)) { 32 } else { 35 });
        }
        32 => {
            l.v26 = (l.v27 as i64);
            return Some(if ((l.v27 as i64) > ((100.0_f64).to_bits() as i64)) { 33 } else { 34 });
        }
        33 => {
            l.v26 = 4636737291354636288_i64;
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = (((l.v11 as i64).wrapping_add(64_i64)), 1_i64);
            let _ = (((l.v11 as i64).wrapping_add(72_i64)), l.v26);
            l.v28 = (((l.v11 as i64).wrapping_add(88_i64)) as i128);
            l.v29 = (0_i64 as i128);
            return Some(if (((l.v28 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 36 } else { 55 });
        }
        36 => {
            l.v28 = (0_i64 as i128);
            return Some(if (((l.v11 as i64).wrapping_add(80_i64)) != 0_i64) { 37 } else { 54 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if (((l.v28 as i64).wrapping_add(0_i64)) < ((0.0_f64).to_bits() as i64)) { 39 } else { 49 });
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part1(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (((l.v29 as i64).wrapping_add(0_i64)), (((l.v29 as i64).wrapping_add(0_i64)).wrapping_mul(((10.0_f64).to_bits() as i64))));
            return Some(if (((((l.v29 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 41 } else { 47 });
        }
        41 => {
            l.v131 = ((l.v29 as i64) as i128);
            let _ = (((l.v29 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((l.v29 as i64).wrapping_add(0_i64))]));
            return Some(if ((((l.v131 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v29 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) { 42 } else { 43 });
        }
        42 => {
            let _ = (((l.v29 as i64).wrapping_add(0_i64)), (((l.v29 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(46);
        }
        43 => {
            return Some(if (((if (((l.v29 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v131 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = (((l.v29 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = (((l.v11 as i64).wrapping_add(80_i64)), 1_i64);
            let _ = (((l.v11 as i64).wrapping_add(88_i64)), (({ let _d = ((10.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v29 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(62);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v29 = ((l.v28 as i64) as i128);
            return Some(if (((l.v28 as i64).wrapping_add(0_i64)) > ((10.0_f64).to_bits() as i64)) { 51 } else { 52 });
        }
        51 => {
            l.v29 = (0_i64 as i128);
            return Some(52);
        }
        52 => {
            return Some(40);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(59);
        }
        55 => {
            return Some(if (((l.v11 as i64).wrapping_add(80_i64)) != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(38);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v28 = (0_i64 as i128);
            return Some(50);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v30 = (((l.v11 as i64).wrapping_add(616_i64)) as f64);
            return Some(if (0_i64 != 0_i64) { 63 } else { 67 });
        }
        63 => {
            let _ = (0_i64, 0_i64);
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            l.v136 = ((l.v30 as i64) as f64);
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            l.v30 = ((l.v136 as i64) as f64);
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v136 as i64) < ((0.0_f64).to_bits() as i64)) { 64 } else { 66 });
        }
        64 => {
            return Some(74);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(71);
        }
        67 => {
            l.v31 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v30 as i64) < ((0.0_f64).to_bits() as i64)) { 68 } else { 70 });
        }
        68 => {
            return Some(74);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v31 = ((0_i64.wrapping_add(((-1.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v30 as i64) <= (l.v31 as i64)) { 72 } else { 73 });
        }
        72 => {
            l.v31 = ((l.v30 as i64) as f64);
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = (((l.v11 as i64).wrapping_add(616_i64)), (l.v31 as i64));
            l.v32 = (((((l.v11 as i64).wrapping_add(728_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) as u64);
            let _ = sub_1fa2550(&[]);
            return Some(if ((l.v32 as i64) >= 2047_i64) { 75 } else { 83 });
        }
        75 => {
            l.v33 = (0_i64 as i128);
            l.v34 = (0_i64 as i128);
            return Some(if (((0.0_f64).to_bits() as i64) != 0_i64) { 76 } else { 82 });
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if (((l.v34 as i64).wrapping_add(0_i64)) > ((l.v33 as i64).wrapping_add(0_i64))) { 78 } else { 80 });
        }
        78 => {
            return Some(93);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part2(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(89);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(87);
        }
        83 => {
            l.v34 = (0_i64 as i128);
            return Some(if (((l.v33 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 84 } else { 86 });
        }
        84 => {
            return Some(77);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v33 = (0_i64 as i128);
            return Some(if (((l.v34 as i64).wrapping_add(0_i64)) <= ((0.0_f64).to_bits() as i64)) { 88 } else { 92 });
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v34 = ((l.v33 as i64) as i128);
            return Some(if (((l.v33 as i64).wrapping_add(0_i64)) > ((1.0_f64).to_bits() as i64)) { 90 } else { 91 });
        }
        90 => {
            l.v34 = (0_i64 as i128);
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (((l.v34 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(if (((((l.v34 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 94 } else { 100 });
        }
        94 => {
            l.v132 = ((l.v34 as i64) as i128);
            l.v35 = (sub_1fa22b0(&[((l.v34 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if ((((l.v132 as i64).wrapping_add(0_i64)).wrapping_sub((l.v35 as i64))) >= ((0.5_f64).to_bits() as i64)) { 95 } else { 96 });
        }
        95 => {
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((l.v35 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(99);
        }
        96 => {
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (l.v35 as i64));
            return Some(if (((if ((l.v35 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v132 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 97 } else { 98 });
        }
        97 => {
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = (((l.v11 as i64).wrapping_add(728_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v34 as i64).wrapping_add(0_i64)).wrapping_div(_d) } }));
            return Some(if (((l.v11 as i64).wrapping_add(96_i64)) == 1_i64) { 101 } else { 108 });
        }
        101 => {
            l.v36 = (((l.v11 as i64).wrapping_add(104_i64)) as f64);
            l.v37 = 0_i64;
            return Some(if ((l.v36 as i64) != ((0.0_f64).to_bits() as i64)) { 102 } else { 107 });
        }
        102 => {
            return Some(if ((l.v36 as i64) >= ((0.0_f64).to_bits() as i64)) { 103 } else { 106 });
        }
        103 => {
            l.v37 = ((l.v11 as i64).wrapping_add(104_i64));
            return Some(if ((l.v36 as i64) > ((2000.0_f64).to_bits() as i64)) { 104 } else { 105 });
        }
        104 => {
            l.v37 = 4656510908468559872_i64;
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = (((l.v11 as i64).wrapping_add(96_i64)), 1_i64);
            let _ = (((l.v11 as i64).wrapping_add(104_i64)), l.v37);
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if (((l.v11 as i64).wrapping_add(112_i64)) == 1_i64) { 109 } else { 116 });
        }
        109 => {
            l.v38 = (((l.v11 as i64).wrapping_add(120_i64)) as f64);
            l.v39 = 0_i64;
            return Some(if ((l.v38 as i64) != ((0.0_f64).to_bits() as i64)) { 110 } else { 115 });
        }
        110 => {
            return Some(if ((l.v38 as i64) >= ((0.0_f64).to_bits() as i64)) { 111 } else { 114 });
        }
        111 => {
            l.v39 = ((l.v11 as i64).wrapping_add(120_i64));
            return Some(if ((l.v38 as i64) > ((2000.0_f64).to_bits() as i64)) { 112 } else { 113 });
        }
        112 => {
            l.v39 = 4656510908468559872_i64;
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            let _ = (((l.v11 as i64).wrapping_add(112_i64)), 1_i64);
            let _ = (((l.v11 as i64).wrapping_add(120_i64)), l.v39);
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v40 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v11 as i64).wrapping_add(536_i64)) != ((0.0_f64).to_bits() as i64)) { 117 } else { 118 });
        }
        117 => {
            let _ = (((l.v11 as i64).wrapping_add(979_i64)), 1_i64);
            return Some(118);
        }
        118 => {
            l.v41 = (((l.v11 as i64).wrapping_add(544_i64)) as f64);
            return Some(if ((l.v41 as i64) == ((0.0_f64).to_bits() as i64)) { 119 } else { 120 });
        }
        119 => {
            l.v41 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part3(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v41 as i64) >= ((0.0_f64).to_bits() as i64)) { 121 } else { 124 });
        }
        121 => {
            l.v40 = ((l.v41 as i64) as f64);
            return Some(if ((l.v41 as i64) > ((100.0_f64).to_bits() as i64)) { 122 } else { 123 });
        }
        122 => {
            l.v40 = (((100.0_f64).to_bits() as i64) as f64);
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v42 = (((l.v40 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))) as f64);
            return Some(if ((l.v42 as i64) != 0_i64) { 125 } else { 128 });
        }
        125 => {
            l.v133 = ((l.v42 as i64) as f64);
            l.v43 = (sub_1fa22b0(&[(l.v42 as i64)]) as f64);
            l.v42 = ((l.v43 as i64) as f64);
            return Some(if (((l.v133 as i64).wrapping_sub((l.v43 as i64))) >= ((0.5_f64).to_bits() as i64)) { 126 } else { 127 });
        }
        126 => {
            l.v42 = (((l.v43 as i64).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            let _ = (((l.v44 as i64).wrapping_add(0_i64)), ({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v42 as i64).wrapping_div(_d) } }));
            let _ = (((l.v11 as i64).wrapping_add(544_i64)), ((!(_mm_cmpeq_sd(&[0_i64, (l.v44 as i64)]).wrapping_add(0_i64))) & ((l.v44 as i64).wrapping_add(0_i64))));
            return Some(if ((((l.v11 as i64).wrapping_add(994_i64)) == 1_i64) && (((l.v11 as i64).wrapping_add(979_i64)) != 0_i64)) { 129 } else { 130 });
        }
        129 => {
            let _ = (((l.v11 as i64).wrapping_add(994_i64)), 0_i64);
            return Some(130);
        }
        130 => {
            let _ = memcpy(&[l.dest, (l.v11 as i64), 1024_i64]);
            return Some(if ((l.v308 as i64) == 0_i64) { 131 } else { 195 });
        }
        131 => {
            l.v56 = 0_i64;
            l.v11 = ((l.size as i64) as u64);
            return Some(if (l.v267 != -1_i64) { 132 } else { 133 });
        }
        132 => {
            l.v56 = (l.size as i64);
            return Some(133);
        }
        133 => {
            l.v10 = (0_i64.wrapping_add(1_i64));
            l.v57 = l.v268;
            return Some(if (l.v267 == -1_i64) { 134 } else { 135 });
        }
        134 => {
            l.v57 = (0_i64.wrapping_add(1_i64));
            return Some(135);
        }
        135 => {
            return Some(if (l.v56 < 0_i64) { 136 } else { 137 });
        }
        136 => {
            let _ = sub_16c9a0(&[l.v46, l.v47, l.v45]);
            return Some(137);
        }
        137 => {
            l.v32 = (0_i64 as u64);
            return Some(if (l.v56 != 0_i64) { 138 } else { 142 });
        }
        138 => {
            l.v58 = malloc(&[l.v56]);
            return Some(if (l.v58 == 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(269);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v10 = l.v58;
            let _ = memcpy(&[l.v58, l.v57, l.v56]);
            return Some(143);
        }
        142 => {
            l.v11 = (0_i64 as u64);
            return Some(143);
        }
        143 => {
            l.v59 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v294 as i64)])]) as i32);
            return Some(if ((l.v294 as i64) == ((0.0_f64).to_bits() as i64)) { 144 } else { 145 });
        }
        144 => {
            l.v59 = (0_i64 as i32);
            return Some(145);
        }
        145 => {
            l.v60 = ((l.v285 as i64) as f64);
            l.v61 = (l.v287 as f64);
            return Some(if ((l.v285 as i64) == ((0.0_f64).to_bits() as i64)) { 146 } else { 147 });
        }
        146 => {
            l.v60 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(147);
        }
        147 => {
            l.v62 = ((((l.v287 & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) as u64);
            l.v63 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v287 >= 0_i64) { 148 } else { 156 });
        }
        148 => {
            l.v63 = (l.v287 as f64);
            l.v64 = ((l.v287.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v62 as i64) < 1023_i64) { 149 } else { 155 });
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v134 = ((l.v11 as i64) as u64);
            return Some(if ((l.v64 as i64) < 4503599627370495_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(162);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(193);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(160);
        }
        156 => {
            l.v64 = ((l.v287.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v62 as i64) < 1023_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(150);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part4(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f99ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v63 = (((0.0_f64).to_bits() as i64) as f64);
            l.v134 = ((l.v11 as i64) as u64);
            return Some(if ((l.v64 as i64) < 4503599627370495_i64) { 161 } else { 192 });
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v145 = l.a1;
            l.v65 = (l.a1.wrapping_add(16_i64));
            l.v66 = ((l.v301 as i64) as i8);
            l.v67 = ((l.v302 as i64) as i8);
            l.v124 = ((l.v303 as i64) as i8);
            l.v68 = ((l.v304 as i64) as i8);
            l.v143 = ((l.v305 as i64) as i8);
            l.v126 = ((l.v307 as i64) as i8);
            l.v69 = (1_i64 != 0_i64);
            return Some(if ((l.v299 as i64) != 0_i64) { 163 } else { 180 });
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v72 = (fmax(&[(l.v284 as i64), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v73 = (fmin(&[fmax(&[(l.v262 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            return Some(if ((l.v262 as i64) == ((0.0_f64).to_bits() as i64)) { 165 } else { 166 });
        }
        165 => {
            l.v73 = (0_i64 as i32);
            return Some(166);
        }
        166 => {
            return Some(if ((l.v261 as i64) == 0_i64) { 167 } else { 168 });
        }
        167 => {
            l.v73 = (0_i64 as i32);
            return Some(168);
        }
        168 => {
            l.v32 = ((l.v314 as i64) as u64);
            l.v74 = ((l.v306 as i64) as i8);
            return Some(if ((l.v300 as i64) == 0_i64) { 169 } else { 170 });
        }
        169 => {
            l.v74 = (0_i64 as i8);
            return Some(170);
        }
        170 => {
            l.v210 = l.v65;
            l.v211 = ((l.a3 as i64) as f64);
            l.v212 = ((l.a4 as i64) as f64);
            l.v213 = ((l.a5 as i64) as f64);
            l.v214 = ((l.a6 as i64) as f64);
            l.v215 = ((l.a7 as i64) as f64);
            let _ = ((l.v208.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v208.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v208.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v208.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v208.wrapping_add(19_i64)), -1_i64);
            let _ = ((l.v208.wrapping_add(8_i64)), 0_i64);
            l.v232 = (0_i64 as i32);
            l.v233 = ((l.v124 as i64) as i8);
            l.v226 = ((l.v59 as i64) as i32);
            l.v234 = (0_i64 as i16);
            l.v216 = (0_i64 as i128);
            l.v235 = ((l.v309 as i64) as i8);
            l.v236 = (0_i64 as i8);
            l.v217 = ((l.v72 as i64) as f64);
            l.v218 = ((l.v60 as i64) as f64);
            l.v237 = ((l.v300 as i64) as i8);
            l.v238 = ((l.v69 as i64) != 0_i64);
            let _ = ((l.v208.wrapping_add(13_i64)), 0_i64);
            let _ = ((l.v208.wrapping_add(15_i64)), 0_i64);
            l.v227 = (0_i64 as i32);
            l.v240 = (0_i64 as i8);
            l.v239 = (0_i64 as i32);
            let _ = ((l.v208.wrapping_add(22_i64)), -1_i64);
            l.v241 = ((l.v310 as i64) as i8);
            l.v219 = (0_i64 as i128);
            l.v220 = ((l.v61 as i64) as f64);
            l.v242 = ((l.v126 as i64) as i8);
            l.v228 = ((l.v73 as i64) as i32);
            l.v243 = ((l.v314 as i64) as u8);
            l.v244 = (0_i64 as i8);
            l.v245 = ((l.v66 as i64) as i8);
            l.v246 = ((l.v67 as i64) as i8);
            l.v247 = ((l.v143 as i64) as i8);
            l.v221 = (0_i64 as i128);
            l.v209 = (0_i64 as i32);
            l.v248 = (0_i64 as i32);
            l.v249 = (0_i64 as i16);
            let _ = ((l.v208.wrapping_add(25_i64)), -1_i64);
            l.v250 = (0_i64 as i8);
            l.v222 = (0_i64 as i128);
            l.v259 = (-1_i64 as i8);
            let _ = ((l.v208.wrapping_add(17_i64)), 0_i64);
            l.v229 = (0_i64 as i128);
            l.v230 = (0_i64 as i32);
            l.v252 = (0_i64 as i16);
            l.v251 = (0_i64 as i32);
            l.v253 = ((l.v74 as i64) as i8);
            l.v223 = l.v286;
            l.v224 = (0_i64 as i128);
            let _ = ((l.v208.wrapping_add(28_i64)), -1_i64);
            l.v231 = (0_i64 as i32);
            l.v254 = (0_i64 as i128);
            let _ = ((l.v208.wrapping_add(31_i64)), -1_i64);
            l.v255 = (0_i64 as i16);
            l.v256 = ((l.v313 as i64) as i8);
            l.v257 = ((l.v68 as i64) as i8);
            l.v225 = (0_i64 as i128);
            let _ = ((l.v208.wrapping_add(34_i64)), -1_i64);
            l.v258 = (131072_i64 as i32);
            l.a1 = l.v145;
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v145.wrapping_add(1072_i64))]); 0_i64 });
            let _ = sub_fb4c00(&[0_i64, l.v208]);
            l.v11 = ((l.v145.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v11 as i64) == l.v145) { 171 } else { 172 });
        }
        171 => {
            let _ = sub_1c96c0(&[l.v145]);
            return Some(172);
        }
        172 => {
            l.v75 = (l.v145.wrapping_add(8_i64));
            let _ = memcpy(&[(l.v75.wrapping_add((792_i64.wrapping_mul((l.v11 as i64))))), 0_i64, 792_i64]);
            let _ = ((l.v145.wrapping_add(16_i64)), ((l.v11 as i64).wrapping_add(1_i64)));
            return Some(if (((l.v32 as i64) == 0_i64) && (((l.v297 as i64) == ((0.0_f64).to_bits() as i64)) && (((l.v296 as i64) != ((2.0_f64).to_bits() as i64)) && ((l.v298 as i64) == 0_i64)))) { 173 } else { 176 });
        }
        173 => {
            return Some(if (((l.v11 as i64).wrapping_add(1_i64)) <= (l.v11 as i64)) { 174 } else { 175 });
        }
        174 => {
            let _ = sub_172658(&[(l.v11 as i64), ((l.v11 as i64).wrapping_add(1_i64)), 0_i64]);
            return Some(175);
        }
        175 => {
            let _ = ((l.v75.wrapping_add(((792_i64.wrapping_mul((l.v11 as i64))).wrapping_add(786_i64)))), 1_i64);
            return Some(176);
        }
        176 => {
            return Some(if ((l.v134 as i64) != 0_i64) { 177 } else { 178 });
        }
        177 => {
            let _ = free(&[l.v10]);
            return Some(178);
        }
        178 => {
            let _ = sub_fb5830(&[l.v145, l.dest, (l.v11 as i64)]);
            return Some(196);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v156 = ((l.v302 as i64) as i8);
            l.v204 = ((l.v301 as i64) as i8);
            l.v70 = ((l.v304 as i64) as i8);
            l.v158 = ((l.v60 as i64) as f64);
            l.v160 = ((l.v61 as i64) as f64);
            let _ = sub_30bae0(&[0_i64, l.v10, (l.v134 as i64), (l.v63 as i64)]);
            l.v71 = l.s2;
            return Some(if ((l.v318 as i64) >= 5_i64) { 181 } else { 186 });
        }
        181 => {
            l.v69 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 == 0_i64) { 182 } else { 185 });
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v61 = ((l.v160 as i64) as f64);
            l.v60 = ((l.v158 as i64) as f64);
            l.v68 = ((l.v70 as i64) as i8);
            l.v66 = ((l.v204 as i64) as i8);
            l.v67 = ((l.v156 as i64) as i8);
            return Some(164);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(190);
        }
        186 => {
            l.v69 = (0_i64 != 0_i64);
            return Some(if (0_i64 == 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(183);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            let _ = free(&[l.v71]);
            return Some(183);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v61 = ((l.v63 as i64) as f64);
            return Some(162);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(if (((l.a1.wrapping_add(1076_i64)) != 1_i64) || ((l.v309 as i64) != 0_i64)) { 197 } else { 199 });
        }
        197 => {
            l._ret = sub_f99ed0(&[l.dest, (l.v48 as i64), (l.v49 as i64), (l.v50 as i64), (l.v51 as i64), (l.v52 as i64), (l.v53 as i64), (l.v54 as i64), (l.v55 as i64)]);
            return None;
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v76 = l.v267;
            return Some(if (l.v267 == -1_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part5(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb5da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v155 = -1_i64;
            return Some(208);
        }
        201 => {
            l.v32 = ((l.size as i64) as u64);
            return Some(if ((l.size as i64) != 0_i64) { 202 } else { 206 });
        }
        202 => {
            l.v10 = l.v268;
            l.v77 = malloc(&[(l.size as i64)]);
            return Some(if (l.v77 == 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(257);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v169 = l.v77;
            l.v155 = (l.v32 as i64);
            let _ = memcpy(&[l.v77, l.v10, (l.v32 as i64)]);
            return Some(207);
        }
        206 => {
            l.v169 = 1_i64;
            l.v155 = 0_i64;
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v127 = ((l.v298 as i64) as i8);
            l.v190 = (l.dest.wrapping_add(0_i64));
            l.v191 = (l.dest.wrapping_add(1_i64));
            l.v147 = ((l.v279 as i64) as i32);
            l.v148 = ((l.v280 as i64) as i32);
            l.v149 = ((l.v281 as i64) as i32);
            l.v150 = ((l.v282 as i64) as i32);
            l.v157 = ((l.v283 as i64) as f64);
            l.v196 = (l.dest.wrapping_add(2_i64));
            l.v197 = (l.dest.wrapping_add(3_i64));
            l.v205 = ((l.v288 as i64) as i128);
            l.v161 = l.v289;
            l.v192 = (l.dest.wrapping_add(4_i64));
            l.v193 = (l.dest.wrapping_add(5_i64));
            l.v194 = (l.dest.wrapping_add(6_i64));
            l.v195 = (l.dest.wrapping_add(7_i64));
            l.v186 = (l.dest.wrapping_add(8_i64));
            l.v187 = (l.dest.wrapping_add(9_i64));
            l.v188 = (l.dest.wrapping_add(10_i64));
            l.v189 = (l.dest.wrapping_add(11_i64));
            l.v125 = ((l.v311 as i64) as i8);
            l.v184 = l.v263;
            l.v185 = l.v264;
            l.v199 = l.v292;
            l.v207 = ((l.v290 as i64) as i128);
            l.v200 = l.v291;
            l.v78 = (fmin(&[fmax(&[(l.v262 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as i32);
            l.v198 = l.v293;
            l.v183 = l.v265;
            return Some(if ((l.v262 as i64) == ((0.0_f64).to_bits() as i64)) { 209 } else { 210 });
        }
        209 => {
            l.v78 = (0_i64 as i32);
            return Some(210);
        }
        210 => {
            return Some(if ((l.v261 as i64) == 0_i64) { 211 } else { 212 });
        }
        211 => {
            l.v78 = (0_i64 as i32);
            return Some(212);
        }
        212 => {
            l.v182 = l.v266;
            l.v159 = ((l.v315 as i64) as i8);
            l.v79 = ((l.v295 as i64) as f64);
            l.v144 = (l.v295 as i64);
            l.v146 = l.a1;
            return Some(if ((l.v314 as i64) != 0_i64) { 213 } else { 271 });
        }
        213 => {
            l.v32 = (2334062114499817305_i64 as u64);
            return Some(if ((l.v270 == -1_i64) || ({ let _ = ({ l.v11 = ((l.n as i64) as u64); (l.v11 as i64) }); ((l.n as i64) == 0_i64) })) { 214 } else { 262 });
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v11 = (12_i64 as u64);
            l.v82 = malloc(&[12_i64]);
            return Some(if (l.v82 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(260);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v81 = l.v82;
            let _ = qmemcpy(&[l.v82, ("Your Ad Here".as_ptr() as i64), 12_i64]);
            return Some(219);
        }
        219 => {
            return Some(if ((sub_fb5da0(&[0_i64, 7_i64, l.v81]) == 0_i64) && (sub_fb5da0(&[0_i64, 2_i64, l.v81]) == 0_i64)) { 220 } else { 222 });
        }
        220 => {
            return Some(224);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v11 = (12_i64 as u64);
            l.v83 = malloc(&[12_i64]);
            return Some(if (l.v83 != 0_i64) { 223 } else { 259 });
        }
        223 => {
            l.v10 = l.v83;
            let _ = qmemcpy(&[l.v83, ("Your Ad Here".as_ptr() as i64), 12_i64]);
            let _ = free(&[l.v81]);
            l.v81 = l.v10;
            return Some(224);
        }
        224 => {
            l.v170 = (l.v11 as i64);
            return Some(if (l.v273 == -1_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(250);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v32 = ((l.v275 as i64) as u64);
            return Some(if ((l.v275 as i64) == 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(250);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v84 = l.v274;
            l.v85 = malloc(&[(l.v275 as i64)]);
            return Some(if (l.v85 != 0_i64) { 231 } else { 256 });
        }
        231 => {
            l.v10 = l.v85;
            let _ = memcpy(&[l.v85, l.v84, (l.v32 as i64)]);
            return Some(if ((l.v32 as i64) != -1_i64) { 232 } else { 249 });
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v180 = l.v10;
            return Some(if ((l.v276 == -1_i64) || ({ let _ = ({ l.v11 = ((l.v278 as i64) as u64); (l.v11 as i64) }); ((l.v278 as i64) == 0_i64) })) { 234 } else { 240 });
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v88 = malloc(&[7_i64]);
            return Some(if (l.v88 != 0_i64) { 236 } else { 238 });
        }
        236 => {
            let _ = ((l.v88.wrapping_add(3_i64)), 808464432_i64);
            l.v168 = l.v88;
            let _ = (l.v88, 808464419_i64);
            l.v11 = (7_i64 as u64);
            return Some(243);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(252);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part6(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v10 = l.v277;
            l.v87 = malloc(&[(l.v278 as i64)]);
            return Some(if (l.v87 != 0_i64) { 241 } else { 247 });
        }
        241 => {
            l.v168 = l.v87;
            let _ = memcpy(&[l.v87, l.v10, (l.v11 as i64)]);
            return Some(if ((l.v11 as i64) != -1_i64) { 242 } else { 245 });
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v179 = l.v81;
            l.v76 = l.v267;
            return Some(272);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(235);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(269);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v32 = (7_i64 as u64);
            l.v86 = malloc(&[7_i64]);
            return Some(if (l.v86 == 0_i64) { 251 } else { 254 });
        }
        251 => {
            return Some(252);
        }
        252 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(260);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v10 = l.v86;
            let _ = ((l.v86.wrapping_add(3_i64)), 862270309_i64);
            let _ = (l.v86, 1697867043_i64);
            return Some(233);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            let _ = sub_16c973(&[1_i64, (l.v32 as i64)]);
            return Some(375);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = sub_16c973(&[1_i64, 12_i64]);
            return Some(257);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v10 = l.v271;
            l.v80 = malloc(&[(l.n as i64)]);
            return Some(if (l.v80 != 0_i64) { 263 } else { 268 });
        }
        263 => {
            l.v81 = l.v80;
            let _ = memcpy(&[l.v80, l.v10, (l.v11 as i64)]);
            return Some(if ((l.v11 as i64) != -1_i64) { 264 } else { 266 });
        }
        264 => {
            return Some(219);
        }
        265 => {
            return Some(266);
        }
        266 => {
            return Some(215);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = sub_16c973(&[1_i64, (l.v11 as i64)]);
            return Some(252);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v170 = -1_i64;
            return Some(272);
        }
        272 => {
            l.v89 = (0_i64 as u64);
            return Some(if (l.v76 != -1_i64) { 273 } else { 274 });
        }
        273 => {
            l.v89 = ((l.size as i64) as u64);
            return Some(274);
        }
        274 => {
            l.v90 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v76 != -1_i64) { 275 } else { 276 });
        }
        275 => {
            l.v90 = l.v268;
            return Some(276);
        }
        276 => {
            l.v135 = (1_i64 as i8);
            l.v181 = ((l.v32 as i64) as u64);
            return Some(if ((l.v312 as i64) == 0_i64) { 277 } else { 291 });
        }
        277 => {
            let _ = sub_30bae0(&[0_i64, l.v90, (l.v89 as i64), (l.v79 as i64)]);
            l.v91 = l.s2;
            return Some(if ((l.v318 as i64) >= 5_i64) { 278 } else { 282 });
        }
        278 => {
            l.v92 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 == 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(284);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part7(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(289);
        }
        282 => {
            l.v92 = (0_i64 != 0_i64);
            return Some(if (0_i64 == 0_i64) { 283 } else { 288 });
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if (!((l.v92 as i64) != 0_i64)) { 285 } else { 286 });
        }
        285 => {
            let _ = (((l.v93 as i64).wrapping_add(0_i64)), (l.v283 as i64));
            l.v79 = ((_mm_cmpneq_sd(&[0_i64, (l.v93 as i64)]).wrapping_add(0_i64)) as f64);
            l.v135 = (((((l.v79 as i64) as u8) as i64) & 1_i64) as i8);
            return Some(286);
        }
        286 => {
            return Some(292);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            let _ = free(&[l.v91]);
            return Some(284);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            let _ = sub_30bae0(&[0_i64, l.v90, (l.v89 as i64), (l.v79 as i64)]);
            l.v97 = l.s2;
            return Some(if ((l.v318 as i64) >= 5_i64) { 293 } else { 298 });
        }
        293 => {
            l.v98 = ((if (bcmp(&[0_i64, l.s2, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (0_i64 == 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(302);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(300);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v98 = (0_i64 != 0_i64);
            return Some(if (0_i64 != 0_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(300);
        }
        300 => {
            let _ = free(&[l.v97]);
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v99 = (2_i64 as i8);
            return Some(if ((l.v98 as i64) != 0_i64) { 303 } else { 307 });
        }
        303 => {
            let _ = (((l.v100 as i64).wrapping_add(0_i64)), (l.v283 as i64));
            l.v99 = (((((_mm_cmpeq_sd(&[0_i64, (l.v100 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
            return Some(if ((l.v135 as i64) != 0_i64) { 304 } else { 305 });
        }
        304 => {
            l.v101 = 4581421828931458171_i64;
            return Some(306);
        }
        305 => {
            l.v101 = 0_i64;
            return Some(306);
        }
        306 => {
            l.v144 = l.v101;
            return Some(307);
        }
        307 => {
            l.v52 = ((l.v297 as i64) as f64);
            return Some(if ((l.v297 as i64) == ((0.0_f64).to_bits() as i64)) { 308 } else { 313 });
        }
        308 => {
            l.v103 = 0_i64;
            l.v104 = (0_i64 as i8);
            l.v105 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v285 as i64) != ((0.0_f64).to_bits() as i64)) { 309 } else { 311 });
        }
        309 => {
            return Some(354);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(325);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v95 = ((l.a7 as i64) as i128);
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), ({ let _d = ((5.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.a7 as i64).wrapping_div(_d) } }));
            l.v137 = ((l.v297 as i64) as f64);
            return Some(if (((({ let _d = ((5.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.a7 as i64).wrapping_div(_d) } }).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 314 } else { 320 });
        }
        314 => {
            l.v151 = ((l.v95 as i64) as i128);
            l.v102 = (sub_1fa22b0(&[((l.v95 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if ((((l.v151 as i64).wrapping_add(0_i64)).wrapping_sub((l.v102 as i64))) >= ((0.5_f64).to_bits() as i64)) { 315 } else { 316 });
        }
        315 => {
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), ((l.v102 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v52 = ((l.v137 as i64) as f64);
            return Some(319);
        }
        316 => {
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), (l.v102 as i64));
            l.v52 = ((l.v137 as i64) as f64);
            return Some(if (((if ((l.v102 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v151 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 317 } else { 318 });
        }
        317 => {
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part8(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f99ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v96 = ((l.a6 as i64) as i128);
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), ({ let _d = ((5.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.a6 as i64).wrapping_div(_d) } }));
            l.v104 = (1_i64 as i8);
            l.v103 = 1_i64;
            return Some(if (((({ let _d = ((5.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.a6 as i64).wrapping_div(_d) } }).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 321 } else { 344 });
        }
        321 => {
            l.v105 = ((l.v52 as i64) as f64);
            return Some(if ((l.v285 as i64) != ((0.0_f64).to_bits() as i64)) { 322 } else { 324 });
        }
        322 => {
            return Some(354);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v106 = (0_i64 as i32);
            return Some(if ((l.v300 as i64) != 1_i64) { 326 } else { 334 });
        }
        326 => {
            return Some(if ((l.v52 as i64) == ((0.0_f64).to_bits() as i64)) { 327 } else { 329 });
        }
        327 => {
            return Some(361);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v108 = (l.v146.wrapping_add(928_i64));
            return Some(if (l.v108 == (l.v146.wrapping_add(912_i64))) { 331 } else { 332 });
        }
        331 => {
            l.v166 = ((l.v104 as i64) as i8);
            l.v141 = ((l.v94 as i64) as u32);
            l.v139 = ((l.v106 as i64) as i32);
            l.v164 = ((l.v105 as i64) as f64);
            l.v153 = (((l.v95 as i64).wrapping_add(0_i64)) as f64);
            l.v177 = (((l.v96 as i64).wrapping_add(0_i64)) as f64);
            let _ = sub_1c9810(&[(l.v146.wrapping_add(912_i64))]);
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), (l.v177 as i64));
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), (l.v153 as i64));
            l.v105 = ((l.v164 as i64) as f64);
            l.v106 = ((l.v139 as i64) as i32);
            l.v94 = ((l.v141 as i64) as u32);
            l.v104 = ((l.v166 as i64) as i8);
            return Some(332);
        }
        332 => {
            l.v109 = (l.v146.wrapping_add(920_i64));
            l.v110 = (1296_i64.wrapping_mul(l.v108));
            let _ = ((l.v109.wrapping_add(l.v110)), l.v190);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(8_i64)))), l.v191);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(16_i64)))), l.v183);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(24_i64)))), l.v182);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(32_i64)))), l.v184);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(40_i64)))), l.v185);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(48_i64)))), l.v186);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(56_i64)))), l.v187);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(64_i64)))), l.v188);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(72_i64)))), l.v189);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(80_i64)))), l.v192);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(88_i64)))), l.v193);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(96_i64)))), l.v194);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(104_i64)))), l.v195);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(112_i64)))), l.v196);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(120_i64)))), l.v197);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(144_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(160_i64)))), l.v103);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(168_i64)))), ((l.v95 as i64).wrapping_add(0_i64)));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(176_i64)))), l.v103);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(184_i64)))), ((l.v96 as i64).wrapping_add(0_i64)));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(192_i64)))), l.v103);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(200_i64)))), 4617315517961601024_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(208_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(224_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(240_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(256_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(272_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(288_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(304_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(320_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(336_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(352_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(368_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(400_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(416_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(432_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(448_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(464_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(480_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(496_i64)))), 1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(504_i64)))), 4607182418800017408_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(512_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(528_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(544_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(560_i64)))), l.v155);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(568_i64)))), l.v169);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(576_i64)))), l.v155);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(584_i64)))), -1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(608_i64)))), -1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(632_i64)))), -1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(776_i64)))), l.v170);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(784_i64)))), l.v179);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(792_i64)))), l.v170);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(800_i64)))), (l.v181 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(808_i64)))), l.v180);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(816_i64)))), (l.v181 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(824_i64)))), (l.v11 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(832_i64)))), l.v168);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(840_i64)))), (l.v11 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(848_i64)))), -1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(872_i64)))), -1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(896_i64)))), (l.v147 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(900_i64)))), (l.v148 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(904_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(912_i64)))), (l.v149 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(916_i64)))), (l.v150 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(920_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(928_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(936_i64)))), -1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(968_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(984_i64)))), (l.v157 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(992_i64)))), l.v144);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1000_i64)))), l.v199);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1008_i64)))), (l.v207 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1024_i64)))), l.v200);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1032_i64)))), l.v198);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1040_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1048_i64)))), (l.v105 as i64));
            l.v49 = (((0.0_f64).to_bits() as i64) as f64);
            l.v50 = (((0.0_f64).to_bits() as i64) as f64);
            l.v51 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1104_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1088_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1072_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1056_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1120_i64)))), (l.v205 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1136_i64)))), l.v161);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1144_i64)))), -1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1148_i64)))), (l.v78 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1152_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1154_i64)))), (l.v127 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1155_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1156_i64)))), (l.v135 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1157_i64)))), (l.v125 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1158_i64)))), 65537_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1162_i64)))), 1_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1163_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1165_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1166_i64)))), (l.v104 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1169_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1167_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1170_i64)))), (l.v159 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1179_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1171_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1181_i64)))), (l.v99 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1182_i64)))), 0_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1184_i64)))), 2_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1192_i64)))), 5_i64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1200_i64)))), (l.a3 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1208_i64)))), (l.a4 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1216_i64)))), (l.a5 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1224_i64)))), (l.a6 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1232_i64)))), (l.a7 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1240_i64)))), (l.a8 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1248_i64)))), (l.a9 as i64));
            l.v48 = ((l.a10 as i64) as f64);
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1256_i64)))), (l.a10 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1288_i64)))), (l.v106 as i64));
            let _ = ((l.v109.wrapping_add((l.v110.wrapping_add(1292_i64)))), (l.v94 as i64));
            let _ = ((l.v146.wrapping_add(928_i64)), (l.v108.wrapping_add(1_i64)));
            l._ret = sub_f99ed0(&[l.dest, (l.v48 as i64), (l.v49 as i64), (l.v50 as i64), (l.v51 as i64), (l.v52 as i64), (l.v53 as i64), (l.v54 as i64), (l.v55 as i64)]);
            return None;
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(if ((l.v308 as i64) != 0_i64) { 335 } else { 341 });
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(if ((l.v52 as i64) == ((0.0_f64).to_bits() as i64)) { 337 } else { 339 });
        }
        337 => {
            return Some(361);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(330);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v94 = (((l.v146.wrapping_add(16_i64)).wrapping_sub(1_i64)) as u32);
            l.v106 = (1_i64 as i32);
            return Some(336);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v152 = (((l.v95 as i64).wrapping_add(0_i64)) as f64);
            l.v176 = ((l.v96 as i64) as i128);
            l.v107 = (sub_1fa22b0(&[((l.v96 as i64).wrapping_add(0_i64))]) as f64);
            return Some(if ((((l.v176 as i64).wrapping_add(0_i64)).wrapping_sub((l.v107 as i64))) >= ((0.5_f64).to_bits() as i64)) { 345 } else { 346 });
        }
        345 => {
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), ((l.v107 as i64).wrapping_add(((1.0_f64).to_bits() as i64))));
            l.v52 = ((l.v137 as i64) as f64);
            return Some(350);
        }
        346 => {
            l.v52 = ((l.v137 as i64) as f64);
            return Some(if (((if ((l.v107 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(l.v176 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 347 } else { 348 });
        }
        347 => {
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), (l.v107 as i64));
            return Some(349);
        }
        348 => {
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v105 = ((l.v52 as i64) as f64);
            l.v104 = (1_i64 as i8);
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), (l.v152 as i64));
            return Some(if ((l.v285 as i64) == ((0.0_f64).to_bits() as i64)) { 351 } else { 353 });
        }
        351 => {
            return Some(325);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(if ((l.v308 as i64) == 0_i64) { 355 } else { 357 });
        }
        355 => {
            return Some(342);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v106 = (0_i64 as i32);
            return Some(if ((l.v52 as i64) != ((0.0_f64).to_bits() as i64)) { 358 } else { 360 });
        }
        358 => {
            return Some(330);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0xfa32a0 | source=crates/kr-sim/src/world/manager.rs:2307 | blocks=360..378
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_fa32a0_part9(l: &mut LocalsFA32A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f99ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(if ((l.v315 as i64) != 0_i64) { 362 } else { 365 });
        }
        362 => {
            l.v111 = 0_i64;
            return Some(if ((l.v279 as i64) != 0_i64) { 363 } else { 364 });
        }
        363 => {
            l.v111 = (((((l.v111 as i64) >> 32) << 32) | (((l.v280 as i64) as u32) as i64)));
            return Some(364);
        }
        364 => {
            l.v175 = (l.v111 as i32);
            l.v112 = 6_i64;
            l.v113 = (4_i64 as i8);
            l.v138 = (1_i64 as i32);
            return Some(366);
        }
        365 => {
            l.v112 = 5_i64;
            l.v138 = (0_i64 as i32);
            l.v113 = (0_i64 as i8);
            return Some(366);
        }
        366 => {
            l.v114 = (l.v146.wrapping_add(808_i64));
            return Some(if (l.v114 == (l.v146.wrapping_add(792_i64))) { 367 } else { 368 });
        }
        367 => {
            l.v167 = ((l.v104 as i64) as i8);
            l.v142 = ((l.v94 as i64) as u32);
            l.v140 = ((l.v106 as i64) as i32);
            l.v165 = ((l.v105 as i64) as f64);
            l.v154 = (((l.v95 as i64).wrapping_add(0_i64)) as f64);
            l.v178 = (((l.v96 as i64).wrapping_add(0_i64)) as f64);
            l.v206 = l.v112;
            l.v174 = ((l.v113 as i64) as i8);
            let _ = sub_1c9730(&[(l.v146.wrapping_add(792_i64)), ((0.0_f64).to_bits() as i64), (l.v105 as i64), ((l.v95 as i64).wrapping_add(0_i64)), ((l.v96 as i64).wrapping_add(0_i64)), (l.v52 as i64), (l.v53 as i64)]);
            l.v113 = ((l.v174 as i64) as i8);
            l.v112 = l.v206;
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), (l.v178 as i64));
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), (l.v154 as i64));
            l.v105 = ((l.v165 as i64) as f64);
            l.v106 = ((l.v140 as i64) as i32);
            l.v94 = ((l.v142 as i64) as u32);
            l.v104 = ((l.v167 as i64) as i8);
            return Some(368);
        }
        368 => {
            l.v115 = (l.v146.wrapping_add(800_i64));
            l.v116 = (1320_i64.wrapping_mul(l.v114));
            let _ = ((l.v115.wrapping_add(l.v116)), l.v190);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(8_i64)))), l.v191);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(16_i64)))), l.v183);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(24_i64)))), l.v182);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(32_i64)))), l.v184);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(40_i64)))), l.v185);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(48_i64)))), l.v186);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(56_i64)))), l.v187);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(64_i64)))), l.v188);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(72_i64)))), l.v189);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(80_i64)))), l.v192);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(88_i64)))), l.v193);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(96_i64)))), l.v194);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(104_i64)))), l.v195);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(112_i64)))), l.v196);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(120_i64)))), l.v197);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(144_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(160_i64)))), l.v103);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(168_i64)))), ((l.v95 as i64).wrapping_add(0_i64)));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(176_i64)))), l.v103);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(184_i64)))), ((l.v96 as i64).wrapping_add(0_i64)));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(192_i64)))), l.v103);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(200_i64)))), 4617315517961601024_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(208_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(224_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(240_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(256_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(272_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(288_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(304_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(320_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(336_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(352_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(368_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(400_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(416_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(432_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(448_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(464_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(480_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(496_i64)))), 1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(504_i64)))), 4607182418800017408_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(512_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(528_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(544_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(560_i64)))), l.v155);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(568_i64)))), l.v169);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(576_i64)))), l.v155);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(584_i64)))), -1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(608_i64)))), -1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(632_i64)))), -1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(776_i64)))), l.v170);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(784_i64)))), l.v179);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(792_i64)))), l.v170);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(800_i64)))), (l.v181 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(808_i64)))), l.v180);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(816_i64)))), (l.v181 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(824_i64)))), (l.v11 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(832_i64)))), l.v168);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(840_i64)))), (l.v11 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(848_i64)))), -1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(872_i64)))), -1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(896_i64)))), (l.v147 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(900_i64)))), (l.v148 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(904_i64)))), (l.v138 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(908_i64)))), (l.v175 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(912_i64)))), (l.v149 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(916_i64)))), (l.v150 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(920_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(928_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(936_i64)))), -1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(968_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(984_i64)))), (l.v157 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(992_i64)))), l.v144);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1000_i64)))), l.v199);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1008_i64)))), (l.v207 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1024_i64)))), l.v200);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1032_i64)))), l.v198);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1040_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1048_i64)))), (l.v105 as i64));
            l.v49 = (((0.0_f64).to_bits() as i64) as f64);
            l.v50 = (((0.0_f64).to_bits() as i64) as f64);
            l.v51 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1104_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1088_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1072_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1056_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1120_i64)))), (l.v205 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1136_i64)))), l.v161);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1144_i64)))), -1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1148_i64)))), (l.v78 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1152_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1154_i64)))), (l.v127 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1155_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1156_i64)))), (l.v135 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1157_i64)))), (l.v125 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1158_i64)))), 65537_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1162_i64)))), 1_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1163_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1165_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1166_i64)))), (l.v104 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1169_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1167_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1170_i64)))), (l.v159 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1179_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1171_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1181_i64)))), (l.v99 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1182_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1183_i64)))), (l.v113 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1184_i64)))), 2_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1192_i64)))), l.v112);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1200_i64)))), (l.a3 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1208_i64)))), (l.a4 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1216_i64)))), (l.a5 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1224_i64)))), (l.a6 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1232_i64)))), (l.a7 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1240_i64)))), (l.a8 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1248_i64)))), (l.a9 as i64));
            l.v48 = ((l.a10 as i64) as f64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1256_i64)))), (l.a10 as i64));
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1288_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1296_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v115.wrapping_add((l.v116.wrapping_add(1312_i64)))), 1_i64);
            l.v10 = (l.v114.wrapping_add(1_i64));
            let _ = ((l.v146.wrapping_add(808_i64)), l.v10);
            return Some(if ((l.v106 as i64) != 0_i64) { 369 } else { 376 });
        }
        369 => {
            l.v117 = ((l.v10.wrapping_sub(1_i64)) as u32);
            return Some(if ((l.v146.wrapping_add(16_i64)) > (l.v94 as i64)) { 370 } else { 371 });
        }
        370 => {
            l.v118 = (l.v146.wrapping_add(8_i64));
            l.v119 = (792_i64.wrapping_mul((l.v94 as i64)));
            let _ = ((l.v118.wrapping_add((l.v119.wrapping_add(224_i64)))), 1_i64);
            let _ = ((l.v118.wrapping_add((l.v119.wrapping_add(228_i64)))), (l.v117 as i64));
            return Some(371);
        }
        371 => {
            l.v120 = (l.v117 as i64);
            return Some(if (l.v10 > (l.v117 as i64)) { 372 } else { 374 });
        }
        372 => {
            l.v121 = (l.v146.wrapping_add(800_i64));
            l.v122 = (1320_i64.wrapping_mul(l.v120));
            let _ = ((l.v121.wrapping_add((l.v122.wrapping_add(1288_i64)))), 1_i64);
            let _ = ((l.v121.wrapping_add((l.v122.wrapping_add(1292_i64)))), (l.v94 as i64));
            let _ = ((l.v121.wrapping_add((l.v122.wrapping_add(1313_i64)))), 1_i64);
            l._ret = sub_f99ed0(&[l.dest, (l.v48 as i64), (l.v49 as i64), (l.v50 as i64), (l.v51 as i64), (l.v52 as i64), (l.v53 as i64), (l.v54 as i64), (l.v55 as i64)]);
            return None;
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            let _ = sub_172658(&[l.v120, l.v10, 0_i64]);
            return Some(376);
        }
        376 => {
            l._ret = sub_f99ed0(&[l.dest, (l.v48 as i64), (l.v49 as i64), (l.v50 as i64), (l.v51 as i64), (l.v52 as i64), (l.v53 as i64), (l.v54 as i64), (l.v55 as i64)]);
            return None;
        }
        377 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xfa32a0 | size=9071B | source=crates/kr-sim/src/world/manager.rs:2307
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fa32a0(mut a1: i64, mut a2: u64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64) -> i64 {
    let mut l = LocalsFA32A0 {
        a1,
        a10,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        dest: 0_i64,
        n: 0_u64,
        s2: 0_i64,
        size: 0_u64,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0.0_f64,
        v103: 0_i64,
        v104: 0_i8,
        v105: 0.0_f64,
        v106: 0_i32,
        v107: 0.0_f64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_u32,
        v118: 0_i64,
        v119: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v124: 0_i8,
        v125: 0_i8,
        v126: 0_i8,
        v127: 0_i8,
        v128: 0.0_f64,
        v129: 0.0_f64,
        v13: 0.0_f64,
        v130: 0.0_f64,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0.0_f64,
        v134: 0_u64,
        v135: 0_i8,
        v136: 0.0_f64,
        v137: 0.0_f64,
        v138: 0_i32,
        v139: 0_i32,
        v14: 0.0_f64,
        v140: 0_i32,
        v141: 0_u32,
        v142: 0_u32,
        v143: 0_i8,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i32,
        v148: 0_i32,
        v149: 0_i32,
        v15: 0.0_f64,
        v150: 0_i32,
        v151: 0_i128,
        v152: 0.0_f64,
        v153: 0.0_f64,
        v154: 0.0_f64,
        v155: 0_i64,
        v156: 0_i8,
        v157: 0.0_f64,
        v158: 0.0_f64,
        v159: 0_i8,
        v16: 0.0_f64,
        v160: 0.0_f64,
        v161: 0_i64,
        v164: 0.0_f64,
        v165: 0.0_f64,
        v166: 0_i8,
        v167: 0_i8,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0.0_f64,
        v170: 0_i64,
        v174: 0_i8,
        v175: 0_i32,
        v176: 0_i128,
        v177: 0.0_f64,
        v178: 0.0_f64,
        v179: 0_i64,
        v18: 0.0_f64,
        v180: 0_i64,
        v181: 0_u64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0.0_f64,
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
        v20: 0.0_f64,
        v200: 0_i64,
        v204: 0_i8,
        v205: 0_i128,
        v206: 0_i64,
        v207: 0_i128,
        v208: 0_i64,
        v209: 0_i32,
        v21: 0.0_f64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: 0.0_f64,
        v213: 0.0_f64,
        v214: 0.0_f64,
        v215: 0.0_f64,
        v216: 0_i128,
        v217: 0.0_f64,
        v218: 0.0_f64,
        v219: 0_i128,
        v22: 0.0_f64,
        v220: 0.0_f64,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i64,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0_i32,
        v227: 0_i32,
        v228: 0_i32,
        v229: 0_i128,
        v23: 0.0_f64,
        v230: 0_i32,
        v231: 0_i32,
        v232: 0_i32,
        v233: 0_i8,
        v234: 0_i16,
        v235: 0_i8,
        v236: 0_i8,
        v237: 0_i8,
        v238: false,
        v239: 0_i32,
        v24: 0.0_f64,
        v240: 0_i8,
        v241: 0_i8,
        v242: 0_i8,
        v243: 0_u8,
        v244: 0_i8,
        v245: 0_i8,
        v246: 0_i8,
        v247: 0_i8,
        v248: 0_i32,
        v249: 0_i16,
        v25: 0_i128,
        v250: 0_i8,
        v251: 0_i32,
        v252: 0_i16,
        v253: 0_i8,
        v254: 0_i128,
        v255: 0_i16,
        v256: 0_i8,
        v257: 0_i8,
        v258: 0_i32,
        v259: 0_i8,
        v26: 0_i64,
        v261: 0_i8,
        v262: 0.0_f64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v27: 0.0_f64,
        v270: 0_i64,
        v271: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_u64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_u64,
        v279: 0_i32,
        v28: 0_i128,
        v280: 0_i32,
        v281: 0_i32,
        v282: 0_i32,
        v283: 0.0_f64,
        v284: 0.0_f64,
        v285: 0.0_f64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i128,
        v289: 0_i64,
        v29: 0_i128,
        v290: 0_i128,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0.0_f64,
        v295: 0.0_f64,
        v296: 0.0_f64,
        v297: 0.0_f64,
        v298: 0_i8,
        v299: 0_i8,
        v30: 0.0_f64,
        v300: 0_i8,
        v301: 0_i8,
        v302: 0_i8,
        v303: 0_i8,
        v304: 0_i8,
        v305: 0_i8,
        v306: 0_i8,
        v307: 0_i8,
        v308: 0_i8,
        v309: 0_i8,
        v31: 0.0_f64,
        v310: 0_i8,
        v311: 0_i8,
        v312: 0_i8,
        v313: 0_i8,
        v314: 0_u8,
        v315: 0_i8,
        v318: 0_u64,
        v32: 0_u64,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0.0_f64,
        v36: 0.0_f64,
        v37: 0_i64,
        v38: 0.0_f64,
        v39: 0_i64,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0.0_f64,
        v43: 0.0_f64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v50: 0.0_f64,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i32,
        v60: 0.0_f64,
        v61: 0.0_f64,
        v62: 0_u64,
        v63: 0.0_f64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_i8,
        v67: 0_i8,
        v68: 0_i8,
        v69: false,
        v70: 0_i8,
        v71: 0_i64,
        v72: 0.0_f64,
        v73: 0_i32,
        v74: 0_i8,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i32,
        v79: 0.0_f64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v92: false,
        v93: 0_i128,
        v94: 0_u32,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i64,
        v98: false,
        v99: 0_i8,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_fa32a0_part0(&mut l, _pc),
            1 => sub_fa32a0_part1(&mut l, _pc),
            2 => sub_fa32a0_part2(&mut l, _pc),
            3 => sub_fa32a0_part3(&mut l, _pc),
            4 => sub_fa32a0_part4(&mut l, _pc),
            5 => sub_fa32a0_part5(&mut l, _pc),
            6 => sub_fa32a0_part6(&mut l, _pc),
            7 => sub_fa32a0_part7(&mut l, _pc),
            8 => sub_fa32a0_part8(&mut l, _pc),
            9 => sub_fa32a0_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xf7a820 | source=crates/kr-sim/src/world/manager.rs:2751 | blocks=68 | chunks=2
#[allow(dead_code)]
struct LocalsF7A820 {
    a1: i64,
    a10: f64,
    a11: f64,
    a12: f64,
    a2: i64,
    a3: i64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: f64,
    a9: f64,
    n: u64,
    ptr: i64,
    s2: i64,
    v15: f64,
    v17: u64,
    v18: u64,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: f64,
    v23: f64,
    v24: f64,
    v25: f64,
    v26: i64,
    v27: f64,
    v28: f64,
    v29: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: bool,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v41: i64,
    v42: i64,
    v43: f64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i32,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: f64,
    v55: f64,
    v56: f64,
    v57: f64,
    v58: f64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v69: f64,
    v72: f64,
    v86: i128,
    v87: u64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
}

// split-helper 1/2 | addr=0xf7a820 | source=crates/kr-sim/src/world/manager.rs:2751 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f7a820_part0(l: &mut LocalsF7A820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if ((l.a1.wrapping_add(1078_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(15);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v15 = ((l.a12 as i64) as f64);
            return Some(if (l.a2 == 1_i64) { 4 } else { 56 });
        }
        4 => {
            l.v17 = ((l.a2.wrapping_add(1_i64)) as u64);
            l.v18 = ((l.a1.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v18 as i64) > (l.v17 as i64)) { 5 } else { 55 });
        }
        5 => {
            l.v19 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v20 = (l.a1.wrapping_add(8_i64));
            l.v21 = (l.v20.wrapping_add((792_i64.wrapping_mul((l.v17 as i64)))));
            l.v22 = ((l.v21.wrapping_add(44_i64)) as f64);
            return Some(if (((l.a4 as i64) >= (((l.v21.wrapping_add(41_i64)).wrapping_sub((l.v22 as i64))).wrapping_add(((-0.18_f64).to_bits() as i64)))) && (((l.v21.wrapping_add(41_i64)).wrapping_add(((l.v22 as i64).wrapping_add(((0.18_f64).to_bits() as i64))))) >= (l.a4 as i64))) { 6 } else { 12 });
        }
        6 => {
            l.v23 = ((l.v21.wrapping_add(46_i64)) as f64);
            return Some(if (((l.a5 as i64) >= (((l.v21.wrapping_add(42_i64)).wrapping_sub((l.v23 as i64))).wrapping_add(((-0.18_f64).to_bits() as i64)))) && (((l.v21.wrapping_add(42_i64)).wrapping_add(((l.v23 as i64).wrapping_add(((0.18_f64).to_bits() as i64))))) >= (l.a5 as i64))) { 7 } else { 11 });
        }
        7 => {
            l.v24 = ((l.v21.wrapping_add(45_i64)) as f64);
            return Some(if (((l.a6 as i64) >= (((l.v21.wrapping_add(43_i64)).wrapping_sub((l.v24 as i64))).wrapping_add(((-0.18_f64).to_bits() as i64)))) && (((l.v21.wrapping_add(43_i64)).wrapping_add(((l.v24 as i64).wrapping_add(((0.18_f64).to_bits() as i64))))) >= (l.a6 as i64))) { 8 } else { 10 });
        }
        8 => {
            return Some(20);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if ((l.v18 as i64) > (l.v19 as i64)) { 13 } else { 54 });
        }
        13 => {
            l.v25 = ((l.v20.wrapping_add(((792_i64.wrapping_mul((l.v19 as i64))).wrapping_add(352_i64)))) as f64);
            return Some(if (((l.a4 as i64) < (((l.v20.wrapping_add(((792_i64.wrapping_mul((l.v19 as i64))).wrapping_add(328_i64)))).wrapping_sub((l.v25 as i64))).wrapping_add(((-0.18_f64).to_bits() as i64)))) || ((((l.v20.wrapping_add(((792_i64.wrapping_mul((l.v19 as i64))).wrapping_add(328_i64)))).wrapping_add(((l.v25 as i64).wrapping_add(((0.18_f64).to_bits() as i64))))) < (l.a4 as i64)) || (({ let _ = ({ l.v26 = (l.v20.wrapping_add((792_i64.wrapping_mul((l.v19 as i64))))); (l.v26 as i64) }); ({ let _ = ({ l.v27 = ((l.v26.wrapping_add(46_i64)) as f64); (l.v27 as i64) }); ((l.a5 as i64) < (((l.v26.wrapping_add(42_i64)).wrapping_sub((l.v27 as i64))).wrapping_add(((-0.18_f64).to_bits() as i64)))) }) }) || ((((l.v26.wrapping_add(42_i64)).wrapping_add(((l.v27 as i64).wrapping_add(((0.18_f64).to_bits() as i64))))) < (l.a5 as i64)) || (({ let _ = ({ l.v28 = ((l.v26.wrapping_add(45_i64)) as f64); (l.v28 as i64) }); ((l.a6 as i64) < (((l.v26.wrapping_add(43_i64)).wrapping_sub((l.v28 as i64))).wrapping_add(((-0.18_f64).to_bits() as i64)))) }) || (((l.v26.wrapping_add(43_i64)).wrapping_add(((l.v28 as i64).wrapping_add(((0.18_f64).to_bits() as i64))))) < (l.a6 as i64))))))) { 14 } else { 19 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(if (l.a3 > 0_i64) { 16 } else { 17 });
        }
        16 => {
            let _ = free(&[(l.a3.wrapping_add(8_i64))]);
            return Some(17);
        }
        17 => {
            return None;
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((l.v18 as i64) <= (l.v19 as i64)) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_172658(&[(l.v19 as i64), (l.v18 as i64), 0_i64]);
            return Some(22);
        }
        22 => {
            l.v29 = l.a3;
            let _ = ((l.v86 as i64), (l.v21.wrapping_add(84_i64)));
            let _ = (((l.v86 as i64).wrapping_add(1_i64)), 0_i64);
            l.v87 = ((l.v20.wrapping_add(((792_i64.wrapping_mul((l.v19 as i64))).wrapping_add(672_i64)))) as u64);
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, (l.v86 as i64)]);
            l.v94 = (l.ptr.wrapping_add(0_i64));
            l.s2 = (l.ptr.wrapping_add(1_i64));
            l.v30 = ((l.n as i64) as u64);
            l.v31 = l.v29;
            l.v32 = 0_i64;
            l.v33 = ((if (l.v29 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v29 == -1_i64) { 23 } else { 24 });
        }
        23 => {
            l.v31 = 0_i64;
            return Some(24);
        }
        24 => {
            l.v92 = l.v31;
            l.v34 = 1_i64;
            return Some(if (!((l.v33 as i64) != 0_i64)) { 25 } else { 26 });
        }
        25 => {
            l.v34 = (l.v29.wrapping_add(1_i64));
            return Some(26);
        }
        26 => {
            l.v91 = l.v34;
            l.v69 = (((l.a10 as i64).wrapping_add(((0.09_f64).to_bits() as i64))) as f64);
            return Some(if (!((l.v33 as i64) != 0_i64)) { 27 } else { 28 });
        }
        27 => {
            l.v32 = (l.v29.wrapping_add(2_i64));
            return Some(28);
        }
        28 => {
            l.v93 = l.v32;
            l.v72 = (((l.a11 as i64).wrapping_add(((0.09_f64).to_bits() as i64))) as f64);
            l.v35 = (l.a1.wrapping_add(896_i64));
            l.v36 = (l.a1.wrapping_add(904_i64));
            return Some(if (l.v36 != 0_i64) { 29 } else { 46 });
        }
        29 => {
            l.v37 = (48_i64.wrapping_mul(l.v36));
            l.v38 = (l.a1.wrapping_add(896_i64));
            return Some(30);
        }
        30 => {
            return Some(if true { 31 } else { 40 });
        }
        31 => {
            return Some(if ((l.v38.wrapping_add(16_i64)) == (l.v30 as i64)) { 32 } else { 36 });
        }
        32 => {
            l.v50 = (bcmp(&[(l.v38.wrapping_add(8_i64)), l.s2, (l.v30 as i64)]) as i32);
            l.v51 = ((l.a12 as i64) as f64);
            l.v52 = ((l.a4 as i64) as f64);
            l.v53 = ((l.a5 as i64) as f64);
            l.v54 = ((l.a6 as i64) as f64);
            l.v55 = ((l.a8 as i64) as f64);
            l.v56 = ((l.a9 as i64) as f64);
            l.v57 = ((l.v69 as i64) as f64);
            l.v58 = ((l.v72 as i64) as f64);
            return Some(if ((l.v50 as i64) == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(40);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v38 = (l.v38 as i64).wrapping_add(48_i64);
            l.v37 = (l.v37 as i64).wrapping_sub(48_i64);
            return Some(if (l.v37 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(47);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(30);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xf7a820 | source=crates/kr-sim/src/world/manager.rs:2751 | blocks=40..68
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f7a820_part1(l: &mut LocalsF7A820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cb610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v59 = (l.v38.wrapping_add(40_i64));
            return Some(if (l.v59 == (l.v38.wrapping_add(24_i64))) { 41 } else { 42 });
        }
        41 => {
            let _ = sub_1cb610(&[(l.v38.wrapping_add(24_i64)), (l.v72 as i64), (l.v69 as i64), (l.a9 as i64), (l.a8 as i64), (l.a6 as i64), (l.a5 as i64), (l.a4 as i64), (l.a12 as i64)]);
            l.v51 = ((l.a12 as i64) as f64);
            l.v52 = ((l.a4 as i64) as f64);
            l.v53 = ((l.a5 as i64) as f64);
            l.v54 = ((l.a6 as i64) as f64);
            l.v55 = ((l.a8 as i64) as f64);
            l.v56 = ((l.a9 as i64) as f64);
            l.v57 = ((l.v69 as i64) as f64);
            l.v58 = ((l.v72 as i64) as f64);
            return Some(42);
        }
        42 => {
            l.v60 = (l.v38.wrapping_add(32_i64));
            l.v61 = (104_i64.wrapping_mul(l.v59));
            let _ = ((l.v60.wrapping_add(l.v61)), l.v92);
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(8_i64)))), l.v91);
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(16_i64)))), l.v93);
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(24_i64)))), (l.v52 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(32_i64)))), (l.v53 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(40_i64)))), (l.v54 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(48_i64)))), (l.a7 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(56_i64)))), (l.v55 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(64_i64)))), (l.v56 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(72_i64)))), (l.v57 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(80_i64)))), (l.v58 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(88_i64)))), (l.v51 as i64));
            let _ = ((l.v60.wrapping_add((l.v61.wrapping_add(96_i64)))), 0_i64);
            let _ = ((l.v38.wrapping_add(40_i64)), (l.v59.wrapping_add(1_i64)));
            return Some(if (l.v94 != 0_i64) { 43 } else { 45 });
        }
        43 => {
            l.v49 = l.s2;
            return Some(66);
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
            l.v62 = malloc(&[104_i64]);
            return Some(if (l.v62 == 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_16c986(&[8_i64, 104_i64]);
            return Some(49);
        }
        49 => {
            let _ = (l.v62, l.v92);
            let _ = ((l.v62.wrapping_add(1_i64)), l.v91);
            let _ = ((l.v62.wrapping_add(2_i64)), l.v93);
            let _ = ((l.v62.wrapping_add(3_i64)), (l.a4 as i64));
            let _ = ((l.v62.wrapping_add(4_i64)), (l.a5 as i64));
            let _ = ((l.v62.wrapping_add(5_i64)), (l.a6 as i64));
            let _ = ((l.v62.wrapping_add(6_i64)), (l.a7 as i64));
            let _ = ((l.v62.wrapping_add(7_i64)), (l.a8 as i64));
            let _ = ((l.v62.wrapping_add(8_i64)), (l.a9 as i64));
            let _ = ((l.v62.wrapping_add(9_i64)), (l.v69 as i64));
            let _ = ((l.v62.wrapping_add(10_i64)), (l.v72 as i64));
            let _ = ((l.v62.wrapping_add(11_i64)), (l.a12 as i64));
            let _ = ((l.v62.wrapping_add(96_i64)), 0_i64);
            l.v63 = l.a1;
            return Some(if (l.v36 == (l.a1.wrapping_add(888_i64))) { 50 } else { 51 });
        }
        50 => {
            l.v65 = l.v62;
            let _ = sub_1c9960(&[(l.a1.wrapping_add(888_i64))]);
            l.v62 = l.v65;
            l.v63 = l.a1;
            l.v35 = (l.a1.wrapping_add(896_i64));
            return Some(51);
        }
        51 => {
            l.v64 = (48_i64.wrapping_mul(l.v36));
            let _ = ((l.v35.wrapping_add(l.v64)), l.v94);
            let _ = ((l.v35.wrapping_add((l.v64.wrapping_add(8_i64)))), l.s2);
            let _ = ((l.v35.wrapping_add((l.v64.wrapping_add(16_i64)))), (l.v30 as i64));
            let _ = ((l.v35.wrapping_add((l.v64.wrapping_add(24_i64)))), 1_i64);
            let _ = ((l.v35.wrapping_add((l.v64.wrapping_add(32_i64)))), l.v62);
            let _ = ((l.v35.wrapping_add((l.v64.wrapping_add(40_i64)))), 1_i64);
            let _ = ((l.v63.wrapping_add(904_i64)), (l.v36.wrapping_add(1_i64)));
            return Some(52);
        }
        52 => {
            return None;
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v17 = ((l.v19 as i64) as u64);
            return Some(55);
        }
        55 => {
            let _ = sub_172658(&[(l.v17 as i64), (l.v18 as i64), 0_i64]);
            return Some(56);
        }
        56 => {
            return Some(if ((l.a1.wrapping_add(1076_i64)) != 0_i64) { 57 } else { 64 });
        }
        57 => {
            l.v39 = l.a3;
            return Some(if ((l.a12 as i64) == ((0.0_f64).to_bits() as i64)) { 58 } else { 59 });
        }
        58 => {
            l.v15 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(59);
        }
        59 => {
            let _ = ((l.v86 as i64), 0_i64);
            let _ = (((l.v86 as i64).wrapping_add(1_i64)), 1_i64);
            l.v87 = (0_i64 as u64);
            let _ = sub_a07480(&[(l.v86 as i64), (l.v15 as i64)]);
            l.n = ((l.v87 as i64) as u64);
            let _ = (l.ptr, (l.v86 as i64));
            let _ = ((l.v86 as i64), l.ptr);
            let _ = (((l.v86 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v95, 0_i64, (l.v86 as i64)]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(61);
        }
        61 => {
            l.v41 = (l.v95.wrapping_add(0_i64));
            l.v42 = (l.v95.wrapping_add(1_i64));
            l.v43 = (((l.a8 as i64).wrapping_add(((1.570796326794897_f64).to_bits() as i64))) as f64);
            l.v44 = (l.v95.wrapping_add(2_i64));
            l.v45 = l.a1;
            l.v46 = (l.a1.wrapping_add(808_i64));
            l.a3 = l.v39;
            return Some(if (l.v46 == (l.a1.wrapping_add(792_i64))) { 62 } else { 63 });
        }
        62 => {
            let _ = sub_1c9730(&[(l.a1.wrapping_add(792_i64))]);
            l.v43 = (((l.a8 as i64).wrapping_add(((1.570796326794897_f64).to_bits() as i64))) as f64);
            l.a3 = l.v39;
            l.v45 = l.a1;
            return Some(63);
        }
        63 => {
            l.v47 = (l.v45.wrapping_add(800_i64));
            l.v48 = (1320_i64.wrapping_mul(l.v46));
            let _ = ((l.v47.wrapping_add(l.v48)), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(64_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(80_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(96_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(112_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(128_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(144_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(160_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(176_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(192_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(208_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(224_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(240_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(256_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(272_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(288_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(304_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(320_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(336_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(352_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(368_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(400_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(416_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(432_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(448_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(464_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(480_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(496_i64)))), 1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(504_i64)))), 4607182418800017408_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(512_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(528_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(544_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(560_i64)))), l.v41);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(568_i64)))), l.v42);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(576_i64)))), l.v44);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(584_i64)))), -1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(608_i64)))), -1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(632_i64)))), -1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(776_i64)))), -1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(848_i64)))), -1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(872_i64)))), -1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(896_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(904_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(912_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(920_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(928_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(936_i64)))), -1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(968_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(984_i64)))), 4607182418800017408_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1120_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1104_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1088_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1072_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1056_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1040_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1024_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1008_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(992_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1136_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1144_i64)))), 4294967295_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1152_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1154_i64)))), 281479271743488_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1162_i64)))), 1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1163_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1167_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1169_i64)))), 1_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1176_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1170_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1184_i64)))), 2_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1192_i64)))), 4_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1200_i64)))), (l.a4 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1208_i64)))), (l.a5 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1216_i64)))), (l.a6 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1224_i64)))), (l.a11 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1232_i64)))), (l.a10 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1240_i64)))), (l.a7 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1248_i64)))), (l.v43 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1256_i64)))), (l.a9 as i64));
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1288_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1296_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1304_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((l.v48.wrapping_add(1312_i64)))), 3841_i64);
            let _ = ((l.v45.wrapping_add(808_i64)), (l.v46.wrapping_add(1_i64)));
            return Some(64);
        }
        64 => {
            return Some(if (l.a3 > 0_i64) { 65 } else { 67 });
        }
        65 => {
            l.v49 = (l.a3.wrapping_add(8_i64));
            return Some(66);
        }
        66 => {
            let _ = free(&[l.v49]);
            return Some(67);
        }
        67 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf7a820 | size=2864B | source=crates/kr-sim/src/world/manager.rs:2751
// attributed_module=kr_sim::world::manager | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/manager.rs:2751 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f7a820(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64, mut a11: f64, mut a12: f64) {
    let mut l = LocalsF7A820 {
        a1,
        a10,
        a11,
        a12,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        n: 0_u64,
        ptr: 0_i64,
        s2: 0_i64,
        v15: 0.0_f64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0.0_f64,
        v23: 0.0_f64,
        v24: 0.0_f64,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0.0_f64,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: false,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0.0_f64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i32,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0.0_f64,
        v57: 0.0_f64,
        v58: 0.0_f64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v69: 0.0_f64,
        v72: 0.0_f64,
        v86: 0_i128,
        v87: 0_u64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f7a820_part0(&mut l, _pc),
            1 => sub_f7a820_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x109c5a0 | source=crates/kr-sim/src/world/manager.rs:2857 | blocks=95 | chunks=3
#[allow(dead_code)]
struct Locals109C5A0 {
    a1: i64,
    a2: i8,
    si128: i128,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: u32,
    v15: i64,
    v16: f64,
    v17: i64,
    v18: u64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v24: i64,
    v27: i64,
    v28: u64,
    v29: u64,
    v3: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i32,
    v39: i8,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v45: i64,
    v46: u64,
    v47: i64,
    v49: i8,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x109c5a0 | source=crates/kr-sim/src/world/manager.rs:2857 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109c5a0_part0(l: &mut Locals109C5A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v45 = (l.a1.wrapping_add(896_i64));
            l.v2 = (l.a1.wrapping_add(904_i64));
            let _ = ((l.a1.wrapping_add(904_i64)), 0_i64);
            l.v50 = l.v2;
            return Some(if (l.v2 != 0_i64) { 1 } else { 14 });
        }
        1 => {
            l.v3 = 0_i64;
            return Some(2);
        }
        2 => {
            l.v4 = (l.v45.wrapping_add((48_i64.wrapping_mul(l.v3))));
            return Some(if (l.v4 != 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v4.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(4);
        }
        4 => {
            l.v5 = (l.v4.wrapping_add(32_i64));
            l.v6 = (l.v4.wrapping_add(40_i64));
            return Some(if (l.v6 != 0_i64) { 5 } else { 10 });
        }
        5 => {
            l.v7 = (l.v5.wrapping_add(1_i64));
            return Some(6);
        }
        6 => {
            return Some(if ((l.v7.wrapping_sub(1_i64)) != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[0_i64]);
            return Some(8);
        }
        8 => {
            l.v7 = (l.v7 as i64).wrapping_add(13_i64);
            l.v6 = (l.v6 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v6 != 0_i64) { 6 } else { 9 });
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if ((l.v4.wrapping_add(24_i64)) != 0_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = free(&[0_i64]);
            return Some(12);
        }
        12 => {
            l.v3 = (l.v3 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v3 != l.v50) { 2 } else { 13 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            let _ = ((l.a1.wrapping_add(424_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(448_i64)), 0_i64);
            l.v53 = (l.a1.wrapping_add(16_i64));
            return Some(if (l.v53 != 0_i64) { 15 } else { 91 });
        }
        15 => {
            l.v8 = l.a1;
            l.v49 = (((l.a1.wrapping_add(1076_i64)) | (l.a2 as i64)) as i8);
            l.v9 = (0_i64 as u64);
            l.v10 = 0_i64;
            return Some(16);
        }
        16 => {
            return Some(if true { 17 } else { 90 });
        }
        17 => {
            l.v11 = ((l.v8.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v9 as i64) >= (l.v11 as i64)) { 18 } else { 19 });
        }
        18 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(19);
        }
        19 => {
            l.v12 = (792_i64.wrapping_mul((l.v9 as i64)));
            l.v13 = ((l.v8.wrapping_add(1_i64)).wrapping_add((792_i64.wrapping_mul((l.v9 as i64)))));
            l.v14 = ((l.v13.wrapping_add(760_i64)) as u32);
            return Some(if ((l.v13.wrapping_add(759_i64)) != 0_i64) { 20 } else { 21 });
        }
        20 => {
            l.v15 = 0_i64;
            return Some(25);
        }
        21 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 22 } else { 23 });
        }
        22 => {
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            l.v15 = 0_i64;
            return Some(24);
        }
        23 => {
            l.v15 = (l.v13.wrapping_add(763_i64));
            l.v15 = (((((l.v15 as i64) >> 8) << 8) | (((l.v15 ^ 1_i64) as u8) as i64)));
            l.v14 = (0_i64 as u32);
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = ((l.v13.wrapping_add(718_i64)), l.v15);
            let _ = ((l.v13.wrapping_add(784_i64)), (l.v14 as i64));
            l.v16 = ((l.v13.wrapping_add(480_i64)) as f64);
            return Some(if ((l.v16 as i64) == ((0.0_f64).to_bits() as i64)) { 26 } else { 32 });
        }
        26 => {
            return Some(if ((l.v13.wrapping_add(472_i64)) == ((0.0_f64).to_bits() as i64)) { 27 } else { 31 });
        }
        27 => {
            l.v15 = (l.v14 as i64);
            return Some(if ((l.v13.wrapping_add(732_i64)) != 1_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(35);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(33);
        }
        32 => {
            let _ = ((l.v13.wrapping_add(472_i64)), (l.v16 as i64));
            return Some(33);
        }
        33 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 34 } else { 40 });
        }
        34 => {
            let _ = ((l.v13.wrapping_add(784_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(718_i64)), 0_i64);
            l.v15 = (((((l.v15 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(35);
        }
        35 => {
            return Some(if ((l.v49 as i64) != 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(52);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(44);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x109c5a0 | source=crates/kr-sim/src/world/manager.rs:2857 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109c5a0_part1(l: &mut Locals109C5A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f8f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v15 = 0_i64;
            return Some(if ((l.v49 as i64) != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(52);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | ((((l.v14 as i64) & (if ((l.v13.wrapping_add(616_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            return Some(if ((l.v12 != 1_i64) || ((l.v13.wrapping_add(732_i64)) != 1_i64)) { 45 } else { 47 });
        }
        45 => {
            return Some(52);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if (__readfsbyte(&[4294965424_i64]) == 1_i64) { 48 } else { 49 });
        }
        48 => {
            l.v17 = __readfsqword(&[4294965408_i64]);
            l.v18 = (__readfsqword(&[4294965416_i64]) as u64);
            return Some(50);
        }
        49 => {
            l.v17 = sub_a6f8f0(&[l.a1, 0_i64, 0_i64, 0_i64]);
            let _ = __writefsbyte(&[4294965424_i64, 1_i64]);
            return Some(50);
        }
        50 => {
            let _ = __writefsqword(&[4294965408_i64, (l.v18 as i64)]);
            let _ = __writefsqword(&[4294965416_i64, (l.v17 ^ ((l.v17.wrapping_shl((23_i64 as u32))) ^ ((l.v18 as i64) ^ (((l.v18 as i64).wrapping_shr((26_i64 as u32))) ^ ((l.v17 ^ (l.v17.wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
            return Some(if ((l.v13.wrapping_add(616_i64)) < ((((l.v18 as i64).wrapping_add(l.v17)).wrapping_shr((11_i64 as u32))).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((100.0_f64).to_bits() as i64)))))) { 51 } else { 58 });
        }
        51 => {
            l.v15 = (((((l.v15 as i64) >> 8) << 8) | (((l.v13.wrapping_add(784_i64)) as u8) as i64)));
            return Some(52);
        }
        52 => {
            return Some(if (l.v15 != 0_i64) { 53 } else { 56 });
        }
        53 => {
            l.v19 = (l.v13.wrapping_add(320_i64));
            return Some(if (l.v10 == (l.v8.wrapping_add(51_i64))) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_1abc10(&[(0_i64.wrapping_add(408_i64))]);
            return Some(55);
        }
        55 => {
            let _ = (((l.v8.wrapping_add(52_i64)).wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v19);
            let _ = ((l.v8.wrapping_add(53_i64)), l.v10);
            return Some(56);
        }
        56 => {
            return Some(59);
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = ((l.v13.wrapping_add(784_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(718_i64)), 1_i64);
            return Some(59);
        }
        59 => {
            let _ = ((l.v13.wrapping_add(664_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(754_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(512_i64)), (l.v13.wrapping_add(520_i64)));
            l.v20 = (l.v13.wrapping_add(296_i64));
            return Some(if (l.v20 != 0_i64) { 60 } else { 74 });
        }
        60 => {
            l.v51 = l.v10;
            l.v46 = ((l.v9 as i64) as u64);
            l.v21 = (l.v13.wrapping_add(272_i64));
            l.v22 = (l.v21.wrapping_add(1_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v21])])));
            l.v24 = l.v21;
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (0_i64 == 0_i64) { 63 } else { 65 });
        }
        63 => {
            l.si128 = (_mm_load_si128(&[l.v22]) as i128);
            l.v24 = (l.v24 as i64).wrapping_sub(32_i64);
            l.v22 = (l.v22 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(62);
        }
        64 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(62);
        }
        65 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v27 = (l.v24.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v27.wrapping_sub(4_i64)) != 0_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v27.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(67);
        }
        67 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v20 = (l.v20 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v20 != 0_i64) { 61 } else { 68 });
        }
        68 => {
            l.v28 = ((l.v13.wrapping_add(280_i64)) as u64);
            return Some(if ((l.v28 as i64) != 0_i64) { 69 } else { 72 });
        }
        69 => {
            let _ = memset(&[0_i64, 0_i64, (0_i64.wrapping_add(17_i64))]);
            l.v29 = (((((l.v28 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v28 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(if ((l.v28 as i64) < 8_i64) { 70 } else { 71 });
        }
        70 => {
            l.v29 = ((l.v28 as i64) as u64);
            return Some(71);
        }
        71 => {
            return Some(73);
        }
        72 => {
            l.v29 = (0_i64 as u64);
            return Some(73);
        }
        73 => {
            l.v8 = l.a1;
            l.v9 = ((l.v46 as i64) as u64);
            l.v10 = l.v51;
            let _ = ((l.v13.wrapping_add(296_i64)), 0_i64);
            let _ = ((l.v13.wrapping_add(288_i64)), (l.v29 as i64));
            return Some(74);
        }
        74 => {
            let _ = ((l.v13.wrapping_add(785_i64)), 0_i64);
            return Some(if ((l.v13.wrapping_add(224_i64)) != 0_i64) { 75 } else { 78 });
        }
        75 => {
            l.v30 = ((l.v13.wrapping_add(228_i64)) as u64);
            return Some(if ((l.v8.wrapping_add(101_i64)) > (l.v30 as i64)) { 76 } else { 77 });
        }
        76 => {
            let _ = (((l.v8.wrapping_add(100_i64)).wrapping_add(((1320_i64.wrapping_mul((l.v30 as i64))).wrapping_add(1312_i64)))), (l.v13.wrapping_add(718_i64)));
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(if (0_i64 == l.v53) { 79 } else { 89 });
        }
        79 => {
            l.v31 = (l.v8.wrapping_add(2_i64));
            return Some(if (l.v31 != 0_i64) { 80 } else { 87 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x109c5a0 | source=crates/kr-sim/src/world/manager.rs:2857 | blocks=80..95
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_109c5a0_part2(l: &mut Locals109C5A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc6c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v32 = (l.a1.wrapping_add(8_i64));
            l.v33 = (792_i64.wrapping_mul(l.v31));
            l.v34 = 0_i64;
            l.v35 = (l.a1.wrapping_add(2552_i64));
            return Some(81);
        }
        81 => {
            return Some(if ((l.v32.wrapping_add((l.v34.wrapping_add(224_i64)))) == 1_i64) { 82 } else { 85 });
        }
        82 => {
            l.v38 = ((l.v32.wrapping_add((l.v34.wrapping_add(228_i64)))) as i32);
            l.v39 = ((l.v32.wrapping_add((l.v34.wrapping_add(718_i64)))) as i8);
            l.v40 = (l.a1.wrapping_add(2568_i64));
            return Some(if (l.v40 == (l.a1.wrapping_add(2552_i64))) { 83 } else { 84 });
        }
        83 => {
            l.v47 = l.v35;
            l.v52 = l.v33;
            let _ = sub_1c9fc0(&[0_i64]);
            l.v35 = l.v47;
            l.v33 = l.v52;
            return Some(84);
        }
        84 => {
            l.v36 = (l.a1.wrapping_add(2560_i64));
            l.v37 = (32_i64.wrapping_mul(l.v40));
            let _ = ((l.v36.wrapping_add(l.v37)), 0_i64);
            let _ = ((l.v36.wrapping_add((l.v37.wrapping_add(1_i64)))), (l.v39 as i64));
            let _ = ((l.v36.wrapping_add((l.v37.wrapping_add(4_i64)))), (l.v38 as i64));
            let _ = ((l.a1.wrapping_add(2568_i64)), (l.v40.wrapping_add(1_i64)));
            return Some(85);
        }
        85 => {
            l.v34 = (l.v34 as i64).wrapping_add(792_i64);
            return Some(if (l.v33 != l.v34) { 81 } else { 86 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(90);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(16);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v41 = l.a1;
            l.v42 = (l.a1.wrapping_add(2568_i64));
            return Some(if (l.v42 == (l.a1.wrapping_add(2552_i64))) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_1c9fc0(&[(0_i64.wrapping_add(2552_i64))]);
            l.v41 = l.a1;
            return Some(93);
        }
        93 => {
            let _ = (((l.v41.wrapping_add(2560_i64)).wrapping_add((32_i64.wrapping_mul(l.v42)))), 2_i64);
            let _ = ((l.v41.wrapping_add(2568_i64)), (l.v42.wrapping_add(1_i64)));
            l._ret = sub_fc6c10(&[]);
            return None;
        }
        94 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x109c5a0 | size=1492B | source=crates/kr-sim/src/world/manager.rs:2857
// attributed_module=kr_sim::world::manager | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/manager.rs:2857 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109c5a0(mut a1: i64, mut a2: i8) -> i64 {
    let mut l = Locals109C5A0 {
        a1,
        a2,
        si128: 0_i128,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u32,
        v15: 0_i64,
        v16: 0.0_f64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v24: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u64,
        v3: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_i8,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v49: 0_i8,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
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
            0 => sub_109c5a0_part0(&mut l, _pc),
            1 => sub_109c5a0_part1(&mut l, _pc),
            2 => sub_109c5a0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x109bf40 | size=501B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109bf40(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i128, mut a8: i128, mut a9: f64) -> u64 {
    let mut i: i64 = 0_i64;
    let mut result: u64 = 0_u64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: i32 = 0_i32;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: i32 = 0_i32;
    let mut v27: f64 = 0.0_f64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: u32 = 0_u32;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: f64 = 0.0_f64;
    let mut v47: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ca4b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v46 = ((a9 as i64) as f64);
                let _ = (((v45 as i64).wrapping_add(0_i64)), a1);
                let _ = ((a2.wrapping_add(2_i64)), 0_i64);
                v47 = (_mm_div_pd(&[_mm_unpacklo_pd(&[(a7 as i64), (a8 as i64)]), 0_i64]) as i128);
                v16 = (sub_1fa22b0(&[a1, a2, a3, a4, a5, a6, ((v47 as i64).wrapping_add(0_i64))]) as f64);
                v17 = ((v16 as i64) as i32);
                _pc = if ((v16 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 1 } else { 2 };
            }
            1 => {
                v17 = (-1_i64 as i32);
                _pc = 2;
            }
            2 => {
                v24 = (sub_1fa22b0(&[v12, v13, v10, v11, v14, v15, (_mm_unpackhi_pd(&[(v47 as i64), (v47 as i64)]).wrapping_add(0_i64))]) as f64);
                v25 = ((v24 as i64) as i32);
                _pc = if ((v24 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 3 } else { 4 };
            }
            3 => {
                v25 = (-1_i64 as i32);
                _pc = 4;
            }
            4 => {
                v27 = (sub_1fa22b0(&[v20, v21, v18, v19, v22, v23, ({ let _d = ((150.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (v46 as i64).wrapping_div(_d) } })]) as f64);
                result = ((v27 as i64) as u64);
                _pc = if ((v27 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 5 } else { 6 };
            }
            5 => {
                result = (9223372036854775807_i64 as u64);
                _pc = 6;
            }
            6 => {
                _pc = if ((((v45 as i64).wrapping_add(0_i64)).wrapping_add(960_i64)) != 0_i64) { 7 } else { 34 };
            }
            7 => {
                result = (((((v17 as i64) & 2097151_i64).wrapping_shl((42_i64 as u32))) | ((((v25 as i64) & 2097151_i64).wrapping_shl((21_i64 as u32))) | ((result as i64) & 2097151_i64))) as u64);
                v29 = (5871781006564002453_i64.wrapping_mul((result as i64)));
                v30 = (((v45 as i64).wrapping_add(0_i64)).wrapping_add(936_i64));
                v31 = (((v45 as i64).wrapping_add(0_i64)).wrapping_add(944_i64));
                v32 = (_mm_cvtsi32_si128(&[(((5871781006564002453_i64.wrapping_mul((result as i64))).wrapping_shr((32_i64 as u32))).wrapping_shr((25_i64 as u32)))]) as i128);
                v33 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v32 as i64), (v32 as i64)]), 0_i64]), 68_i64]) as i128);
                i = 0_i64;
                _pc = 8;
            }
            8 => {
                _pc = if true { 9 } else { 18 };
            }
            9 => {
                v35 = (v31 & v29);
                v36 = (_mm_loadu_si128(&[(v30.wrapping_add(v35))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v36 as i64), (v33 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 11 } else { 13 };
            }
            10 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 8;
            }
            11 => {
                _pc = 18;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v36 as i64), -1_i64])]) != 0_i64) { 15 } else { 17 };
            }
            15 => {
                return ((result as i64) as u64);
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v29 = (i.wrapping_add((v35.wrapping_add(16_i64))));
                _pc = 8;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = if true { 20 } else { 27 };
            }
            20 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, (32_i64.wrapping_mul((v31 & (v35.wrapping_add(0_i64))))));
                v38 = (v30.wrapping_sub(0_i64));
                _pc = if ((result as i64) == (v30.wrapping_sub((0_i64.wrapping_sub(32_i64))))) { 21 } else { 23 };
            }
            21 => {
                _pc = 27;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                v39 = ((0_i64.wrapping_sub(1_i64)) as u32);
                v39 = ((((((v39 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as u32);
                let _ = (0_i64, (v39 as i64));
                _pc = if ((v39 as i64) == 0_i64) { 24 } else { 26 };
            }
            24 => {
                _pc = 14;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 19;
            }
            27 => {
                v40 = (v38.wrapping_sub(8_i64));
                _pc = if (v40 != 0_i64) { 28 } else { 33 };
            }
            28 => {
                v41 = (v38.wrapping_sub(16_i64));
                v42 = (8_i64.wrapping_mul(v40));
                v43 = 0_i64;
                _pc = 29;
            }
            29 => {
                v44 = (_mm_loadl_epi64(&[(v41.wrapping_add((8_i64.wrapping_mul(v43))))]) as i128);
                _pc = if (v43 == a2) { 30 } else { 31 };
            }
            30 => {
                v45 = ((v44 as i64) as i128);
                let _ = sub_1ca4b0(&[a2, v31, v30, v35, 0_i64, v38]);
                let _ = (((v44 as i64).wrapping_add(0_i64)), (_mm_load_si128(&[(v45 as i64)]).wrapping_add(0_i64)));
                _pc = 31;
            }
            31 => {
                result = ((a2.wrapping_add(1_i64)) as u64);
                let _ = (((result as i64).wrapping_add((8_i64.wrapping_mul(0_i64)))), ((v44 as i64).wrapping_add(0_i64)));
                let _ = ((a2.wrapping_add(2_i64)), v43);
                v42 = (v42 as i64).wrapping_sub(8_i64);
                _pc = if (v42 != 0_i64) { 29 } else { 32 };
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                return ((result as i64) as u64);
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_u64
}

// evidence=ida-playable | addr=0x109c140 | size=462B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109c140(mut a1: i64, mut a2: i64, mut a3: u32, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i32 = 0_i32;
    let mut v24: f64 = 0.0_f64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let COERCE__INT64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    result = a1;
    if ((a2.wrapping_add(40_i64)) <= (a3 as i64)) {
        let _ = (a1, 0_i64);
    } else {
        v9 = (a2.wrapping_add(32_i64));
        v10 = (120_i64.wrapping_mul((a3 as i64)));
        if ((((a4 as i64).wrapping_add((a7 as i64))) >= (v9.wrapping_add((v10.wrapping_add(72_i64))))) && (((({ v11 = (v10.wrapping_add(v9)); (v11 as i64) }).wrapping_add(12_i64)) >= ((a4 as i64).wrapping_sub((a7 as i64)))) && ((((a6 as i64).wrapping_add((a7 as i64))) >= (v11.wrapping_add(11_i64))) && (((v11.wrapping_add(14_i64)) >= ((a6 as i64).wrapping_sub((a7 as i64)))) && ((((a8 as i64).wrapping_add(((a8 as i64).wrapping_add((a5 as i64))))) >= (v11.wrapping_add(10_i64))) && ((v11.wrapping_add(13_i64)) >= ((a5 as i64).wrapping_sub((a8 as i64))))))))) {
            let _ = (v21, (a4 as i64));
            let _ = ((v21.wrapping_add(1_i64)), (a5 as i64));
            let _ = ((v21.wrapping_add(2_i64)), (a6 as i64));
            let _ = ((v22.wrapping_add(0_i64)), (a4 as i64));
            let _ = ((v22.wrapping_add(1_i64)), ((a8 as i64).wrapping_add((a5 as i64))));
            let _ = ((v22.wrapping_add(2_i64)), (a6 as i64));
            let _ = ({ let _ = (v23 as i64); ({ let _ = v21; ({ let _ = v22; (a7 as i64) }) }) });
            if ((v23 as i64) == 1_i64) {
                v13 = (((v24 as i64).wrapping_mul((v27 as i64))) as f64);
                v14 = (((v25 as i64).wrapping_mul((v27 as i64))) as f64);
                v15 = (((v27 as i64).wrapping_mul((v26 as i64))) as f64);
                v16 = (sqrt(&[(((v15 as i64).wrapping_mul((v15 as i64))).wrapping_add((((v14 as i64).wrapping_mul((v14 as i64))).wrapping_add(((v13 as i64).wrapping_mul((v13 as i64)))))))]) as f64);
                v17 = (({ let _d = (v16 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
                result = a1;
                if ((((if (COERCE__INT64(&[({ let _d = (v16 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } })]) >= 0_i64) { 1_i64 } else { 0_i64 }) & (if (((COERCE__INT64(&[fabs(&[({ let _d = (v16 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } })])]).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) < 1023_i64) { 1_i64 } else { 0_i64 })) | (if ((COERCE__INT64(&[({ let _d = (v16 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } })]).wrapping_sub(1_i64)) < 4503599627370495_i64) { 1_i64 } else { 0_i64 })) != 0_i64) {
                    v18 = (((v13 as i64).wrapping_mul((v17 as i64))) as f64);
                    v19 = (((v14 as i64).wrapping_mul((v17 as i64))) as f64);
                    v20 = (((v15 as i64).wrapping_mul((v17 as i64))) as f64);
                } else {
                    v18 = (((0.0_f64).to_bits() as i64) as f64);
                    v19 = (((0.0_f64).to_bits() as i64) as f64);
                    v20 = (((0.0_f64).to_bits() as i64) as f64);
                }
                let _ = ((a1.wrapping_add(8_i64)), (v18 as i64));
                let _ = ((a1.wrapping_add(16_i64)), (v19 as i64));
                let _ = ((a1.wrapping_add(24_i64)), (v20 as i64));
                let _ = ((a1.wrapping_add(32_i64)), (v16 as i64));
                let _ = (a1, 1_i64);
            } else {
                let _ = (a1, 0_i64);
                return a1;
            }
        } else {
            let _ = (a1, 0_i64);
        }
    }
    return result;
    0_i64
}

// evidence=ida-playable | addr=0x109c310 | size=5B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109c310(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_fc6c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_fc6c10(&[a1]);
    0_i64
}

// evidence=ida-playable | addr=0x109c320 | size=295B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_109c320(mut a1: i64, mut a2: u32, mut a3: f64, mut a4: f64, mut a5: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: i32 = 0_i32;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v6: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fc7560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                result = (a1.wrapping_add(2_i64));
                v6 = ((a2 as i64) as u64);
                _pc = if (result > (a2 as i64)) { 1 } else { 13 };
            }
            1 => {
                v8 = (a1.wrapping_add(1_i64));
                v9 = (792_i64.wrapping_mul((v6 as i64)));
                let _ = ((v8.wrapping_add((v9.wrapping_add(328_i64)))), (a3 as i64));
                let _ = ((v8.wrapping_add((v9.wrapping_add(336_i64)))), (a4 as i64));
                let _ = ((v8.wrapping_add((v9.wrapping_add(344_i64)))), (a5 as i64));
                _pc = if ((v8.wrapping_add(((792_i64.wrapping_mul((v6 as i64))).wrapping_add(224_i64)))) != 1_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 8;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v10 = ((v9.wrapping_add((v8.wrapping_add(228_i64)))) as i32);
                v11 = (a1.wrapping_add(321_i64));
                _pc = if (v11 == (a1.wrapping_add(319_i64))) { 5 } else { 6 };
            }
            5 => {
                v16 = ((a5 as i64) as f64);
                v15 = ((a4 as i64) as f64);
                v14 = ((a3 as i64) as f64);
                let _ = sub_1c9fc0(&[(a1.wrapping_add(319_i64))]);
                a3 = ((v14 as i64) as f64);
                a4 = ((v15 as i64) as f64);
                a5 = ((v16 as i64) as f64);
                result = (a1.wrapping_add(2_i64));
                _pc = 6;
            }
            6 => {
                v12 = (a1.wrapping_add(320_i64));
                v13 = (32_i64.wrapping_mul(v11));
                let _ = ((v12.wrapping_add(v13)), 1_i64);
                let _ = ((v12.wrapping_add((v13.wrapping_add(4_i64)))), (v10 as i64));
                let _ = ((v12.wrapping_add((v13.wrapping_add(8_i64)))), (a3 as i64));
                let _ = ((v12.wrapping_add((v13.wrapping_add(16_i64)))), (a4 as i64));
                let _ = ((v12.wrapping_add((v13.wrapping_add(24_i64)))), (a5 as i64));
                let _ = ((a1.wrapping_add(321_i64)), (v11.wrapping_add(1_i64)));
                _pc = if (result > (v6 as i64)) { 7 } else { 12 };
            }
            7 => {
                v8 = (a1.wrapping_add(1_i64));
                _pc = 8;
            }
            8 => {
                result = sub_fc7560(&[src, (v9.wrapping_add(v8))]);
                _pc = if ((a1.wrapping_add(377_i64)) > (v6 as i64)) { 9 } else { 11 };
            }
            9 => {
                return memcpy(&[((a1.wrapping_add(376_i64)).wrapping_add((368_i64.wrapping_mul((v6 as i64))))), src, 368_i64]);
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                return result;
            }
            14 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

#[inline(always)]
fn mm_unpackhi_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[1], b[1]]
}

#[inline(always)]
fn mm_cmpunord_sd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let m = if a[0].is_nan() || b[0].is_nan() {
        u64::MAX
    } else {
        0
    };
    [f64::from_bits(m), a[1]]
}

#[inline(always)]
fn mm_shuffle_pd(a: [f64; 2], b: [f64; 2], imm: i32) -> [f64; 2] {
    [
        if (imm & 1) != 0 { a[1] } else { a[0] },
        if (imm & 2) != 0 { b[1] } else { b[0] },
    ]
}

#[inline(always)]
fn mm_cmpunord_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let m0 = if a[0].is_nan() || b[0].is_nan() {
        u64::MAX
    } else {
        0
    };
    let m1 = if a[1].is_nan() || b[1].is_nan() {
        u64::MAX
    } else {
        0
    };
    [f64::from_bits(m0), f64::from_bits(m1)]
}

#[inline(always)]
fn mm_and_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [
        f64::from_bits(a[0].to_bits() & b[0].to_bits()),
        f64::from_bits(a[1].to_bits() & b[1].to_bits()),
    ]
}

#[inline(always)]
fn mm_andn_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [
        f64::from_bits(!a[0].to_bits() & b[0].to_bits()),
        f64::from_bits(!a[1].to_bits() & b[1].to_bits()),
    ]
}

#[inline(always)]
fn mm_or_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [
        f64::from_bits(a[0].to_bits() | b[0].to_bits()),
        f64::from_bits(a[1].to_bits() | b[1].to_bits()),
    ]
}

#[inline(always)]
fn mm_min_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [
        if a[0] < b[0] { a[0] } else { b[0] },
        if a[1] < b[1] { a[1] } else { b[1] },
    ]
}

#[inline(always)]
fn mm_max_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [
        if a[0] > b[0] { a[0] } else { b[0] },
        if a[1] > b[1] { a[1] } else { b[1] },
    ]
}

#[inline(always)]
fn fmin_f64(a: f64, b: f64) -> f64 {
    a.min(b)
}

#[inline(always)]
fn fmax_f64(a: f64, b: f64) -> f64 {
    a.max(b)
}

// evidence=ida-playable | addr=0x109c450 | size=328B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_109c450(mut a1: i64, mut a2: i64, mut a3: u32) -> i64 {
    use self::fmax_f64 as fmax;
    use self::fmin_f64 as fmin;
    use self::mm_and_pd as _mm_and_pd;
    use self::mm_andn_pd as _mm_andn_pd;
    use self::mm_cmpunord_pd as _mm_cmpunord_pd;
    use self::mm_cmpunord_sd as _mm_cmpunord_sd;
    use self::mm_max_pd as _mm_max_pd;
    use self::mm_min_pd as _mm_min_pd;
    use self::mm_or_pd as _mm_or_pd;
    use self::mm_shuffle_pd as _mm_shuffle_pd;
    use self::mm_unpackhi_pd as _mm_unpackhi_pd;

    unsafe {
        let out = a1 as *mut u8;
        let src = a2 as *const u8;
        let result: i64 = a1;
        let mut v4: i32 = 2;
        if (src.add(40) as *const u64).read_unaligned() > a3 as u64 {
            let v5: *const u8 = (src.add(32) as *const *const u8).read_unaligned();
            let v6: usize = 120 * (a3 as usize);
            let v7: [f64; 2] = [(v5.add(v6 + 64) as *const f64).read_unaligned(), 0.0];
            (out.add(8) as *mut i32).write_unaligned(0);
            let v8: [f64; 2] = (v5.add(v6) as *const [f64; 2]).read_unaligned();
            (out.add(16) as *mut [f64; 2]).write_unaligned(v8);
            let v9: [f64; 2] = (v5.add(v6 + 16) as *const [f64; 2]).read_unaligned();
            (out.add(32) as *mut [f64; 2]).write_unaligned(v9);
            let v10: [f64; 2] = (v5.add(v6 + 32) as *const [f64; 2]).read_unaligned();
            let v11: [f64; 2] = _mm_unpackhi_pd(v10, v10);
            let v12: u64 = _mm_cmpunord_sd(v11, v11)[0].to_bits();
            let v13: f64 =
                f64::from_bits((!v12 & fmin(v9[0], v11[0]).to_bits()) | (v12 & v9[0].to_bits()));
            let v14: u64 = _mm_cmpunord_sd(v7, v7)[0].to_bits();
            let v15: u64 = (!v14 & fmin(v13, v7[0]).to_bits()) | (v14 & v13.to_bits());
            let v16: f64 = fmax(fmax(v9[0], v11[0]), v7[0]);
            (out.add(48) as *mut [f64; 2]).write_unaligned(v10);
            let v17: [f64; 2] = (v5.add(v6 + 48) as *const [f64; 2]).read_unaligned();
            (out.add(64) as *mut [f64; 2]).write_unaligned(v17);
            (out.add(80) as *mut f64).write_unaligned(v7[0]);
            let v18: [f64; 2] = _mm_shuffle_pd(v9, v10, 1);
            let v19: [f64; 2] = _mm_cmpunord_pd(v18, v18);
            let v20: [f64; 2] = _mm_and_pd(v8, v19);
            let v21: [f64; 2] = _mm_or_pd(_mm_andn_pd(v19, _mm_min_pd(v8, v18)), v20);
            let v22: [f64; 2] = _mm_min_pd(v21, v17);
            let v23: [f64; 2] = _mm_or_pd(_mm_andn_pd(v19, _mm_max_pd(v8, v18)), v20);
            let v24: [f64; 2] = _mm_max_pd(v23, v17);
            let v25: [f64; 2] = _mm_cmpunord_pd(v17, v17);
            (out.add(88) as *mut [f64; 2])
                .write_unaligned(_mm_or_pd(_mm_andn_pd(v25, v22), _mm_and_pd(v21, v25)));
            (out.add(104) as *mut u64).write_unaligned(v15);
            (out.add(112) as *mut [f64; 2])
                .write_unaligned(_mm_or_pd(_mm_andn_pd(v25, v24), _mm_and_pd(v23, v25)));
            (out.add(128) as *mut f64).write_unaligned(v16);
            *out.add(136) = 0;
            v4 = 0;
        }
        (out as *mut i32).write_unaligned(v4);
        result
    }
}

#[cfg(test)]
mod lifted_manager_tests {
    use super::sub_109c450;

    #[test]
    fn test_109c450_computes_triangle_aabb_and_handles_oob() {
        let mut out = [0u8; 144];
        let mut container = [0u8; 64];
        let mut tris = [0u8; 120 * 2];
        // Triangle 1 vertices: (1, -5, 3), (-2, 4, 10), (7, 0, -1)
        let verts: [f64; 9] = [1.0, -5.0, 3.0, -2.0, 4.0, 10.0, 7.0, 0.0, -1.0];
        for (i, v) in verts.iter().enumerate() {
            tris[120 + i * 8..120 + (i + 1) * 8].copy_from_slice(&v.to_le_bytes());
        }
        container[32..40].copy_from_slice(&(tris.as_ptr() as u64).to_le_bytes());
        container[40..48].copy_from_slice(&2u64.to_le_bytes());

        // Out of bounds index 2 -> status 2
        let ret = sub_109c450(out.as_mut_ptr() as i64, container.as_ptr() as i64, 2);
        assert_eq!(ret, out.as_mut_ptr() as i64);
        assert_eq!(i32::from_le_bytes(out[0..4].try_into().unwrap()), 2);

        // In bounds index 1 -> status 0 and exact min/max AABB
        sub_109c450(out.as_mut_ptr() as i64, container.as_ptr() as i64, 1);
        assert_eq!(i32::from_le_bytes(out[0..4].try_into().unwrap()), 0);
        let min_x = f64::from_le_bytes(out[88..96].try_into().unwrap());
        let min_y = f64::from_le_bytes(out[96..104].try_into().unwrap());
        let min_z = f64::from_le_bytes(out[104..112].try_into().unwrap());
        let max_x = f64::from_le_bytes(out[112..120].try_into().unwrap());
        let max_y = f64::from_le_bytes(out[120..128].try_into().unwrap());
        let max_z = f64::from_le_bytes(out[128..136].try_into().unwrap());
        assert_eq!((min_x, min_y, min_z), (-2.0, -5.0, -1.0));
        assert_eq!((max_x, max_y, max_z), (7.0, 4.0, 10.0));
    }
}

// evidence=ida-playable | addr=0xf7b350 | size=582B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f7b350(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u8 = 0_u8;
    let mut v11: u64 = 0_u64;
    let mut v12: u64 = 0_u64;
    let mut v13: u64 = 0_u64;
    let mut v15: u32 = 0_u32;
    let mut v16: i64 = 0_i64;
    let mut v17: i32 = 0_i32;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f40b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f60ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f7a4c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v20 = a2;
                v21 = 1_i64;
                let _ = ((v18 as i64), v20);
                let _ = (((v18 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = sub_30d440(&[(v22 as i64), 0_i64, (v18 as i64)]);
                v7 = ((v22 as i64) as i128);
                _pc = if ((v21 == 1_i64) && (v20 == 99_i64)) { 1 } else { 11 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(16_i64)) == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 28;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v8 = ((a1.wrapping_add(24_i64)) as u64);
                v22 = ((((((v22 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
                _pc = if ((((v8 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 5 } else { 6 };
            }
            5 => {
                v19 = (_mm_loadu_si128(&[(v23 as i64)]) as i128);
                v18 = ((v22 as i64) as i128);
                _pc = 7;
            }
            6 => {
                let _ = (((v18 as i64).wrapping_add(1_i64)), 2_i64);
                let _ = (((v19 as i64).wrapping_add(0_i64)), (v8 as i64));
                v18 = ((((((v18 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as i128);
                let _ = sub_1776f90(&[(v22 as i64)]);
                _pc = 7;
            }
            7 => {
                v24 = sub_f7a4c0(&[(v18 as i64)]);
                v13 = ((v12 as i64) as u64);
                let _ = sub_f40b00(&[(v18 as i64)]);
                v11 = ((v13 as i64) as u64);
                _pc = if (((if ((v13 as i64) < (a4 as i64)) { 1_i64 } else { 0_i64 }) & v24) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 28;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 21;
            }
            11 => {
                v9 = sub_a32380(&[a1, ((v22 as i64).wrapping_add(1_i64)), ((v23 as i64).wrapping_add(0_i64))]);
                _pc = if (v9 == 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 28;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = if (v9 == 0_i64) { 15 } else { 17 };
            }
            15 => {
                _pc = 28;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v10 = (sub_f7a4c0(&[v9]) as u8);
                _pc = if (((if ((v11 as i64) < (a4 as i64)) { 1_i64 } else { 0_i64 }) & (v10 as i64)) == 0_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 28;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = if ((a3.wrapping_add(((24_i64.wrapping_mul((v11 as i64))).wrapping_add(16_i64)))) != 0_i64) { 22 } else { 27 };
            }
            22 => {
                result = sub_f60ac0(&[(a3.wrapping_add(((24_i64.wrapping_mul((v11 as i64))).wrapping_add(8_i64))))]);
                _pc = if ((v7 as i64) != 0_i64) { 23 } else { 25 };
            }
            23 => {
                v15 = (result as u32);
                let _ = free(&[((v7 as i64).wrapping_add(1_i64))]);
                return (v15 as i64);
            }
            24 => {
                _pc = 25;
            }
            25 => {
                return result;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = if ((v7 as i64) != 0_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = free(&[((v7 as i64).wrapping_add(1_i64))]);
                _pc = 30;
            }
            30 => {
                v16 = sub_a32380(&[a1, v20, v21]);
                result = 0_i64;
                _pc = if (v16 != 0_i64) { 31 } else { 41 };
            }
            31 => {
                v17 = (v16 as i32);
                _pc = if (v16 != 0_i64) { 32 } else { 40 };
            }
            32 => {
                _pc = if ((v17 as i64) == 3_i64) { 33 } else { 35 };
            }
            33 => {
                return sub_f60ac0(&[(v16.wrapping_add(2_i64))]);
            }
            34 => {
                _pc = 39;
            }
            35 => {
                _pc = if ((v17 as i64) == 2_i64) { 36 } else { 38 };
            }
            36 => {
                return 1_i64;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                return result;
            }
            42 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf9aea0 | size=134B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f9aea0(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v4: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_a32380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a3 == 1_i64) { 1 } else { 18 };
            }
            1 => {
                _pc = match a2 {
                    0_i64 => 3, /* unrecovered variant at 0xf9aea0 */
                    _ => 15, /* unrecovered default arm at 0xf9aea0 */
                };
            }
            2 => {
                _pc = 3;
            }
            3 => {
                result = ((if ((a1.wrapping_add(136_i64)) != -1_i64) { 1_i64 } else { 0_i64 }) as i8);
                _pc = 17;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                result = ((a1.wrapping_add(32_i64)) as i8);
                _pc = 17;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                result = ((a1.wrapping_add(48_i64)) as i8);
                _pc = 17;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                result = ((if ((a1.wrapping_add(64_i64)) != -1_i64) { 1_i64 } else { 0_i64 }) as i8);
                _pc = 17;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                result = ((if ((a1.wrapping_add(112_i64)) != -1_i64) { 1_i64 } else { 0_i64 }) as i8);
                _pc = 17;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                result = ((if ((a1.wrapping_add(88_i64)) != -1_i64) { 1_i64 } else { 0_i64 }) as i8);
                _pc = 17;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 25;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 29;
            }
            18 => {
                _pc = if (a2 == 26995_i64) { 19 } else { 21 };
            }
            19 => {
                return (a1 as i8);
            }
            20 => {
                _pc = 28;
            }
            21 => {
                _pc = if (a2 == 26979_i64) { 22 } else { 24 };
            }
            22 => {
                return ((a1.wrapping_add(16_i64)) as i8);
            }
            23 => {
                _pc = 27;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v4 = sub_a32380(&[a1, a2, a3]);
                return ((if ((v4 != 0_i64) && (v4 != 0_i64)) { 1_i64 } else { 0_i64 }) as i8);
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                return ((result as i64) as i8);
            }
            30 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// split-locals | addr=0xf9b760 | source=crates/kr-sim/src/world/manager.rs:? | blocks=149 | chunks=4
#[allow(dead_code)]
struct LocalsF9B760 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    result: i128,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: i32,
    v18: i8,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: u64,
    v26: u64,
    v27: i64,
    v28: i32,
    v29: i8,
    v30: i64,
    v31: i64,
    v32: i8,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v8: i64,
    _ret: i128,
}

// split-helper 1/4 | addr=0xf9b760 | source=crates/kr-sim/src/world/manager.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f9b760_part0(l: &mut LocalsF9B760, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (sub_a32530(&[]) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(105);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(match l.a4 {
                26995_i64 => 5, /* unrecovered variant at 0xf9b760 */
                26979_i64 => 10, /* unrecovered variant at 0xf9b760 */
                25705_i64 => 15, /* unrecovered variant at 0xf9b760 */
                _ => 66, /* unrecovered default arm at 0xf9b760 */
            });
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if (l.a1 == 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(91);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(19);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if ((l.a1.wrapping_add(16_i64)) == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(91);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(19);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v18 = ((l.a1.wrapping_add(192_i64)) as i8);
            return Some(if (((l.v18 as i64) == -1_i64) || ((l.v18 as i64) == 0_i64)) { 16 } else { 18 });
        }
        16 => {
            return Some(91);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (l.a4 == 26995_i64) { 20 } else { 24 });
        }
        20 => {
            l.v19 = 8_i64;
            return Some(if (l.a1 != 1_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(26);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(61);
        }
        24 => {
            return Some(if ((l.a4 != 26979_i64) || ({ let _ = ({ l.v19 = 24_i64; (l.v19 as i64) }); ((l.a1.wrapping_add(16_i64)) != 1_i64) })) { 25 } else { 60 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if (l.a4 == 25705_i64) { 27 } else { 34 });
        }
        27 => {
            l.v32 = ((l.a1.wrapping_add(192_i64)) as i8);
            return Some(if ((l.v32 as i64) == -1_i64) { 28 } else { 30 });
        }
        28 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v33 = (l.a1.wrapping_add(192_i64));
            return Some(if ((l.v32 as i64) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(58);
        }
        34 => {
            l.v20 = (l.a1.wrapping_add(352_i64));
            l.result = (_mm_loadl_epi64(&[0_i64]) as i128);
            return Some(if (l.v20 == 0_i64) { 35 } else { 37 });
        }
        35 => {
            l._ret = ((l.result as i64) as i128);
            return None;
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v37 = (l.a1.wrapping_add(360_i64));
            return Some(38);
        }
        38 => {
            l.v21 = (l.v20.wrapping_add(360_i64));
            l.v35 = l.v20;
            l.v39 = (l.v20.wrapping_add(626_i64));
            l.v22 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v39))));
            l.v23 = -1_i64;
            return Some(39);
        }
        39 => {
            return Some(if (l.v22 == 0_i64) { 40 } else { 46 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xf9b760 | source=crates/kr-sim/src/world/manager.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f9b760_part1(l: &mut LocalsF9B760, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v23 = l.v39;
            return Some(41);
        }
        41 => {
            l.result = (_mm_loadl_epi64(&[0_i64]) as i128);
            return Some(if (l.v37 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            l._ret = ((l.result as i64) as i128);
            return None;
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            l.v20 = (l.v35.wrapping_add(((8_i64.wrapping_mul(l.v23)).wrapping_add(632_i64))));
            return Some(38);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v24 = (l.v21.wrapping_add(24_i64));
            l.v25 = ((l.v21.wrapping_add(16_i64)) as u64);
            l.v26 = (((l.v25 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v25 as i64) >= 2_i64) { 47 } else { 48 });
        }
        47 => {
            l.v25 = (2_i64 as u64);
            return Some(48);
        }
        48 => {
            l.v27 = ((l.v26 as i64).wrapping_neg());
            l.v28 = (memcmp(&[l.a4, (l.v21.wrapping_add(8_i64)), (l.v25 as i64)]) as i32);
            return Some(if ((l.v28 as i64) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            l.v27 = (l.v28 as i64);
            return Some(50);
        }
        50 => {
            l.v29 = (((if (l.v27 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v27 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            l.v22 = (l.v22 as i64).wrapping_sub(24_i64);
            l.v21 = l.v24;
            return Some(if ((l.v29 as i64) == 1_i64) { 39 } else { 51 });
        }
        51 => {
            return Some(if ((l.v29 as i64) != 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(41);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v33 = (l.v35.wrapping_add((32_i64.wrapping_mul(l.v23))));
            return Some(if (l.v33 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = sub_a33660(&[l.v33]);
            l._ret = ((l.result as i64) as i128);
            return None;
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v30 = (((l.a1.wrapping_add(l.v19)).wrapping_shr((52_i64 as u32))) & 2047_i64);
            let _ = sub_1fa2550(&[]);
            return Some(if (l.v30 < 2047_i64) { 62 } else { 64 });
        }
        62 => {
            l._ret = ((l.result as i64) as i128);
            return None;
        }
        63 => {
            return Some(64);
        }
        64 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(68);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v8 = (l.a1.wrapping_add(352_i64));
            return Some(if (l.v8 != 0_i64) { 69 } else { 90 });
        }
        69 => {
            l.v40 = l.a2;
            l.v38 = l.a3;
            l.v36 = (l.a1.wrapping_add(360_i64));
            return Some(70);
        }
        70 => {
            l.v10 = (l.v8.wrapping_add(360_i64));
            l.v34 = l.v8;
            l.v41 = (l.v8.wrapping_add(626_i64));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v41))));
            l.v12 = -1_i64;
            return Some(71);
        }
        71 => {
            return Some(if (l.v11 == 0_i64) { 72 } else { 78 });
        }
        72 => {
            l.v12 = l.v41;
            l.a3 = l.v38;
            l.a2 = l.v40;
            return Some(73);
        }
        73 => {
            l.v8 = l.v34;
            return Some(if (l.v36 == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(91);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v36 = (l.v36 as i64).wrapping_sub(1_i64) as i64;
            l.v8 = (l.v34.wrapping_add(((8_i64.wrapping_mul(l.v12)).wrapping_add(632_i64))));
            return Some(70);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v13 = (l.v10.wrapping_add(24_i64));
            l.v14 = ((l.v10.wrapping_add(16_i64)) as u64);
            l.v15 = (((l.v14 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v14 as i64) >= 2_i64) { 79 } else { 80 });
        }
        79 => {
            l.v14 = (2_i64 as u64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xf9b760 | source=crates/kr-sim/src/world/manager.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f9b760_part2(l: &mut LocalsF9B760, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f9a030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v16 = ((l.v15 as i64).wrapping_neg());
            l.v17 = (memcmp(&[l.a4, (l.v10.wrapping_add(8_i64)), (l.v14 as i64)]) as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 81 } else { 82 });
        }
        81 => {
            l.v16 = (l.v17 as i64);
            return Some(82);
        }
        82 => {
            l.v8 = (((((l.v8 as i64) >> 8) << 8) | ((((if (l.v16 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v16 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v12 = (l.v12 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v10 = l.v13;
            return Some(if (l.v8 == 1_i64) { 71 } else { 83 });
        }
        83 => {
            l.a3 = l.v38;
            l.a2 = l.v40;
            return Some(if (l.v8 != 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(73);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if ((l.v34.wrapping_add((32_i64.wrapping_mul(l.v12)))) != 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(19);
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
            return Some(if (l.a3 == 2_i64) { 92 } else { 107 });
        }
        92 => {
            return Some(if (l.a2 == 26995_i64) { 93 } else { 97 });
        }
        93 => {
            return Some(if (l.a1 == 0_i64) { 94 } else { 96 });
        }
        94 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(104);
        }
        97 => {
            return Some(if (l.a2 != 26979_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(144);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(if ((l.a1.wrapping_add(16_i64)) == 0_i64) { 101 } else { 103 });
        }
        101 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = sub_f9a030(&[l.a1, l.a2, l.a3]);
            l._ret = ((l.result as i64) as i128);
            return None;
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(if (l.a3 == 1_i64) { 108 } else { 143 });
        }
        108 => {
            return Some(match l.a2 {
                0_i64 => 110, /* unrecovered variant at 0xf9b760 */
                _ => 140, /* unrecovered default arm at 0xf9b760 */
            });
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(if ((l.a1.wrapping_add(136_i64)) == -1_i64) { 111 } else { 113 });
        }
        111 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(105);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(if ((l.a1.wrapping_add(32_i64)) == 0_i64) { 116 } else { 118 });
        }
        116 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(105);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xf9b760 | source=crates/kr-sim/src/world/manager.rs:? | blocks=120..149
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f9b760_part3(l: &mut LocalsF9B760, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.a1.wrapping_add(48_i64)) == 0_i64) { 121 } else { 123 });
        }
        121 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(105);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(if ((l.a1.wrapping_add(64_i64)) == -1_i64) { 126 } else { 128 });
        }
        126 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(105);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if ((l.a1.wrapping_add(112_i64)) == -1_i64) { 131 } else { 133 });
        }
        131 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(105);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if ((l.a1.wrapping_add(88_i64)) == -1_i64) { 136 } else { 138 });
        }
        136 => {
            l._ret = (_mm_loadl_epi64(&[0_i64]) as i128);
            return None;
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(105);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(142);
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
            l.v31 = sub_a32380(&[l.a1, l.a2, l.a3, l.v8]);
            l.result = (_mm_loadl_epi64(&[0_i64]) as i128);
            return Some(if ((l.v31 != 0_i64) && (l.v31 != 0_i64)) { 145 } else { 147 });
        }
        145 => {
            return Some(105);
        }
        146 => {
            return Some(147);
        }
        147 => {
            l._ret = ((l.result as i64) as i128);
            return None;
        }
        148 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf9b760 | size=1047B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f9b760(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i128 {
    let mut l = LocalsF9B760 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i128,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i32,
        v18: 0_i8,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i32,
        v29: 0_i8,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v8: 0_i64,
        _ret: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f9b760_part0(&mut l, _pc),
            1 => sub_f9b760_part1(&mut l, _pc),
            2 => sub_f9b760_part2(&mut l, _pc),
            3 => sub_f9b760_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xfae3d0 | size=134B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fae3d0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut v4: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_a32380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a337a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v8 = v4;
                _pc = if (a3 == 1_i64) { 1 } else { 15 };
            }
            1 => {
                v5 = (a2 as i32);
                _pc = if ((v5 as i64) == 105_i64) { 2 } else { 6 };
            }
            2 => {
                a4 = (a1.wrapping_add(32_i64));
                _pc = if ((a1.wrapping_add(32_i64)) == 0_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 27;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 13;
            }
            6 => {
                _pc = if ((v5 as i64) != 111_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 27;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                a4 = (a1.wrapping_add(48_i64));
                _pc = if ((a1.wrapping_add(48_i64)) == 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 27;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                return v8;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (a2 == 26995_i64) { 16 } else { 21 };
            }
            16 => {
                a4 = a1;
                _pc = if (a1 == 0_i64) { 17 } else { 19 };
            }
            17 => {
                _pc = 27;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                return v8;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = if (a2 == 26979_i64) { 22 } else { 26 };
            }
            22 => {
                a4 = (a1.wrapping_add(16_i64));
                _pc = if ((a1.wrapping_add(16_i64)) != 0_i64) { 23 } else { 25 };
            }
            23 => {
                return v8;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v7 = sub_a32380(&[a1, a2, a3, a4]);
                _pc = if ((v7 != 0_i64) && (v7 != 0_i64)) { 28 } else { 30 };
            }
            28 => {
                return sub_a337a0(&[v7, 0_i64]);
            }
            29 => {
                _pc = 32;
            }
            30 => {
                return v8;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xfae460 | size=4095B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fae460(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: i128, mut a8: i128, mut a9: f64) -> u64 {
    let mut cosx: u64 = 0_u64;
    let mut result: u64 = 0_u64;
    let mut sinx: u64 = 0_u64;
    let mut src: i64 = 0_i64;
    let mut v100: i8 = 0_i8;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v104: u64 = 0_u64;
    let mut v105: i64 = 0_i64;
    let mut v106: i64 = 0_i64;
    let mut v107: i64 = 0_i64;
    let mut v108: f64 = 0.0_f64;
    let mut v109: i128 = 0_i128;
    let mut v110: i128 = 0_i128;
    let mut v111: i128 = 0_i128;
    let mut v112: i128 = 0_i128;
    let mut v113: f64 = 0.0_f64;
    let mut v120: f64 = 0.0_f64;
    let mut v121: f64 = 0.0_f64;
    let mut v122: i128 = 0_i128;
    let mut v123: f64 = 0.0_f64;
    let mut v127: i128 = 0_i128;
    let mut v128: i128 = 0_i128;
    let mut v129: f64 = 0.0_f64;
    let mut v13: i128 = 0_i128;
    let mut v133: i64 = 0_i64;
    let mut v134: u64 = 0_u64;
    let mut v135: u64 = 0_u64;
    let mut v136: u64 = 0_u64;
    let mut v137: u64 = 0_u64;
    let mut v138: u64 = 0_u64;
    let mut v139: u64 = 0_u64;
    let mut v14: i128 = 0_i128;
    let mut v142: i128 = 0_i128;
    let mut v143: i128 = 0_i128;
    let mut v144: i128 = 0_i128;
    let mut v145: i64 = 0_i64;
    let mut v146: i32 = 0_i32;
    let mut v147: i64 = 0_i64;
    let mut v148: f64 = 0.0_f64;
    let mut v149: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v150: f64 = 0.0_f64;
    let mut v151: i128 = 0_i128;
    let mut v152: f64 = 0.0_f64;
    let mut v153: i64 = 0_i64;
    let mut v154: i128 = 0_i128;
    let mut v155: i64 = 0_i64;
    let mut v156: i128 = 0_i128;
    let mut v157: i64 = 0_i64;
    let mut v158: f64 = 0.0_f64;
    let mut v159: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v160: i128 = 0_i128;
    let mut v161: i64 = 0_i64;
    let mut v162: i128 = 0_i128;
    let mut v163: i128 = 0_i128;
    let mut v164: i128 = 0_i128;
    let mut v165: i32 = 0_i32;
    let mut v166: i8 = 0_i8;
    let mut v167: i64 = 0_i64;
    let mut v168: i64 = 0_i64;
    let mut v169: i8 = 0_i8;
    let mut v17: i8 = 0_i8;
    let mut v170: i32 = 0_i32;
    let mut v171: i8 = 0_i8;
    let mut v172: i8 = 0_i8;
    let mut v173: i64 = 0_i64;
    let mut v174: i64 = 0_i64;
    let mut v175: i64 = 0_i64;
    let mut v176: i32 = 0_i32;
    let mut v177: i8 = 0_i8;
    let mut v178: i32 = 0_i32;
    let mut v18: f64 = 0.0_f64;
    let mut v19: i64 = 0_i64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: i128 = 0_i128;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: u64 = 0_u64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: f64 = 0.0_f64;
    let mut v45: i128 = 0_i128;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
    let mut v54: f64 = 0.0_f64;
    let mut v55: f64 = 0.0_f64;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: f64 = 0.0_f64;
    let mut v59: i128 = 0_i128;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i128 = 0_i128;
    let mut v64: i128 = 0_i128;
    let mut v65: i128 = 0_i128;
    let mut v66: i128 = 0_i128;
    let mut v67: i128 = 0_i128;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v70: f64 = 0.0_f64;
    let mut v71: f64 = 0.0_f64;
    let mut v72: f64 = 0.0_f64;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: f64 = 0.0_f64;
    let mut v77: f64 = 0.0_f64;
    let mut v78: f64 = 0.0_f64;
    let mut v79: f64 = 0.0_f64;
    let mut v80: f64 = 0.0_f64;
    let mut v81: f64 = 0.0_f64;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: f64 = 0.0_f64;
    let mut v85: i128 = 0_i128;
    let mut v86: i128 = 0_i128;
    let mut v87: i128 = 0_i128;
    let mut v88: i128 = 0_i128;
    let mut v89: f64 = 0.0_f64;
    let mut v9: u32 = 0_u32;
    let mut v90: f64 = 0.0_f64;
    let mut v91: f64 = 0.0_f64;
    let mut v92: i64 = 0_i64;
    let mut v93: i128 = 0_i128;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    let mut x: f64 = 0.0_f64;
    let mut xa: i128 = 0_i128;
    let mut xb: f64 = 0.0_f64;
    let mut y: f64 = 0.0_f64;
    let mut ya: i128 = 0_i128;
    let mut yb: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movehl_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let atan2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1c96c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_faf460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fb4c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v13 = (_mm_and_pd(&[_mm_cmpord_sd(&[(a2.wrapping_add(904_i64)), (a2.wrapping_add(904_i64))]), (a2.wrapping_add(904_i64))]) as i128);
    v14 = (-4609434218613702656_i64 as i128);
    if (((v13 as i64).wrapping_add(0_i64)) >= ((-3.0_f64).to_bits() as i64)) {
        v14 = ((v13 as i64) as i128);
        if (((v13 as i64).wrapping_add(0_i64)) > ((3.0_f64).to_bits() as i64)) {
            v14 = (0_i64 as i128);
        }
    }
    let _ = (((v14 as i64).wrapping_add(0_i64)), (((v14 as i64).wrapping_add(0_i64)).wrapping_mul(((100.0_f64).to_bits() as i64))));
    if (((((v14 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) {
        v122 = ((v14 as i64) as i128);
        let _ = (((v14 as i64).wrapping_add(0_i64)), sub_1fa22b0(&[((v14 as i64).wrapping_add(0_i64))]));
        if ((((v122 as i64).wrapping_add(0_i64)).wrapping_sub(((v14 as i64).wrapping_add(0_i64)))) >= ((0.5_f64).to_bits() as i64)) {
            let _ = (((v14 as i64).wrapping_add(0_i64)), (((v14 as i64).wrapping_add(0_i64)).wrapping_add(((1.0_f64).to_bits() as i64))));
        } else {
            if (((if (((v14 as i64).wrapping_add(0_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | (if ((_mm_movemask_pd(&[(v122 as i64)]) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) {
                let _ = (((v14 as i64).wrapping_add(0_i64)), ((-0.0_f64).to_bits() as i64));
            }
        }
    }
    v123 = (((v14 as i64).wrapping_add(0_i64)) as f64);
    v15 = (sub_1fa2550(&[(a2.wrapping_add(912_i64))]) as f64);
    let _ = (v16, ((0.0_f64).to_bits() as i64));
    if ((v15 as i64) >= ((0.0_f64).to_bits() as i64)) {
        let _ = (v16, (v15 as i64));
        if ((v15 as i64) > ((5.0_f64).to_bits() as i64)) {
            let _ = (v16, ((5.0_f64).to_bits() as i64));
        }
    }
    v17 = (((a2.wrapping_add(990_i64)) | ((a1.wrapping_add(1076_i64)) ^ 1_i64)) as i8);
    v18 = ((v123 as i64) as f64);
    if (((v17 as i64) & 1_i64) == 0_i64) {
        v113 = (v16 as f64);
        v19 = malloc(&[5_i64]);
        if (v19 == 0_i64) {
            v108 = (sub_16c973(&[1_i64, 5_i64]) as f64);
            return (sub_faf460(&[(v108 as i64)]) as u64);
        }
        let _ = ((v19.wrapping_add(4_i64)), 48_i64);
        let _ = (v19, 1600414064_i64);
        v133 = v19;
        if ((v113 as i64) >= ((2.0_f64).to_bits() as i64)) {
            v22 = ((a8 as i64) as i128);
            if ((fmin(&[fmax(&[(v113 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) & 1_i64) != 0_i64) {
                v22 = ((a7 as i64) as i128);
            }
            v23 = (fmin(&[(a9 as i64), ((v22 as i64).wrapping_add(0_i64))]) as f64);
            v24 = ((_mm_cmpunord_sd(&[(v22 as i64), (v22 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((v21 as i64), (((v24 as i64) & (a9 as i64)) | ((!(v24 as i64)) & (v23 as i64))));
        } else {
            v20 = ((_mm_cmpunord_sd(&[(a8 as i64), (a8 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((v21 as i64), (((!(v20 as i64)) & fmin(&[((a7 as i64).wrapping_add(0_i64)), ((a8 as i64).wrapping_add(0_i64))])) | ((v20 as i64) & ((a7 as i64).wrapping_add(0_i64)))));
        }
        v25 = (a3 as u64);
        v109 = ((a3.wrapping_add(1_i64)) as i128);
        if ((a3 & 1_i64) != 0_i64) {
            v26 = (((a3.wrapping_add(2_i64)).wrapping_mul(((-0.5_f64).to_bits() as i64))) as f64);
        } else {
            v26 = (((-0.0_f64).to_bits() as i64) as f64);
        }
        v120 = (({ let _d = ((10.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (v21 as i64).wrapping_div(_d) } }) as f64);
        let _ = sincos(&[(v26 as i64), (sinx as i64), (cosx as i64)]);
        let _ = (((v27 as i64).wrapping_add(0_i64)), (v109 as i64));
        let _ = (((v27 as i64).wrapping_add(1_i64)), (a3.wrapping_add(3_i64)));
        v110 = (_mm_and_si128(&[_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_shuffle_epi32(&[(v25 as i64), 0_i64]), 31_i64]), 31_i64]), _mm_mul_pd(&[(v27 as i64), 0_i64])]) as i128);
        let _ = sincos(&[(v110 as i64), (v137 as i64), (v136 as i64)]);
        let _ = sincos(&[_mm_shuffle_epi32(&[(v110 as i64), 238_i64]), (v139 as i64), (v138 as i64)]);
        v28 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(v138 as i64), (v137 as i64)]), _mm_unpacklo_pd(&[(v136 as i64), (v138 as i64)])]) as i128);
        v29 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(v139 as i64), (v136 as i64)]), _mm_unpacklo_pd(&[(v137 as i64), (v139 as i64)])]) as i128);
        v30 = (_mm_unpacklo_pd(&[(cosx as i64), (cosx as i64)]) as i128);
        v31 = (_mm_mul_pd(&[(v28 as i64), (v30 as i64)]) as i128);
        v32 = (_mm_mul_pd(&[(v30 as i64), (v29 as i64)]) as i128);
        v33 = (_mm_unpacklo_pd(&[(sinx as i64), (sinx as i64)]) as i128);
        v34 = (_mm_mul_pd(&[(v29 as i64), (v33 as i64)]) as i128);
        v35 = (_mm_mul_pd(&[(v33 as i64), (v28 as i64)]) as i128);
        v36 = (_mm_add_pd(&[(v32 as i64), (v35 as i64)]) as i128);
        v37 = (_mm_add_pd(&[(v31 as i64), (v34 as i64)]) as i128);
        v38 = (_mm_sub_pd(&[(v32 as i64), (v35 as i64)]) as i128);
        v41 = (_mm_sub_pd(&[(v31 as i64), (v34 as i64)]) as i128);
        v39 = (_mm_unpackhi_pd(&[(v41 as i64), (v38 as i64)]) as i128);
        let _ = (((v40 as i64).wrapping_add(1_i64)), ((v38 as i64).wrapping_add(1_i64)));
        let _ = (((v40 as i64).wrapping_add(0_i64)), ((v36 as i64).wrapping_add(0_i64)));
        let _ = (((v41 as i64).wrapping_add(0_i64)), ((v37 as i64).wrapping_add(0_i64)));
        if ((v113 as i64) < ((2.0_f64).to_bits() as i64)) {
            if ((v113 as i64) == ((1.0_f64).to_bits() as i64)) {
                v63 = (_mm_unpacklo_pd(&[(v37 as i64), (v36 as i64)]) as i128);
                v64 = (_mm_mul_pd(&[(v40 as i64), -9223372036854775808_i64]) as i128);
                v65 = (_mm_mul_pd(&[0_i64, (v41 as i64)]) as i128);
                v66 = (_mm_unpackhi_pd(&[(v65 as i64), (v65 as i64)]) as i128);
                v67 = (_mm_mul_pd(&[(v41 as i64), 0_i64]) as i128);
                v68 = (_mm_shuffle_pd(&[_mm_sub_pd(&[_mm_sub_pd(&[(v67 as i64), (v39 as i64)]), (v64 as i64)]), _mm_add_pd(&[_mm_unpacklo_pd(&[(v39 as i64), (v64 as i64)]), _mm_add_pd(&[_mm_unpacklo_pd(&[(v63 as i64), (v63 as i64)]), (v67 as i64)])]), 2_i64]) as i128);
                let _ = (((v63 as i64).wrapping_add(1_i64)), ((v66 as i64).wrapping_add(1_i64)));
                let _ = (((v63 as i64).wrapping_add(0_i64)), (((v66 as i64).wrapping_add(0_i64)).wrapping_add(((v65 as i64).wrapping_add(0_i64)))));
                let _ = (((v65 as i64).wrapping_add(0_i64)), (((v65 as i64).wrapping_add(0_i64)).wrapping_sub(((v66 as i64).wrapping_add(0_i64)))));
                v62 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_unpackhi_pd(&[(v38 as i64), (v38 as i64)]), 0_i64]), _mm_add_pd(&[_mm_unpacklo_pd(&[(v63 as i64), (v65 as i64)]), _mm_mul_pd(&[_mm_unpacklo_pd(&[(v36 as i64), (v36 as i64)]), 0_i64])])]) as i128);
                v41 = (_mm_sub_pd(&[(v68 as i64), _mm_unpackhi_pd(&[(v64 as i64), (v64 as i64)])]) as i128);
            } else {
                let _ = (((v36 as i64).wrapping_add(0_i64)), (((v36 as i64).wrapping_add(0_i64)).wrapping_neg()));
                let _ = (((v36 as i64).wrapping_add(1_i64)), (((v36 as i64).wrapping_add(1_i64)).wrapping_neg()));
                v62 = (_mm_shuffle_pd(&[(v38 as i64), (v36 as i64), 1_i64]) as i128);
            }
        } else {
            v142 = (_mm_mul_pd(&[(v40 as i64), -4618827765636973619_i64]) as i128);
            let _ = (((v42 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((v42 as i64).wrapping_add(1_i64)), ((0.7071067811865475_f64).to_bits() as i64));
            xa = (_mm_mul_pd(&[(v42 as i64), (v41 as i64)]) as i128);
            v128 = (_mm_unpackhi_pd(&[(xa as i64), (xa as i64)]) as i128);
            let _ = (((v37 as i64).wrapping_add(0_i64)), (((v37 as i64).wrapping_add(0_i64)).wrapping_mul(((-0.7071067811865475_f64).to_bits() as i64))));
            v144 = ((v37 as i64) as i128);
            y = (((_mm_unpackhi_pd(&[(v38 as i64), (v38 as i64)]).wrapping_add(0_i64)).wrapping_mul(((0.7071067811865476_f64).to_bits() as i64))) as f64);
            v127 = ((v36 as i64) as i128);
            v143 = ((v39 as i64) as i128);
            let _ = sincos(&[(((v113 as i64).wrapping_add(((-2.0_f64).to_bits() as i64))).wrapping_mul((((1.570796326794897_f64).to_bits() as i64).wrapping_mul(((0.5_f64).to_bits() as i64))))), (v135 as i64), (v134 as i64)]);
            let _ = (((v43 as i64).wrapping_add(1_i64)), ((v128 as i64).wrapping_add(1_i64)));
            v44 = ((((v128 as i64).wrapping_add(0_i64)).wrapping_add((((xa as i64).wrapping_add(0_i64)).wrapping_add(((v142 as i64).wrapping_add((_mm_unpackhi_pd(&[(v142 as i64), (v142 as i64)]).wrapping_add(0_i64)))))))) as f64);
            let _ = (((v45 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((v45 as i64).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
            v46 = (_mm_mul_pd(&[(v45 as i64), _mm_unpacklo_pd(&[(v143 as i64), (xa as i64)])]) as i128);
            let _ = (((v47 as i64).wrapping_add(1_i64)), ((v144 as i64).wrapping_add(1_i64)));
            v48 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(v127 as i64), (v127 as i64)]), 0_i64]) as i128);
            let _ = (((v47 as i64).wrapping_add(0_i64)), (((v144 as i64).wrapping_add(0_i64)).wrapping_add(((((v46 as i64).wrapping_add(0_i64)).wrapping_sub(((v48 as i64).wrapping_add(0_i64)))).wrapping_add((y as i64))))));
            v49 = (_mm_mul_pd(&[(v41 as i64), 0_i64]) as i128);
            let _ = (((v49 as i64).wrapping_add(1_i64)), (_mm_add_pd(&[(v49 as i64), (v46 as i64)]).wrapping_add(1_i64)));
            let _ = (((v49 as i64).wrapping_add(0_i64)), (((v49 as i64).wrapping_add(0_i64)).wrapping_sub(((v46 as i64).wrapping_add(0_i64)))));
            v50 = (_mm_sub_pd(&[(v49 as i64), (v48 as i64)]) as i128);
            v51 = (_mm_mul_pd(&[_mm_movehl_ps(&[(v142 as i64), (v143 as i64)]), 0_i64]) as i128);
            let _ = (((v46 as i64).wrapping_add(0_i64)), (((v50 as i64).wrapping_add(0_i64)).wrapping_add(((v51 as i64).wrapping_add(0_i64)))));
            v52 = (_mm_sub_pd(&[(v50 as i64), (v51 as i64)]) as i128);
            let _ = (((v51 as i64).wrapping_add(1_i64)), ((v52 as i64).wrapping_add(1_i64)));
            let _ = (((v51 as i64).wrapping_add(0_i64)), ((v46 as i64).wrapping_add(0_i64)));
            v53 = (_mm_unpackhi_pd(&[(v52 as i64), (v52 as i64)]) as i128);
            v54 = (((v53 as i64).wrapping_add(1_i64)) as f64);
            v55 = ((((v134 as i64).wrapping_mul(((v53 as i64).wrapping_add(0_i64)))).wrapping_add(((v135 as i64).wrapping_mul(((v46 as i64).wrapping_add(0_i64)))))) as f64);
            v56 = (0_i64 as i128);
            let _ = (((v57 as i64).wrapping_add(1_i64)), ((v144 as i64).wrapping_add(1_i64)));
            let _ = (((v57 as i64).wrapping_add(0_i64)), (((v47 as i64).wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64))));
            let _ = (((v46 as i64).wrapping_add(0_i64)), (((v46 as i64).wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64))));
            v58 = ((((v53 as i64).wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64))) as f64);
            v59 = (_mm_unpacklo_pd(&[(v134 as i64), (v135 as i64)]) as i128);
            v60 = (_mm_mul_pd(&[(v51 as i64), (v59 as i64)]) as i128);
            let _ = (((v60 as i64).wrapping_add(0_i64)), (((v60 as i64).wrapping_add(0_i64)).wrapping_sub(((_mm_unpackhi_pd(&[(v60 as i64), (v60 as i64)]).wrapping_add(0_i64)).wrapping_sub((((0.0_f64).to_bits() as i64).wrapping_mul((v44 as i64))))))));
            let _ = (((v56 as i64).wrapping_add(0_i64)), ((((0.0_f64).to_bits() as i64).wrapping_mul((v44 as i64))).wrapping_add((v55 as i64))));
            let _ = (((v61 as i64).wrapping_add(1_i64)), (v54 as i64));
            let _ = (((v61 as i64).wrapping_add(0_i64)), ((v58 as i64).wrapping_add((((v46 as i64).wrapping_add(0_i64)).wrapping_sub(((v135 as i64).wrapping_mul((v44 as i64))))))));
            let _ = (((v43 as i64).wrapping_add(0_i64)), (((v44 as i64).wrapping_mul((v134 as i64))).wrapping_add((((v46 as i64).wrapping_add(0_i64)).wrapping_sub((v58 as i64))))));
            v62 = (_mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(v47 as i64), (v47 as i64)]), (v59 as i64)]), _mm_unpacklo_pd(&[(v61 as i64), (v43 as i64)])]) as i128);
            v41 = (_mm_sub_pd(&[_mm_unpacklo_pd(&[(v60 as i64), (v56 as i64)]), _mm_unpacklo_pd(&[(v57 as i64), (v57 as i64)])]) as i128);
        }
        v69 = (_mm_add_pd(&[(v62 as i64), (v62 as i64)]) as i128);
        v70 = ((_mm_unpackhi_pd(&[(v41 as i64), (v41 as i64)]).wrapping_add(0_i64)) as f64);
        v71 = (((v70 as i64).wrapping_mul(((v69 as i64).wrapping_add(0_i64)))) as f64);
        v72 = (((_mm_unpackhi_pd(&[(v62 as i64), (v62 as i64)]).wrapping_add(0_i64)).wrapping_mul(((v69 as i64).wrapping_add(0_i64)))) as f64);
        v73 = (_mm_mul_pd(&[(v62 as i64), (v69 as i64)]) as i128);
        v74 = ((v69 as i64) as i128);
        v75 = (_mm_mul_pd(&[(v69 as i64), (v41 as i64)]) as i128);
        v76 = ((_mm_unpackhi_pd(&[(v73 as i64), (v73 as i64)]).wrapping_add(0_i64)) as f64);
        v77 = (((_mm_unpackhi_pd(&[(v75 as i64), (v75 as i64)]).wrapping_add(0_i64)).wrapping_sub(((v75 as i64).wrapping_add(0_i64)))) as f64);
        v121 = (fmax(&[(v120 as i64), ((0.1_f64).to_bits() as i64)]) as f64);
        v78 = (((v70 as i64).wrapping_add((v70 as i64))) as f64);
        v79 = (((v70 as i64).wrapping_mul(((v70 as i64).wrapping_add((v70 as i64))))) as f64);
        v80 = (((v78 as i64).wrapping_mul(((v41 as i64).wrapping_add(0_i64)))) as f64);
        x = (sqrt(&[(((v77 as i64).wrapping_mul((v77 as i64))).wrapping_add(((((1.0_f64).to_bits() as i64).wrapping_sub(((v76 as i64).wrapping_add(((v73 as i64).wrapping_add(0_i64)))))).wrapping_mul((((1.0_f64).to_bits() as i64).wrapping_sub(((v76 as i64).wrapping_add(((v73 as i64).wrapping_add(0_i64))))))))))]) as f64);
        v81 = (((((_mm_unpackhi_pd(&[(v74 as i64), (v74 as i64)]).wrapping_add(0_i64)).wrapping_mul(((v41 as i64).wrapping_add(0_i64)))).wrapping_add((v71 as i64))).wrapping_neg()) as f64);
        if ((x as i64) <= ((3.552713678800501e-15_f64).to_bits() as i64)) {
            let _ = (((v86 as i64).wrapping_add(0_i64)), atan2(&[(((v72 as i64).wrapping_add((v80 as i64))).wrapping_neg()), (((1.0_f64).to_bits() as i64).wrapping_sub(((v79 as i64).wrapping_add(((v73 as i64).wrapping_add(0_i64))))))]));
            v111 = ((v86 as i64) as i128);
            let _ = (((v85 as i64).wrapping_add(0_i64)), atan2(&[(v81 as i64), (x as i64)]));
            v84 = (((0.0_f64).to_bits() as i64) as f64);
        } else {
            v129 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((v76 as i64).wrapping_add(((v73 as i64).wrapping_add(0_i64)))))) as f64);
            let _ = (((v82 as i64).wrapping_add(0_i64)), atan2(&[((v72 as i64).wrapping_sub((v80 as i64))), (((1.0_f64).to_bits() as i64).wrapping_sub(((v79 as i64).wrapping_add((v76 as i64)))))]));
            v111 = ((v82 as i64) as i128);
            let _ = (((v83 as i64).wrapping_add(0_i64)), atan2(&[(v81 as i64), (x as i64)]));
            ya = ((v83 as i64) as i128);
            v84 = (atan2(&[(v77 as i64), (v129 as i64)]) as f64);
            v85 = ((ya as i64) as i128);
        }
        v87 = (_mm_unpacklo_pd(&[(v111 as i64), (v85 as i64)]) as i128);
        let _ = ((v88 as i64), (((v87 as i64).wrapping_add(0_i64)).wrapping_neg()));
        let _ = (((v88 as i64).wrapping_add(1_i64)), (((v87 as i64).wrapping_add(1_i64)).wrapping_neg()));
        v89 = (((v84 as i64).wrapping_neg()) as f64);
        let _ = (v16, (v113 as i64));
        v90 = (((v121 as i64).wrapping_mul(((3.6_f64).to_bits() as i64))) as f64);
        v91 = (((a5 as i64).wrapping_add((((0.4_f64).to_bits() as i64).wrapping_add(((_mm_cmple_sd(&[0_i64, (v113 as i64)]).wrapping_add(0_i64)) & (((0.5_f64).to_bits() as i64).wrapping_mul((a9 as i64)))))))) as f64);
        v92 = (a1.wrapping_add(808_i64));
        v18 = ((v123 as i64) as f64);
        v93 = ((v88 as i64) as i128);
        if (v92 == (a1.wrapping_add(792_i64))) {
            v112 = ((v88 as i64) as i128);
            yb = ((v89 as i64) as f64);
            xb = ((v91 as i64) as f64);
            let _ = sub_1c9730(&[(a1.wrapping_add(792_i64)), (((0.5_f64).to_bits() as i64).wrapping_mul((a9 as i64))), (v90 as i64), (v88 as i64), (v123 as i64), (v89 as i64), (v91 as i64)]);
            v91 = ((xb as i64) as f64);
            v89 = ((yb as i64) as f64);
            v93 = ((v112 as i64) as i128);
            v90 = (((v121 as i64).wrapping_mul(((3.6_f64).to_bits() as i64))) as f64);
            let _ = (v16, (v113 as i64));
            v18 = ((v123 as i64) as f64);
        }
        v94 = (a1.wrapping_add(800_i64));
        v95 = (1320_i64.wrapping_mul(v92));
        let _ = ((v94.wrapping_add(v95)), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(16_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(32_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(48_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(64_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(80_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(96_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(112_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(128_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(144_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(160_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(176_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(192_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(208_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(224_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(240_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(256_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(272_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(288_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(304_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(320_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(336_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(352_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(368_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(400_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(416_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(432_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(448_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(464_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(480_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(496_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(512_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(528_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(544_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(560_i64)))), 5_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(568_i64)))), v133);
        let _ = ((v94.wrapping_add((v95.wrapping_add(576_i64)))), 5_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(584_i64)))), -1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(608_i64)))), -1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(632_i64)))), -1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(776_i64)))), -1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(848_i64)))), -1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(872_i64)))), -1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(896_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(904_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(912_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(920_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(928_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(936_i64)))), -1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(968_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(984_i64)))), 4607182418800017408_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1120_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1104_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1088_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1072_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1056_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1040_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1024_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1008_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(992_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1136_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1144_i64)))), 4294967295_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1152_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1154_i64)))), 256_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1158_i64)))), 1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1159_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1173_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1181_i64)))), 196610_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1192_i64)))), 1_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1200_i64)))), (v90 as i64));
        let _ = ((v94.wrapping_add((v95.wrapping_add(1208_i64)))), 4615288898129284301_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1216_i64)))), (v90 as i64));
        let _ = ((v94.wrapping_add((v95.wrapping_add(1224_i64)))), (a4 as i64));
        let _ = ((v94.wrapping_add((v95.wrapping_add(1232_i64)))), (v91 as i64));
        let _ = ((v94.wrapping_add((v95.wrapping_add(1240_i64)))), (a6 as i64));
        let _ = ((v94.wrapping_add((v95.wrapping_add(1248_i64)))), (v93 as i64));
        let _ = ((v94.wrapping_add((v95.wrapping_add(1264_i64)))), (v89 as i64));
        let _ = ((v94.wrapping_add((v95.wrapping_add(1272_i64)))), 4615288898129284301_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1280_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1288_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1296_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1304_i64)))), 0_i64);
        let _ = ((v94.wrapping_add((v95.wrapping_add(1312_i64)))), 3329_i64);
        v96 = (v92.wrapping_add(1_i64));
        let _ = ((a1.wrapping_add(808_i64)), v96);
        v9 = ((v96.wrapping_sub(1_i64)) as u32);
    }
    v97 = (a2.wrapping_add(560_i64));
    v98 = (a2.wrapping_add(568_i64));
    v99 = (a2.wrapping_add(576_i64));
    v100 = ((a2.wrapping_add(1013_i64)) as i8);
    v147 = (a1.wrapping_add(16_i64));
    v148 = ((a4 as i64) as f64);
    v149 = ((a5 as i64) as f64);
    v150 = ((a6 as i64) as f64);
    v151 = (_mm_mul_pd(&[_mm_unpacklo_pd(&[(a7 as i64), (a8 as i64)]), 0_i64]) as i128);
    v152 = (fmax(&[(a9 as i64), ((3.0_f64).to_bits() as i64)]) as f64);
    let _ = ((v145.wrapping_add(0_i64)), 1_i64);
    let _ = ((v145.wrapping_add(1_i64)), v97);
    let _ = ((v145.wrapping_add(2_i64)), 1_i64);
    let _ = ((v145.wrapping_add(3_i64)), v98);
    let _ = ((v145.wrapping_add(4_i64)), 1_i64);
    let _ = ((v145.wrapping_add(5_i64)), v99);
    let _ = ((v145.wrapping_add(6_i64)), 1_i64);
    let _ = ((v145.wrapping_add(7_i64)), v16);
    v166 = (0_i64 as i8);
    let _ = ((v145.wrapping_add(19_i64)), -1_i64);
    let _ = ((v145.wrapping_add(8_i64)), 0_i64);
    v153 = 0_i64;
    let _ = memset(&[v167, 0_i64, 7_i64]);
    let _ = ((v167.wrapping_add(7_i64)), 1_i64);
    let _ = ((v145.wrapping_add(13_i64)), 0_i64);
    let _ = ((v145.wrapping_add(15_i64)), 0_i64);
    v154 = (0_i64 as i128);
    v155 = 0_i64;
    let _ = (v168, 0_i64);
    let _ = ((v168.wrapping_add(3_i64)), 0_i64);
    let _ = ((v145.wrapping_add(22_i64)), -1_i64);
    v163 = (0_i64 as i128);
    v156 = (0_i64 as i128);
    v157 = 0_i64;
    let _ = ((v168.wrapping_add(10_i64)), 0_i64);
    v158 = (({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (v18 as i64).wrapping_div(_d) } }) as f64);
    v169 = ((v100 as i64) as i8);
    v146 = (0_i64 as i32);
    v171 = (0_i64 as i8);
    v170 = (0_i64 as i32);
    let _ = ((v145.wrapping_add(25_i64)), -1_i64);
    v172 = (0_i64 as i8);
    v159 = (0_i64 as i128);
    let _ = ((v145.wrapping_add(17_i64)), 0_i64);
    v164 = (0_i64 as i128);
    v160 = (0_i64 as i128);
    v161 = 0_i64;
    let _ = memset(&[v173, 0_i64, 0_i64]);
    let _ = ((v145.wrapping_add(28_i64)), -1_i64);
    v165 = (0_i64 as i32);
    v175 = 4294967296_i64;
    v174 = 0_i64;
    let _ = ((v145.wrapping_add(31_i64)), -1_i64);
    v162 = (0_i64 as i128);
    v177 = (0_i64 as i8);
    v176 = (0_i64 as i32);
    let _ = ((v145.wrapping_add(34_i64)), -1_i64);
    v178 = (-16776704_i64 as i32);
    let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(1072_i64))]); 0_i64 });
    let _ = sub_fb4c00(&[src, v145]);
    v101 = (a1.wrapping_add(16_i64));
    if (v101 == a1) {
        let _ = sub_1c96c0(&[a1]);
    }
    v102 = (a1.wrapping_add(8_i64));
    result = (memcpy(&[(v102.wrapping_add((792_i64.wrapping_mul(v101)))), src, 792_i64]) as u64);
    v104 = ((v101.wrapping_add(1_i64)) as u64);
    let _ = ((a1.wrapping_add(16_i64)), (v104 as i64));
    if (((v17 as i64) & 1_i64) == 0_i64) {
        result = (((v104 as i64).wrapping_sub(1_i64)) as u64);
        if ((v104 as i64) > (result as i64)) {
            v105 = (792_i64.wrapping_mul((result as i64)));
            let _ = ((v102.wrapping_add((v105.wrapping_add(224_i64)))), 1_i64);
            let _ = ((v102.wrapping_add((v105.wrapping_add(228_i64)))), (v9 as i64));
        }
        if ((a1.wrapping_add(808_i64)) > (v9 as i64)) {
            v106 = (a1.wrapping_add(800_i64));
            v107 = (1320_i64.wrapping_mul((v9 as i64)));
            let _ = ((v106.wrapping_add((v107.wrapping_add(1288_i64)))), 1_i64);
            let _ = ((v106.wrapping_add((v107.wrapping_add(1292_i64)))), (result as i64));
        }
    }
    return ((result as i64) as u64);
    0_u64
}

// evidence=ida-playable | addr=0xfb3570 | size=1108B | source=crates/kr-sim/src/world/manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_fb3570(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: f64 = 0.0_f64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: i64 = 0_i64;
    let mut v8: f64 = 0.0_f64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1c9730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v8 = ((a2.wrapping_add(936_i64)) as f64);
    v9 = 0_i64;
    if ((v8 as i64) >= ((0.0_f64).to_bits() as i64)) {
        v9 = (a2.wrapping_add(936_i64));
        if ((v8 as i64) > ((15.0_f64).to_bits() as i64)) {
            v9 = 4624633867356078080_i64;
        }
    }
    if (((a1.wrapping_add(1076_i64)) == 1_i64) && ((a1.wrapping_add(1077_i64)) != 0_i64)) {
        v10 = (((a4 as i64).wrapping_add(((2.0_f64).to_bits() as i64))) as f64);
        v11 = (a2.wrapping_add(280_i64));
        v12 = (a1.wrapping_add(808_i64));
        if (v12 == (a1.wrapping_add(792_i64))) {
            v15 = a1;
            v22 = ((a8 as i64) as f64);
            v21 = ((a7 as i64) as f64);
            v20 = ((a6 as i64) as f64);
            v19 = ((a5 as i64) as f64);
            v18 = ((v10 as i64) as f64);
            v17 = ((a3 as i64) as f64);
            v16 = v9;
            v23 = (a2.wrapping_add(280_i64));
            let _ = sub_1c9730(&[(a1.wrapping_add(792_i64)), (a3 as i64), (v10 as i64), (a5 as i64), (a6 as i64), (a7 as i64), (a8 as i64)]);
            v11 = v23;
            v9 = v16;
            a3 = ((v17 as i64) as f64);
            v10 = ((v18 as i64) as f64);
            a5 = ((v19 as i64) as f64);
            a6 = ((v20 as i64) as f64);
            a7 = ((v21 as i64) as f64);
            a8 = ((v22 as i64) as f64);
            a1 = v15;
        }
        result = (a1.wrapping_add(800_i64));
        v14 = (1320_i64.wrapping_mul(v12));
        let _ = ((result.wrapping_add(v14)), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(16_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(32_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(48_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(64_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(80_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(96_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(112_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(128_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(144_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(160_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(176_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(192_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(208_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(224_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(240_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(256_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(272_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(288_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(304_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(320_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(336_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(352_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(368_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(400_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(416_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(432_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(448_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(464_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(480_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(496_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(512_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(528_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(544_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(560_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(584_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(608_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(632_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(776_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(848_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(872_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(896_i64)))), v11);
        let _ = ((result.wrapping_add((v14.wrapping_add(904_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(912_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(920_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(928_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(936_i64)))), -1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(968_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(984_i64)))), 4607182418800017408_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1120_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1104_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1088_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1072_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1056_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1040_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1024_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1008_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(992_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1136_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1144_i64)))), 4294967295_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1152_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1154_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1162_i64)))), 1_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1163_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1179_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1181_i64)))), 2_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1192_i64)))), 12_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1200_i64)))), (a3 as i64));
        let _ = ((result.wrapping_add((v14.wrapping_add(1208_i64)))), (v10 as i64));
        let _ = ((result.wrapping_add((v14.wrapping_add(1216_i64)))), (a5 as i64));
        let _ = ((result.wrapping_add((v14.wrapping_add(1224_i64)))), (a6 as i64));
        let _ = ((result.wrapping_add((v14.wrapping_add(1232_i64)))), (a7 as i64));
        let _ = ((result.wrapping_add((v14.wrapping_add(1240_i64)))), (a8 as i64));
        let _ = ((result.wrapping_add((v14.wrapping_add(1248_i64)))), v9);
        let _ = ((result.wrapping_add((v14.wrapping_add(1288_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1296_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1304_i64)))), 0_i64);
        let _ = ((result.wrapping_add((v14.wrapping_add(1312_i64)))), 1_i64);
        let _ = ((a1.wrapping_add(808_i64)), (v12.wrapping_add(1_i64)));
    }
    return result;
    0_i64
}
